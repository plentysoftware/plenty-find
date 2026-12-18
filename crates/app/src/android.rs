//! On Android: the app's start, the shell's hooks (sharing in the background, sync, the nightly clean-up, the
//! widgets) and the phone's side of the logic's `Phone` and the screens' [`crate::AppPhone`], all through Plenty
//! Core's shell (`tracking`, `presence`, the shared map).

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use find::health::Need;
use find_logic::keep::Kept;
use find_logic::phone::{jobs, Notice, Phone};
use find_logic::share::{Heard, Round};
use find_logic::w;
use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone as _;
use plenty_sync::{AppInfo, Client, SystemClock};

use crate::FindWindow;

/// One hook at a time.
static HOOKS: Mutex<()> = Mutex::new(());
/// The sharing loop is running.
static SHARING: AtomicBool = AtomicBool::new(false);
/// The live channel's listener is running.
static LISTENING: AtomicBool = AtomicBool::new(false);
/// Watches heard from the live channel, for the sharing loop: until (ms).
static WATCHED: Mutex<i64> = Mutex::new(0);

/// How long Find has wanted a fix (moving, or someone watching) without getting one, in ms; 0 when it isn't waiting
/// (the No GPS strip, handover Pic 14).
static GPS_WAIT: AtomicI64 = AtomicI64::new(0);

/// The household server's country maps and the map token, as last heard (for the map's style).
static MAPS: Mutex<Option<plenty_sync::maptiles::Maps>> = Mutex::new(None);

/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();

fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(find_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: find_logic::APP.into(),
                version: find_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

const FAMILY: &str = "org.plentysoftware.find.FamilyWidget";
const PERSON: &str = "org.plentysoftware.find.PersonWidget";
const CHECKIN: &str = "org.plentysoftware.find.CheckinWidget";

/// Find's ten channels (§5.7), made once each start.
fn channels(p: &ShellPhone) {
    use find::words::Channel as C;
    use plenty_shell::notify::{make_channel, Channel, Importance};
    for c in C::ALL {
        let importance = match c {
            C::Alerts => Importance::High,
            C::Sharing => Importance::Low,
            _ => Importance::Default,
        };
        let _ = make_channel(p, &Channel::new(c.id(), c.name(), importance));
    }
}

/// The shell's phone, as the logic and the screens ask of it.
struct Android<'a>(&'a ShellPhone);

fn random() -> u64 {
    use std::io::Read;
    let mut b = [0u8; 8];
    let ok = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut b))
        .is_ok();
    if ok {
        u64::from_le_bytes(b)
    } else {
        crate::now_ms() as u64
    }
}

fn data_dir(p: &ShellPhone) -> Option<PathBuf> {
    p.files().map(|f| f.join("rust"))
}

impl Phone for Android<'_> {
    fn now(&self) -> i64 {
        crate::now_ms()
    }
    fn zone(&self) -> String {
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn seed(&self) -> u64 {
        random()
    }
    fn data_dir(&self) -> Option<PathBuf> {
        data_dir(self.0)
    }
    fn show(&self, n: &Notice) {
        let note = plenty_shell::notify::Notice {
            id: n.id,
            channel: n.channel.clone(),
            title: n.title.clone(),
            text: n.text.clone(),
            open: n.open.clone(),
            ..plenty_shell::notify::Notice::default()
        };
        let _ = plenty_shell::notify::show_notice(self.0, &note);
    }
    fn run_job(&self, job: &str, network: bool) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(5),
            network,
        );
    }
    fn every(&self, job: &str, minutes: i64) {
        let name = format!("{job}_every");
        if minutes > 0 {
            let _ = plenty_shell::background::schedule(
                self.0,
                &name,
                plenty_shell::background::When::Every(minutes.max(15)),
                true,
            );
        } else {
            let _ = plenty_shell::background::cancel(self.0, &name);
        }
    }
    fn widgets_changed(&self) {
        for c in [FAMILY, PERSON, CHECKIN] {
            let _ = plenty_shell::widget::refresh(self.0, c);
        }
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
}

