//! On Android: the app's start, the shell's hooks (sharing in the background, sync, the nightly clean-up, the
//! widgets) and the phone's side of the logic's `Phone` and the screens' [`crate::AppPhone`], all through Plenty
//! Core's shell (`tracking`, `presence`, the shared map).

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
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
        listen(p);
        while plenty_shell::tracking::is_on(p) {
            ticks += 1;
            let now = crate::now_ms();
            if let Ok(fresh) = Kept::open(&dir) {
                // settings changed on screen are read each round
                k.settings = fresh.settings;
                k.state.phone_only = fresh.state.phone_only;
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
            if let Some(c) = found.crash {
                // the Are you OK? screen; the family is told only if nobody answers (the app's page)
                android.show(&Notice {
                    id: 900,
                    channel: find::words::Channel::Alerts.id().into(),
                    title: w("fd_are_you_ok"),
                    text: find::words::are_you_ok("your family"),
                    open: format!("crash:{}", c.t),
                });
            }
            for e in &found.places {
                let kind = match e {
                    find::places::Event::Arrived(_) => "arrived",
                    find::places::Event::Left(_) => "left",
                };
                let _ = find_logic::act::alert(&k, &android, kind, 0.0, 0);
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
            let urgent = ask.live || !found.places.is_empty() || found.crash.is_some();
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

/// Background work: sharing (the service's job), Plenty Connect's sync, the nightly clean-up.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    if job == plenty_shell::tracking::JOB {
        sharing_loop(p);
        return true;
    }
    let Ok(_one) = HOOKS.lock() else { return false };
    let Some(mut k) = kept(p) else { return true };
    let android = Android(p);
    if job.starts_with(jobs::SYNC) {
        if let Some(c) = client(p).filter(|c| c.is_joined()) {
            let _ = find_logic::sync::round(&c, &mut k, &android);
        }
    }
    if job.starts_with(jobs::TIDY) {
        let _ = find_logic::act::tidy(&k, &android);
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
}