impl crate::AppPhone for Android<'static> {
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn ask(&self, permission: &str) {
        match permission {
            "notifications" => {
                let _ = plenty_shell::permission::ask(
                    self.0,
                    &[plenty_shell::permission::NOTIFICATIONS],
                );
            }
            "location" => {
                let _ = plenty_shell::permission::ask(
                    self.0,
                    &[
                        plenty_shell::tracking::FINE,
                        plenty_shell::location::PERMISSION,
                    ],
                );
            }
            "background" => {
                let _ = plenty_shell::tracking::open_app_location(self.0);
            }
            "location_on" => {
                let _ = plenty_shell::location::open_settings(self.0);
            }
            "battery" | "battery_guide" => {
                let _ = plenty_shell::tracking::ask_battery(self.0);
            }
            _ => {}
        }
    }
    fn missing(&self) -> Vec<Need> {
        let p = self.0;
        let mut v = Vec::new();
        if !plenty_shell::location::on(p) {
            v.push(Need::LocationOn);
        }
        if !plenty_shell::tracking::all_the_time(p) {
            v.push(Need::AllTheTime);
        }
        if !plenty_shell::tracking::precise(p) {
            v.push(Need::Precise);
        }
        if !plenty_shell::tracking::battery_ok(p) {
            v.push(Need::Battery);
        }
        if !plenty_shell::notify::allowed(p) {
            v.push(Need::Notifications);
        }
        v
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(matches!(a, plenty_shell::biometric::Answer::Yes))
        });
    }
    fn opened_at(&self) -> Option<String> {
        if !plenty_shell::widget::took_new_intent(self.0) {
            return None;
        }
        plenty_shell::widget::opened_at(self.0, &[])
    }
    fn set_shortcuts(&self) {
        let list = [
            (
                "checkin",
                w("fd_check_in"),
                "plenty_notification",
                "checkin",
            ),
            ("help", w("fd_get_help"), "plenty_notification", "help"),
            (
                "pause",
                "Pause sharing".to_string(),
                "plenty_notification",
                "pause",
            ),
        ];
        let refs: Vec<(&str, &str, &str, &str)> = list
            .iter()
            .map(|(a, b, c, d)| (*a, b.as_str(), *c, *d))
            .collect();
        let _ = plenty_shell::widget::set_shortcuts(self.0, &refs);
    }
    fn map_open(&self, style: &str, at: (f64, f64), zoom: f64) {
        let _ = plenty_shell::map::open(self.0, style, at.0, at.1, zoom);
        if let Some(win) = crate::window() {
            let size = slint::ComponentHandle::window(&win).size();
            let _ = plenty_shell::map::place(
                self.0,
                0,
                0,
                i32::try_from(size.width).unwrap_or(0),
                i32::try_from(size.height).unwrap_or(0),
            );
        }
    }
    fn map_close(&self) {
        let _ = plenty_shell::map::close(self.0);
    }
    fn map_people(&self, geojson: &str) {
        let _ = plenty_shell::map::people(self.0, geojson);
    }
    fn map_circles(&self, geojson: &str) {
        let _ = plenty_shell::map::circles(self.0, geojson);
    }
    fn map_go(&self, at: (f64, f64), zoom: f64) {
        let _ = plenty_shell::map::go(self.0, at.0, at.1, zoom);
    }
    fn map_gesture(&self, kind: &str, a: f32, b: f32, c: f32) {
        let scale = crate::window()
            .map(|w| slint::ComponentHandle::window(&w).scale_factor())
            .unwrap_or(1.0);
        let _ = match kind {
            "drag" => plenty_shell::map::drag(self.0, a * scale, b * scale),
            "zoom" => plenty_shell::map::zoom(self.0, a, b * scale, c * scale),
            _ => plenty_shell::map::tap(self.0, a * scale, b * scale),
        };
    }
    fn map_event(&self) -> Option<String> {
        plenty_shell::map::event(self.0)
    }
    fn household(&self) -> Vec<(String, String)> {
        household(self.0)
    }
    fn household_name(&self) -> Option<String> {
        client(self.0)
            .filter(|c| c.is_joined())
            .and_then(|c| c.server_name())
    }
    fn joined(&self) -> bool {
        client(self.0).is_some_and(|c| c.is_joined())
    }
    fn join_link_opened(&self) -> Option<String> {
        plenty_shell::widget::opened_link(self.0, "plentyconnect")
    }
    fn join_host(&self) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        let p: &'static ShellPhone = self.0;
        let host = plenty_shell::join::ShellJoin::new(
            p,
            &w("app_name"),
            move || client(p).is_some_and(|c| c.is_joined() && !c.needs_rejoin()),
            move |link, _now| {
                let c = client(p).ok_or_else(|| w("plenty_connect_bad_link"))?;
                let name = plenty_shell::phone::device_name(p);
                c.join(&link, &name, None).map_err(|e| e.message)?;
                let _ = slint::invoke_from_event_loop(|| {
                    let Some(win) = crate::window() else { return };
                    crate::with_state(|st, phone| crate::joined_now(&win, st, phone));
                });
                Ok(())
            },
        )
        .with_syncs(vec![w("fd_syncs")]);
        Some(Rc::new(host))
    }
    fn set_photo(&self, pick: bool) {
        let p: &'static ShellPhone = self.0;
        let Some(c) = client(p).filter(|c| c.is_joined()) else {
            return;
        };
        let said = |text: String| {
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(win) = crate::window() {
                    crate::say(&win, &text, false);
                }
            });
        };
        if !pick {
            std::thread::spawn(move || {
                said(match plenty_sync::people_photos::remove(&c) {
                    Ok(()) => w("fd_photo_removed"),
                    Err(e) => e.message,
                });
            });
            return;
        }
        let _ = plenty_shell::files::pick(p, &plenty_shell::files::Pick::Image, move |got| {
            let Some(bytes) = got.and_then(|a| plenty_shell::files::read(p, &a).ok()) else {
                return;
            };
            std::thread::spawn(move || {
                // small first: 256 px on its longest side, a JPEG (the server keeps up to 64 KB)
                let small = plenty_ui::picture::decode(
                    &bytes,
                    &plenty_ui::picture::Read {
                        max_side: 256,
                        upright: true,
                    },
                )
                .and_then(|pic| pic.fitted(256).to_jpeg(80));
                said(match small {
                    Ok(jpeg) => match plenty_sync::people_photos::set(&c, &jpeg) {
                        Ok(_) => w("fd_photo_done"),
                        Err(e) => e.message,
                    },
                    Err(_) => w("fd_photo_not_picture"),
                });
            });
        });
    }
    fn lock_screen(&self, id: &str) {
        lock_words(id);
    }
    fn privacy_apply(&self, shared: &plenty_ui::shared::Shared) -> Option<String> {
        privacy_on(self.0, shared)
    }
    fn privacy(&self, now: i64) -> plenty_ui::privacy::Privacy {
        let offset = jiff::Timestamp::from_millisecond(now)
            .map(|t| i64::from(t.to_zoned(find_logic::phone::tz(self)).offset().seconds()) * 1000)
            .unwrap_or(0);
        plenty_shell::privacy_round::privacy(
            plenty_shell::privacy_round::online_pieces(true),
            plenty_shell::privacy_round::genuine(self.0),
            now,
            offset,
        )
    }
    fn about_phone(&self) -> (String, i32, String) {
        let sdk = plenty_shell::phone::sdk(self.0);
        (
            crate::android_version(sdk),
            sdk,
            plenty_shell::phone::device_name(self.0),
        )
    }
    fn join(&self, link: &str) -> Result<(), String> {
        let Some(link) = plenty_sync::link::JoinLink::parse(link) else {
            return Err(w("plenty_connect_bad_link"));
        };
        let c = client(self.0).ok_or_else(|| w("plenty_connect_bad_link"))?;
        let name = plenty_shell::phone::device_name(self.0);
        c.join(&link, &name, None)
            .map(|_| ())
            .map_err(|e| e.message)
    }
    fn start_sharing(&self, title: &str, text: &str) {
        let l = plenty_shell::tracking::Listen {
            passive: true,
            significant_motion: true,
            channel: find::words::Channel::Sharing.id().into(),
            channel_name: find::words::Channel::Sharing.name().into(),
            title: title.into(),
            text: text.into(),
            action: "Pause sharing".into(),
            ..plenty_shell::tracking::Listen::default()
        };
        let _ = plenty_shell::tracking::start(self.0, &l);
    }
    fn stop_sharing(&self) {
        let _ = plenty_shell::tracking::stop(self.0);
    }
    fn watch(&self, person: &str) {
        let Some(c) = client(self.0).filter(|c| c.is_joined()) else {
            return;
        };
        let person = person.to_string();
        std::thread::spawn(move || {
            let _ = c.call(
                "POST",
                "/api/v1/find/watch",
                Some(&serde_json::json!({ "person": person })),
            );
        });
    }
    fn dial(&self, number: &str) {
        let _ = plenty_shell::files::open_link(self.0, &format!("tel:{number}"));
    }
    fn message(&self, number: &str) {
        let _ = plenty_shell::files::open_link(self.0, &format!("smsto:{number}"));
    }
    fn share_file(&self, name: &str, mime: &str, bytes: &[u8]) -> Result<(), String> {
        let path = plenty_shell::files::shared_file(self.0, name)
            .ok_or_else(|| "The file couldn't be made.".to_string())?;
        std::fs::write(&path, bytes).map_err(|_| "The file couldn't be made.".to_string())?;
        plenty_shell::files::share_file(self.0, &path, mime, &w("app_name"))
    }
    fn make_share_link(&self, label: &str, minutes: i64, show: &str) {
        let Some(c) = client(self.0).filter(|c| c.is_joined()) else {
            if let Ok(mut s) = crate::extra::SHARE.lock() {
                *s = Some(Err(w("fd_needs_server")));
            }
            return;
        };
        let body = serde_json::json!({ "label": label, "minutes": minutes, "show": show });
        std::thread::spawn(move || {
            let r = match c.call("POST", "/api/v1/find/share", Some(&body)) {
                Ok(v) => {
                    let path = v
                        .get("path")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let ends = v
                        .get("expires")
                        .and_then(serde_json::Value::as_i64)
                        .unwrap_or(0);
                    match c.away() {
                        Some(a) if !path.is_empty() => {
                            Ok((format!("{}{path}", a.trim_end_matches('/')), ends))
                        }
                        _ => Err(w("fd_share_needs_public")),
                    }
                }
                Err(e) => Err(e.message),
            };
            if let Ok(mut s) = crate::extra::SHARE.lock() {
                *s = Some(r);
            }
        });
    }
    fn refresh_countries(&self) {
        let Some(c) = client(self.0).filter(|c| c.is_joined()) else {
            return;
        };
        std::thread::spawn(move || {
            if let Ok(maps) = plenty_sync::maptiles::list(&c) {
                keep_maps(&maps);
            }
        });
    }
    fn ask_country(&self, code: &str) {
        let Some(c) = client(self.0).filter(|c| c.is_joined()) else {
            return;
        };
        let code = code.to_string();
        std::thread::spawn(move || {
            let name = plenty_ui::region::country_name(&code);
            let words = match plenty_sync::maptiles::ask(&c, &code) {
                Ok(plenty_sync::maptiles::Asked::Ready) => format!("The server at home has the map of {name}."),
                Ok(plenty_sync::maptiles::Asked::Getting) => {
                    format!("The server at home is getting the map of {name}. Until it's done, the map comes from OpenFreeMap.")
                }
                Ok(plenty_sync::maptiles::Asked::Full) => {
                    "The server's disk is too full for another country's map. An admin can free some space.".to_string()
                }
                Err(e) => e.message,
            };
            if let Ok(mut a) = crate::extra::ASKED.lock() {
                *a = Some((code, words));
            }
        });
    }
    fn stop_ring(&self) {
        let _ = plenty_shell::ring::stop(self.0);
    }
    fn notifications_allowed(&self) -> bool {
        plenty_shell::notify::allowed(self.0)
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        let keep = sync_keep(self.0)?;
        let now = crate::now_ms();
        let s = keep.status();
        let paired = keep
            .pairs(now)
            .into_iter()
            .map(|p| plenty_ui::settings::Paired {
                last: s.pair_sync.get(&p.id).copied().unwrap_or(0),
                problem: s.pair_problem.get(&p.id).cloned(),
                name: p.name,
            })
            .collect();
        Some(plenty_ui::settings::OtherSync {
            app: w("app_name"),
            phone: true,
            folder: false,
            paired,
            running: plenty_sync::phone::runner::running(&keep),
            folder_name: None,
            lock: keep.lock().name().into(),
            folder_last: 0,
            folder_problem: None,
            every: 60,
            now,
        })
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(w("plenty_sync_no_wifi")));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let now = crate::now_ms;
            let r = match scanned {
                Some(text) => pair_scan(
                    &keep,
                    find_logic::devices::APP,
                    &name,
                    &wifi,
                    &text,
                    &ask,
                    &now,
                ),
                None => pair_show(
                    &keep,
                    find_logic::devices::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(
                r.map(|n| {
                    if n.is_empty() {
                        w("plenty_sync_phone")
                    } else {
                        n
                    }
                })
                .map_err(|e| match e {
                    PairProblem::NoWifi => w("plenty_sync_no_wifi"),
                    PairProblem::NotACode => w("plenty_sync_not_a_code"),
                    PairProblem::OtherApp(a) => find_logic::fill("plenty_sync_other_app", &[&a]),
                    PairProblem::CantConnect => w("plenty_sync_cant_connect"),
                    PairProblem::Itself => w("plenty_sync_itself"),
                    PairProblem::Stopped => String::new(),
                    PairProblem::NotPaired => w("plenty_sync_not_paired"),
                }),
            );
        });
    }
    fn other_sync(&self, manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let ran = other_sync_here(
                p,
                if manual {
                    plenty_sync::phone::runner::NOW_MS
                } else {
                    plenty_sync::phone::runner::BACKGROUND_MS
                },
                manual,
            );
            then(ran.problem);
        });
    }
    fn scan_code(&self, prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn unpair(&self, row: usize) {
        if let Some(keep) = sync_keep(self.0) {
            if let Some(p) = keep.pairs(crate::now_ms()).into_iter().nth(row) {
                keep.remove_pair(&p.id, true, crate::now_ms());
            }
        }
    }
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, move |got| {
            then(got)
        });
    }
    fn backup_to_folder(&self, k: &Kept, tree: &str) -> Result<(), String> {
        backup_to_tree(self.0, k, tree)
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p: &'static ShellPhone = self.0;
        let _ =
            plenty_shell::files::pick(
                p,
                &plenty_shell::files::Pick::Create(mime.into(), name.into()),
                move |got| {
                    then(got.is_some_and(|address| {
                        plenty_shell::files::write(p, &address, &bytes).is_ok()
                    }))
                },
            );
    }
    fn no_fix_ms(&self) -> i64 {
        GPS_WAIT.load(Ordering::Relaxed)
    }
    fn test_build(&self) -> bool {
        plenty_shell::phone::package(self.0).is_some_and(|p| p.ends_with(".debug"))
    }
    fn test_crash(&self, wait_s: i64) {
        if !self.test_build() {
            return;
        }
        let p: &'static ShellPhone = self.0;
        let now = crate::now_ms();
        let wait = wait_s.clamp(10, 300) * 1000;
        if let Ok(mut x) = crate::extra::CRASH.lock() {
            *x = Some((now, now + wait));
        }
        let _ = plenty_shell::ring::start(p, &crash_ring(now, now));
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn pick_file(&self, mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let p: &'static ShellPhone = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open(mime.into()),
            move |got| {
                then(
                    got.and_then(|address| plenty_shell::files::read(p, &address).ok())
                        .filter(|b| b.len() < 256 * 1024 * 1024),
                );
            },
        );
    }
    fn map_copies(&self) -> Vec<(String, String, String)> {
        let maps = MAPS.lock().ok().and_then(|m| m.clone());
        let copying = COPYING
            .lock()
            .ok()
            .and_then(|c| c.as_ref().map(|x| (x.0.clone(), x.1, x.2)));
        let mut out = Vec::new();
        for c in maps
            .map(|m| m.countries)
            .unwrap_or_default()
            .into_iter()
            .filter(|c| c.ready)
        {
            let Some(path) = copy_path(self.0, &c.code) else {
                continue;
            };
            let state = match &copying {
                Some((code, done, total)) if *code == c.code => {
                    let pct = if *total > 0 { done * 100 / total } else { 0 };
                    format!("fetching:{pct}")
                }
                _ if path.exists() => "kept".into(),
                _ if plenty_sync::download::so_far(&path) > 0 => "part".into(),
                _ => String::new(),
            };
            out.push((
                c.code.clone(),
                plenty_ui::region::country_name(&c.code),
                state,
            ));
        }
        out
    }
    fn map_copy(&self, code: &str, act: &str) -> Result<(), String> {
        let path = copy_path(self.0, code).ok_or_else(|| w("fd_copy_failed"))?;
        match act {
            "get" => copy_start(self.0, code),
            "stop" => {
                if let Ok(g) = COPYING.lock() {
                    if let Some(x) = g.as_ref().filter(|x| x.0 == code) {
                        x.3.store(true, Ordering::Relaxed);
                    }
                }
                Ok(())
            }
            _ => {
                let _ = std::fs::remove_file(&path);
                plenty_sync::download::forget(&path);
                Ok(())
            }
        }
    }
    fn map_style(&self, dark: bool, fallback: bool) -> String {
        // a copy on this phone first (works with no server and no internet), then the server's, then OpenFreeMap
        let kept: Vec<String> = MAPS
            .lock()
            .ok()
            .and_then(|m| m.clone())
            .map(|m| m.countries)
            .unwrap_or_default()
            .iter()
            .filter_map(|c| copy_path(self.0, &c.code).filter(|p| p.exists()))
            .map(|p| format!("pmtiles://file://{}", p.display()))
            .collect();
        if !kept.is_empty() {
            let glyphs = client(self.0)
                .filter(|c| c.is_joined())
                .and_then(|c| c.last_worked().or_else(|| c.home()).or_else(|| c.away()))
                .zip(MAPS.lock().ok().and_then(|m| m.clone()))
                .map(|(base, m)| plenty_sync::maptiles::server_files(&base, &m).glyphs)
                .unwrap_or_default();
            let files = plenty_sync::maptiles::Files {
                tiles: kept,
                glyphs,
            };
            return plenty_sync::maptiles::style(&files, dark, false);
        }
        // the household's server first, when it has a country ready and the map token still works
        let base = client(self.0)
            .filter(|c| c.is_joined())
            .and_then(|c| c.last_worked().or_else(|| c.home()).or_else(|| c.away()));
        if let (Some(base), Ok(maps)) = (base, MAPS.lock()) {
            if let Some(m) = maps.as_ref().filter(|m| m.token_ok(crate::now_ms())) {
                let files = plenty_sync::maptiles::server_files(&base, m);
                if !files.tiles.is_empty() {
                    return plenty_sync::maptiles::style(&files, dark, false);
                }
            }
        }
        // Settings › Maps › When the server can't be reached: Show nothing is honoured (OpenFreeMap was always used)
        if fallback {
            plenty_ui::pins::style(&plenty_ui::pins::Tiles::OpenFreeMap, dark)
        } else {
            String::new()
        }
    }
    fn share_text(&self, text: &str) {
        let _ = plenty_shell::files::share_text(self.0, &w("app_name"), text);
    }
    fn directions(&self, at: (f64, f64)) {
        let _ = plenty_shell::files::open_link(
            self.0,
            &format!("geo:{},{}?q={},{}", at.0, at.1, at.0, at.1),
        );
    }
}

/// Keeps what the server said about its country maps: for the map's style, and for the screens.
/// A country's map kept on this phone (Settings › Maps › On this phone; Plenty Core 0.33.0's download that carries
/// on): the file, beside its `.part` while it comes.
fn copy_path(p: &ShellPhone, code: &str) -> Option<PathBuf> {
    data_dir(p).map(|d| d.join("maps").join(format!("{code}.pmtiles")))
}

/// A copy being fetched: (country, bytes so far, the whole size, its Stop).
type Copying = (String, u64, u64, Arc<std::sync::atomic::AtomicBool>);

/// The copy being fetched now.
static COPYING: Mutex<Option<Copying>> = Mutex::new(None);

/// Starts (or carries on) fetching a country's map from the household's server, away from the screen.
fn copy_start(p: &'static ShellPhone, code: &str) -> Result<(), String> {
    let busy = COPYING.lock().map(|c| c.is_some()).unwrap_or(true);
    if busy {
        return Err(w("fd_copy_busy"));
    }
    // Settings › Maps › This phone: only on Wi-Fi, or ask before mobile data (a country is hundreds of MB)
    if plenty_shell::net::local_address(p).is_none() {
        if let Some(k) = kept(p) {
            if k.on("maps.wifi_only") {
                return Err(w("fd_copy_wifi_only"));
            }
            if k.on("maps.ask_data") {
                return Err(w("fd_copy_ask_data"));
            }
        }
    }
    let c = client(p)
        .filter(|c| c.is_joined())
        .ok_or_else(|| w("fd_needs_server"))?;
    let base = c
        .last_worked()
        .or_else(|| c.home())
        .or_else(|| c.away())
        .ok_or_else(|| w("fd_needs_server"))?;
    let maps = MAPS
        .lock()
        .ok()
        .and_then(|m| m.clone())
        .ok_or_else(|| w("fd_copy_no_map"))?;
    let country = maps
        .countries
        .iter()
        .find(|x| x.code == code && x.ready)
        .cloned()
        .ok_or_else(|| w("fd_copy_no_map"))?;
    if !maps.token_ok(crate::now_ms()) {
        return Err(w("fd_copy_no_map"));
    }
    let to = copy_path(p, code).ok_or_else(|| w("fd_copy_failed"))?;
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|_| w("fd_copy_failed"))?;
    }
    let url = format!(
        "{}/api/v1/maps/t/{}/{}.pmtiles",
        base.trim_end_matches('/'),
        maps.token,
        code
    );
    let stop = Arc::new(AtomicBool::new(false));
    if let Ok(mut g) = COPYING.lock() {
        *g = Some((
            code.to_string(),
            plenty_sync::download::so_far(&to),
            country.bytes,
            stop.clone(),
        ));
    }
    let code = code.to_string();
    std::thread::spawn(move || {
        let http = plenty_sync::http::UreqHttp::new();
        let d = plenty_sync::download::Download {
            http: &http,
            url: &url,
            to: &to,
            size: (country.bytes > 0).then_some(country.bytes),
            stop: Some(&stop),
            headers: Vec::new(),
        };
        let r = plenty_sync::download::download(&d, &mut |done, total| {
            if let Ok(mut g) = COPYING.lock() {
                if let Some(x) = g.as_mut() {
                    x.1 = done;
                    x.2 = total.unwrap_or(x.2);
                }
            }
        });
        if let Ok(mut g) = COPYING.lock() {
            *g = None;
        }
        let said = match r {
            Ok(_) => find_logic::fill("fd_copy_done", &[&plenty_ui::region::country_name(&code)]),
            Err(plenty_sync::download::Failed::Stopped) => w("fd_copy_stopped"),
            Err(e) => find_logic::fill("fd_copy_problem", &[&e.to_string()]),
        };
        let _ = slint::invoke_from_event_loop(move || {
            let Some(win) = crate::window() else { return };
            crate::with_state(|st, phone| {
                crate::say(&win, &said, false);
                if win.get_screen() == crate::screen::SETTINGS {
                    crate::show_settings(&win, st, phone);
                }
            });
        });
    });
    Ok(())
}

fn keep_maps(maps: &plenty_sync::maptiles::Maps) {
    if let Ok(mut m) = MAPS.lock() {
        *m = Some(maps.clone());
    }
    let list: Vec<(String, String, u64, bool)> = maps
        .countries
        .iter()
        .map(|c| {
            (
                c.code.clone(),
                plenty_ui::region::country_name(&c.code),
                c.bytes,
                c.ready,
            )
        })
        .collect();
    if let Ok(mut c) = crate::extra::COUNTRIES.lock() {
        *c = Some(list);
    }
}

/// Are you OK?'s ring (Plenty Core's, as Clock's alarms): the plain screen before the first unlock, Find's own after.
fn crash_ring(t: i64, now: i64) -> plenty_shell::alarm::Ring {
    let mut r = plenty_shell::alarm::Ring::new(&format!("crash-{t}"), now);
    r.title = w("fd_are_you_ok");
    r.text = find::words::are_you_ok("your family");
    r.stop = "I'm OK".into();
    r.snooze = "Tell my family now".into();
    r.background = 0x5A_10_10;
    r.accent = find_logic::ACCENT;
    r.channel = find::words::Channel::Alerts.id().into();
    r.open = format!("crash:{t}");
    r.app_screen = true;
    r.stop_after_min = 5;
    r.vibration = plenty_shell::alarm::Vibration::new(&[0, 700, 500], &[0, 255, 0])
        .unwrap_or_else(|_| plenty_shell::alarm::Vibration::none());
    r
}

/// The ringing's buttons: Stop is I'm OK; Snooze is Tell my family now (the sharing loop tells them at once).
fn alarm_hook(event: &plenty_shell::alarm::Event, _p: &ShellPhone) {
    use plenty_shell::alarm::Event;
    match event {
        Event::Stop { id } if id.starts_with("crash-") => {
            let _ = crate::extra::take_crash(0, true);
        }
        Event::Snooze { id } if id.starts_with("crash-") => {
            if let Ok(mut c) = crate::extra::CRASH.lock() {
                if let Some((t, _)) = *c {
                    *c = Some((t, 0));
                }
            }
        }
        _ => {}
    }
}

/// The sharing loop (on its own thread while the location service runs): takes what the shell heard every 5
/// seconds, runs the round, tells the shell what to listen to next, and syncs when it's time.
fn sharing_loop(shell: &ShellPhone) {
    if SHARING.swap(true, Ordering::SeqCst) {
        return;
    }
    let Ok(phone) = shell.without_screen() else {
        SHARING.store(false, Ordering::SeqCst);
        return;
    };
    std::thread::spawn(move || {
        let p = &phone;
        let android = Android(p);
        let Some(dir) = data_dir(p) else { return };
        let Ok(mut k) = Kept::open(&dir) else { return };
        let mut round = Round::new(&k);
        let mut last_sync = 0i64;
        let mut last_ask = None;
        let mut uses = plenty_shell::presence::Uses::default();
        let mut presence_on = false;
        let mut ticks: u64 = 0;
        let mut moving = false;
        let mut wanting_since = 0i64;
        let mut last_fix_at = crate::now_ms();
        listen(p);
        while plenty_shell::tracking::is_on(p) {
            ticks += 1;
            let now = crate::now_ms();
            if let Ok(fresh) = Kept::open(&dir) {
                // settings changed on screen are read each round
                k.settings = fresh.settings;
                k.state.phone_only = fresh.state.phone_only;
                k.state.asked = fresh.state.asked;
            }
            let mut heard: Vec<Heard> = Vec::new();
            for h in plenty_shell::tracking::take(p) {
                match h {
                    plenty_shell::tracking::Heard::Fix(line) => {
                        if let Some(f) = find::fix::Fix::from_line(&line) {
                            heard.push(Heard::Fix(f));
                        }
                    }
                    plenty_shell::tracking::Heard::Motion { at_ms } => {
                        heard.push(Heard::Motion(at_ms))
                    }
                    plenty_shell::tracking::Heard::Accel(a) => heard.push(Heard::Accel(a)),
                    plenty_shell::tracking::Heard::Action { .. } => {
                        find_logic::act::pause(&mut k, &android, now + 3_600_000);
                    }
                    plenty_shell::tracking::Heard::Near { .. } => {}
                }
            }
            for s in plenty_shell::presence::take(p) {
                uses.add(s);
            }
            for (from, to) in uses.take_finished() {
                heard.push(Heard::InUse(from, to));
            }
            if ticks % 12 == 1 {
                if let Some((pct, charging)) = plenty_shell::tracking::battery(p) {
                    heard.push(Heard::Battery(pct, charging));
                }
            }
            if let Ok(until) = WATCHED.lock() {
                if *until > now {
                    heard.push(Heard::Watched(*until));
                }
            }
            let found = round.run(&mut k, &android, &heard);
            if heard.iter().any(|h| matches!(h, Heard::Fix(_))) {
                last_fix_at = now;
            }
            if let Some(m) = found.mode {
                moving = m != find::track::Mode::Still;
            }
            let watched = WATCHED.lock().map(|u| *u > now).unwrap_or(false);
            if moving || watched {
                if wanting_since == 0 {
                    wanting_since = now;
                }
                GPS_WAIT.store(now - last_fix_at.max(wanting_since), Ordering::Relaxed);
            } else {
                wanting_since = 0;
                GPS_WAIT.store(0, Ordering::Relaxed);
            }
            if let Some(c) = found.crash {
                // Are you OK?: it rings (the plain screen before the first unlock, Find's own after); the family is
                // told only if nobody answers in time
                let wait = k.num("crash.wait").clamp(10, 300) * 1000;
                if let Ok(mut x) = crate::extra::CRASH.lock() {
                    *x = Some((c.t, now + wait));
                }
                if plenty_shell::ring::start(p, &crash_ring(c.t, now)).is_err() {
                    android.show(&Notice {
                        id: 900,
                        channel: find::words::Channel::Alerts.id().into(),
                        title: w("fd_are_you_ok"),
                        text: find::words::are_you_ok("your family"),
                        open: format!("crash:{}", c.t),
                    });
                }
            }
            let mut told = false;
            if crate::extra::take_crash(now, false).is_some() {
                let _ = plenty_shell::ring::stop(p);
                let live = k.num("help.live").max(30) * 60_000;
                told = find_logic::act::alert(&k, &android, "crash", 0.0, live).is_ok();
            }
            for e in &found.places {
                let (kind, place) = match e {
                    find::places::Event::Arrived(id) => ("arrived", id),
                    find::places::Event::Left(id) => ("left", id),
                };
                let _ = find_logic::more::place_event(&k, &android, kind, place);
            }
            // the country this phone is in: offered when the household's server hasn't got its map
            if let Some((_, lat, lon, _)) = k.state.last_fix {
                let moving = matches!(found.mode, Some(m) if m != find::track::Mode::Still);
                if let Some(code) = k.state.country.moved(now, lat, lon, moving) {
                    if let Some(c) = client(p).filter(|c| c.is_joined() && !k.state.phone_only) {
                        if let Ok(maps) = plenty_sync::maptiles::list(&c) {
                            keep_maps(&maps);
                            if maps.get(&code).is_none()
                                && !k.state.asked.contains(&code)
                                && k.state.country.offer(now, &code)
                            {
                                let name = plenty_ui::region::country_name(&code);
                                android.show(&Notice {
                                    id: 910,
                                    channel: find::words::Channel::Maps.id().into(),
                                    title: format!("You're in {name}"),
                                    text: format!(
                                        "Get maps for {name}? The server at home downloads them."
                                    ),
                                    open: format!("maps:{code}"),
                                });
                            }
                        }
                    }
                    let _ = k.save();
                }
            }
            let ask = round.ask(now);
            if last_ask != Some(ask) {
                last_ask = Some(ask);
                let places = find_logic::act::places(&k)
                    .into_iter()
                    .map(|pl| plenty_shell::tracking::Near {
                        id: pl
                            .id
                            .chars()
                            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                            .collect(),
                        lat: pl.at.lat,
                        lon: pl.at.lon,
                        radius_m: pl.radius_m as f32,
                    })
                    .collect();
                let group = if k.state.phone_only {
                    w("fd_just_you")
                } else {
                    w("fd_family")
                };
                let text = if ask.live {
                    "Live while someone is watching"
                } else {
                    find::live::sharing_line(round.mode() == find::track::Mode::Still)
                };
                let l = plenty_shell::tracking::Listen {
                    gps_every_s: ask.gps_every_s,
                    min_distance_m: ask.min_distance_m,
                    passive: ask.passive,
                    significant_motion: ask.significant_motion,
                    accelerometer: ask.accelerometer,
                    places,
                    channel: find::words::Channel::Sharing.id().into(),
                    channel_name: find::words::Channel::Sharing.name().into(),
                    title: find::words::sharing_title(&group),
                    text: text.into(),
                    action: "Pause sharing".into(),
                };
                let _ = plenty_shell::tracking::start(p, &l);
                if ask.screen_signals != presence_on {
                    presence_on = ask.screen_signals;
                    let _ = if presence_on {
                        plenty_shell::presence::start(p)
                    } else {
                        plenty_shell::presence::stop(p)
                    };
                }
            }
            // send: at once when live or when something happened, else every 60 s moving and 15 s driving
            let every = i64::from(ask.send_every_s.max(5)) * 1000;
            let urgent = ask.live || told || !found.places.is_empty() || found.crash.is_some();
            if !k.state.phone_only
                && (urgent
                    || now - last_sync >= every.max(60_000)
                    || (ask.send_every_s == 15 && now - last_sync >= 15_000))
            {
                if let Some(c) = client(p).filter(|c| c.is_joined()) {
                    let _ = find_logic::sync::round(&c, &mut k, &android);
                    last_sync = now;
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
        let _ = plenty_shell::presence::stop(p);
        GPS_WAIT.store(0, Ordering::Relaxed);
        SHARING.store(false, Ordering::SeqCst);
    });
}

/// The live channel: "changed" pulls at once; "watch" makes this phone live.
fn listen(p: &ShellPhone) {
    let Some(c) = client(p).filter(|c| c.is_joined()) else {
        return;
    };
    if LISTENING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let stop = AtomicBool::new(false);
        let _ = plenty_sync::live::listen(&c, &[find::model::COLLECTION], 0, &stop, |h| {
            for n in &h.nudges {
                let data = n.get("data").unwrap_or(n);
                if data.get("kind").and_then(serde_json::Value::as_str) == Some("watch") {
                    if let (Some(until), Ok(mut watched)) = (
                        data.get("until").and_then(serde_json::Value::as_i64),
                        WATCHED.lock(),
                    ) {
                        *watched = (*watched).max(until);
                    }
                }
            }
        });
        LISTENING.store(false, Ordering::SeqCst);
    });
}

fn kept(p: &ShellPhone) -> Option<Kept> {
    Kept::open(&data_dir(p)?).ok()
}

/// A backup into the folder the person picked (Android's document tree), keeping the newest 7 there.
fn backup_to_tree(p: &ShellPhone, k: &Kept, tree: &str) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    use std::io::Write;
    let android = Android(p);
    let bytes = find_logic::data::backup(k, &android)?;
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let name = find_logic::data::backup_name(&android);
    let mut out = folder.write(None, &name).map_err(|e| e.to_string())?;
    out.write_all(&bytes).map_err(|e| e.to_string())?;
    drop(out);
    let names: Vec<String> = folder
        .list(None)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|l| l.name)
        .collect();
    for old in find_logic::data::too_many(&names) {
        let _ = folder.remove(None, &old);
    }
    Ok(())
}

/// Other ways to sync's place (`<no-backup>/plenty_sync`), made once.
fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

/// A round with the paired phones: Find's records go both ways when this phone isn't joined to Plenty Connect.
fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App};
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return runner::Ran::default();
    };
    let Ok(_one) = HOOKS.lock() else {
        return runner::Ran::default();
    };
    let Some(k) = kept(p) else {
        return runner::Ran::default();
    };
    let joined = client(p).is_some_and(|c| c.is_joined());
    let store = find_logic::devices::Phones {
        store: &k.store,
        joined,
    };
    let name = plenty_shell::phone::device_name(p);
    let app = App {
        app: find_logic::devices::APP,
        name: &name,
        collections: vec![find::model::COLLECTION.to_string()],
        store: &store,
        phone: true,
        folder: false,
        files: false,
    };
    let open = |_: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder>> { None };
    let ran = runner::run(
        &keep,
        &app,
        &wifi,
        &open,
        &|| None,
        listen_ms,
        manual,
        &crate::now_ms,
    );
    if keep.is_set_up(crate::now_ms()) {
        let _ = plenty_shell::background::schedule(
            p,
            find_logic::devices::JOB,
            plenty_shell::background::When::Once(find_logic::devices::next_in(crate::now_ms(), 60)),
            false,
        );
    }
    ran
}

/// The household's photos, kept on this phone: only the changed ones come down, and gone ones go
/// (`people_photos::to_fetch` and `to_forget`, against the hashes kept in `photos.json`).
fn photos_down(c: &Client, dir: &std::path::Path) {
    use plenty_sync::people_photos as pp;
    if !c.hello().map(|h| pp::has_photos(&h)).unwrap_or(false) {
        return;
    }
    let Ok(list) = pp::list(c) else { return };
    let kept = dir.join("photos.json");
    let mut have: std::collections::HashMap<String, String> = std::fs::read(&kept)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let _ = std::fs::create_dir_all(dir);
    for person in pp::to_forget(&have, &list) {
        let _ = std::fs::remove_file(dir.join(format!("{person}.jpg")));
        have.remove(&person);
    }
    for person in pp::to_fetch(&have, &list) {
        if let Ok(bytes) = pp::get(c, &person) {
            if std::fs::write(dir.join(format!("{person}.jpg")), &bytes).is_ok() {
                if let Some(s) = list.iter().find(|s| s.person == person) {
                    have.insert(person.clone(), s.hash.clone());
                }
            }
        }
    }
    if let Ok(b) = serde_json::to_vec(&have) {
        let _ = std::fs::write(&kept, b);
    }
}

/// What notifications show on a locked phone (Settings › Notifications › On the lock screen).
fn lock_words(id: &str) {
    plenty_shell::lockscreen::set_lock_screen(plenty_shell::lockscreen::from_setting(
        id,
        &w("app_name"),
        &w("fd_lock_words"),
    ));
}

/// The privacy round (Plenty Core 0.33.0): Find goes online and shares files (exports), so every online piece.
fn privacy_on(p: &ShellPhone, shared: &plenty_ui::shared::Shared) -> Option<String> {
    plenty_shell::privacy_round::start(p.files(), plenty_shell::privacy_round::online_pieces(true));
    plenty_shell::privacy_round::apply(shared)
}

/// Background work: sharing (the service's job), Plenty Connect's sync, the nightly clean-up.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    // the privacy round and the lock screen's words before a background job (it may show notifications)
    if let Some(k) = kept(p) {
        let _ = privacy_on(p, &plenty_ui::shared::Shared::from_prefs(&k.state.shared));
        lock_words(&k.text("notify.lock_screen"));
    }
    if job == plenty_shell::tracking::JOB {
        sharing_loop(p);
        return true;
    }
    if job == find_logic::devices::JOB {
        let _ = other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        return true;
    }
    let Ok(_one) = HOOKS.lock() else { return false };
    let Some(mut k) = kept(p) else { return true };
    let android = Android(p);
    if job.starts_with(jobs::SYNC) {
        if let Some(c) = client(p).filter(|c| c.is_joined()) {
            let _ = find_logic::sync::round(&c, &mut k, &android);
            photos_down(&c, &k.dir().join("photos"));
        }
    }
    if job.starts_with(jobs::TIDY) {
        let _ = find_logic::act::tidy(&k, &android);
    }
    // a backup a day into the app's own backups folder (the newest 7 kept), and into the folder the person picked
    let dir = k.dir().join("backups");
    if find_logic::data::backup_due(find_logic::data::last_backup(&dir), crate::now_ms()) {
        let _ = find_logic::data::daily_backup(&k, &android, &dir);
        if !k.state.backup_tree.is_empty() {
            let _ = backup_to_tree(p, &k, &k.state.backup_tree);
        }
    }
    true
}

/// The household's people (id, name), when joined.
fn household(p: &ShellPhone) -> Vec<(String, String)> {
    client(p)
        .filter(|c| c.is_joined())
        .map(|c| c.people())
        .unwrap_or_default()
}

fn notification_hook(_action: &str, _note: i32, _p: &ShellPhone) {}

/// The widgets (§5.9): Family (a list), Person (one person), Check in.
fn widget_hook(
    widget: i32,
    _tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    let k = kept(p)?;
    let now = crate::now_ms();
    let names = household(p);
    let people = find_logic::views::people(&k, &names, now, true, false);
    let provider = plenty_shell::widget::provider_of(p, widget).unwrap_or_default();
    if provider.ends_with("CheckinWidget") {
        return Some(
            plenty_shell::widget::WidgetView::new("fd_widget_checkin")
                .text("fd_checkin_title", &w("fd_check_in"))
                .text("fd_checkin_line", "")
                .open("fd_checkin_root", "checkin"),
        );
    }
    if provider.ends_with("PersonWidget") {
        let who = people.iter().find(|x| !x.me).or_else(|| people.first());
        return Some(match who {
            Some(x) => plenty_shell::widget::WidgetView::new("fd_widget_person")
                .text("fd_person_title", &x.name)
                .text("fd_person_line", &format!("{} · {}", x.where_, x.updated))
                .open("fd_person_root", &format!("person:{}", x.id)),
            None => plenty_shell::widget::WidgetView::new("fd_widget_person")
                .text("fd_person_title", &w("app_home_name"))
                .text("fd_person_line", "")
                .open("fd_person_root", ""),
        });
    }
    let rows: Vec<plenty_shell::widget::WidgetRow> = people
        .iter()
        .map(|x| {
            plenty_shell::widget::WidgetRow::new()
                .text("fd_row_name", &x.name)
                .text("fd_row_where", &x.where_)
                .open("fd_row_name", &format!("person:{}", x.id))
        })
        .collect();
    Some(
        plenty_shell::widget::WidgetView::new("fd_widget_family")
            .text("fd_family_title", &w("fd_family"))
            .rows("fd_family_list", "fd_family_row", rows)
            .empty("fd_family_list", "fd_family_title")
            .open("fd_family_root", ""),
    )
}

fn door_hook(_p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    None
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    if slint::android::init(app).is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    channels(phone);
    if let Ok(win) = FindWindow::new() {
        crate::run(&win, Rc::new(Android(phone)));
        if plenty_shell::tracking::is_on(phone) {
            sharing_loop(phone);
        }
        let _ = slint::ComponentHandle::run(&win);
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
    alarm: alarm_hook,
}
