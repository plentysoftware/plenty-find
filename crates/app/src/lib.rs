//! Plenty Find in Rust (design handover 2.0.0, outline 1.0.0): the screens wired to the app logic (`find-logic`),
//! the engine (`find`) and Plenty Core's pieces. The phone is reached only through [`AppPhone`] (the shell on
//! Android).

use std::cell::RefCell;
use std::rc::Rc;

use find_logic::keep::Kept;
use find_logic::phone::{jobs, Phone};
use find_logic::views::{Item, PersonCard};
use find_logic::{fill, pages, w, ACCENT, BAR};
use plenty_ui::settings::{ids, Page, Value};
use plenty_ui::shared::{Ctx, Nav, Shared, Tapped};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to the app's lints
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(FindWindow, app_icon);
plenty_ui::colour_glue!(FindWindow, 11);
plenty_ui::lock_glue!(FindWindow);
plenty_ui::join_glue!(FindWindow);

#[cfg(target_os = "android")]
mod android;
mod extra;
mod more_pages;
mod screens;

/// Find's own icons (`ui/icons`, from the design handover).
fn app_icon(name: &str) -> Option<&'static [u8]> {
    match name {
        "car" => Some(include_bytes!("../ui/icons/car.svg")),
        "checkin" => Some(include_bytes!("../ui/icons/checkin.svg")),
        "eye" => Some(include_bytes!("../ui/icons/eye.svg")),
        "map" | "layers" => Some(include_bytes!("../ui/icons/layers.svg")),
        "crash" => Some(include_bytes!("../ui/icons/crash.svg")),
        "sos" => Some(include_bytes!("../ui/icons/sos.svg")),
        "speed" => Some(include_bytes!("../ui/icons/speed.svg")),
        "group" => Some(include_bytes!("../ui/icons/group.svg")),
        "target" => Some(include_bytes!("../ui/icons/target.svg")),
        "directions" => Some(include_bytes!("../ui/icons/directions.svg")),
        "motion" => Some(include_bytes!("../ui/icons/motion.svg")),
        "cloudoff" => Some(include_bytes!("../ui/icons/cloudoff.svg")),
        "qr" => Some(include_bytes!("../ui/icons/qr.svg")),
        "ping-mark" => Some(include_bytes!("../ui/icons/ping-mark.svg")),
        _ => None,
    }
}

/// The app's own icon, for the Settings header card.
const APP_ICON: &[u8] = include_bytes!("../ui/logo.svg");

/// The tabs.
pub mod tab {
    /// Map.
    pub const MAP: i32 = 0;
    /// People.
    pub const PEOPLE: i32 = 1;
    /// Places.
    pub const PLACES: i32 = 2;
}

/// The screens.
pub mod screen {
    /// The tabs.
    pub const TABS: i32 = 0;
    /// Settings.
    pub const SETTINGS: i32 = 1;
    /// First open.
    pub const FIRST_OPEN: i32 = 2;
    /// A setup step (and Not connected).
    pub const STEP: i32 = 3;
    /// The bin.
    pub const BIN: i32 = 6;
    /// A page.
    pub const PAGE: i32 = 7;
    /// A form.
    pub const FORM: i32 = 8;
    /// Help (Plenty Core's page).
    pub const HELP: i32 = 9;
    /// Send feedback (Plenty Core's page).
    pub const FEEDBACK: i32 = 10;
}

/// What the screens need from the phone besides what the logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// Opens a link.
    fn open_link(&self, _url: &str) {}
    /// One of Android's own settings pages (`notifications`, `app`, `location`).
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Asks for a permission (`notifications`, `location`, `background`, `battery`).
    fn ask(&self, _permission: &str) {}
    /// What Find needs that's missing, worst first.
    fn missing(&self) -> Vec<find::health::Need> {
        Vec::new()
    }
    /// The phone's own dark mode is on.
    fn phone_dark(&self) -> bool {
        true
    }
    /// The phone's region.
    fn country(&self) -> String {
        "AU".into()
    }
    /// Android's fingerprint prompt for App lock.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        then(false);
    }
    /// Where the app was opened (a shortcut, a widget, the tile), once.
    fn opened_at(&self) -> Option<String> {
        None
    }
    /// Sets the icon's shortcuts (Check in, Get help, Pause sharing).
    fn set_shortcuts(&self) {}
    /// Opens the shared map under the screen.
    fn map_open(&self, _style: &str, _at: (f64, f64), _zoom: f64) {}
    /// Takes the map away.
    fn map_close(&self) {}
    /// People on the map (GeoJSON).
    fn map_people(&self, _geojson: &str) {}
    /// Circles on the map (GeoJSON).
    fn map_circles(&self, _geojson: &str) {}
    /// Moves the map.
    fn map_go(&self, _at: (f64, f64), _zoom: f64) {}
    /// A drag, a pinch and a tap handed on.
    fn map_gesture(&self, _kind: &str, _a: f32, _b: f32, _c: f32) {}
    /// The map's next event line.
    fn map_event(&self) -> Option<String> {
        None
    }
    /// The household's people (id, name), when joined.
    fn household(&self) -> Vec<(String, String)> {
        Vec::new()
    }
    /// The household's name, when joined.
    fn household_name(&self) -> Option<String> {
        None
    }
    /// Joined to Plenty Connect.
    fn joined(&self) -> bool {
        false
    }
    /// Joins with a pasted link; the problem in words if it didn't work.
    fn join(&self, _link: &str) -> Result<(), String> {
        Err(w("plenty_connect_bad_link"))
    }
    /// Starts (or updates) location sharing's service with its notification words.
    fn start_sharing(&self, _title: &str, _text: &str) {}
    /// Stops it.
    fn stop_sharing(&self) {}
    /// Tells the server someone's watching a person (live mode).
    fn watch(&self, _person: &str) {}
    /// Opens the phone app ready to call a number (never calls by itself).
    fn dial(&self, _number: &str) {}
    /// Android's share sheet with text.
    fn share_text(&self, _text: &str) {}
    /// Opens directions to a point (Plenty Maps or Android's chooser).
    fn directions(&self, _at: (f64, f64)) {}
    /// Android's own SMS screen with the number filled in (never sends by itself).
    fn message(&self, _number: &str) {}
    /// Android's share sheet with a file made here.
    fn share_file(&self, _name: &str, _mime: &str, _bytes: &[u8]) -> Result<(), String> {
        Err("Sharing a file isn't possible here.".into())
    }
    /// Asks the server for a share-for-a-while link, in the background (the answer arrives in `extra::SHARE`).
    fn make_share_link(&self, _label: &str, _minutes: i64, _show: &str) {}
    /// Asks the server for its countries, in the background (they arrive in `extra::COUNTRIES`).
    fn refresh_countries(&self) {}
    /// Asks the server to get a country's map, in the background (the answer arrives in `extra::ASKED`).
    fn ask_country(&self, _code: &str) {}
    /// Stops the Are you OK? ringing.
    fn stop_ring(&self) {}
    /// Notifications are allowed.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// Plenty Connect's client, when the shell has one.
    fn client(&self) -> Option<std::sync::Arc<plenty_sync::Client>> {
        None
    }
    /// Other ways to sync's state, for its pages.
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        None
    }
    /// Pairs with another phone (as Little Joey's and Bookmarks').
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        then(Err(w("plenty_sync_no_wifi")));
    }
    /// A sync with the paired phones now.
    fn other_sync(&self, _manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Scans a QR code with the camera: its text.
    fn scan_code(&self, _prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Unpairs the paired phone at `row`.
    fn unpair(&self, _row: usize) {}
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Writes a backup into the folder the person picked.
    fn backup_to_folder(&self, _k: &Kept, _tree: &str) -> Result<(), String> {
        Ok(())
    }
    /// Saves a file where the person chooses (Android's "create a document" picker): whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// How long Find has wanted a fix without one (ms), from the sharing service; 0 when it isn't waiting.
    fn no_fix_ms(&self) -> i64 {
        0
    }
    /// The test build (`org.plentysoftware.find.debug`), never the released app.
    fn test_build(&self) -> bool {
        false
    }
    /// The test build's Are you OK? started by hand: it rings as after a crash, and the countdown runs.
    fn test_crash(&self, _wait_s: i64) {}
    /// This phone's address on the Wi-Fi and the app's package, for Send to a device nearby; None off the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// Android's document picker, opened only when the person taps: the picked file's bytes.
    fn pick_file(&self, _mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// The join link the app was opened with (`plentyconnect://join?…`), if any.
    fn join_link_opened(&self) -> Option<String> {
        None
    }
    /// Plenty Core's join flow's phone side (the shell's `ShellJoin`, with Find's own join); None off the phone.
    fn join_host(&self) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        None
    }
    /// Countries the household's server has, with their copy on this phone: (code, name, state: "" none, "part"
    /// stopped part of the way, "kept", "fetching:<percent>").
    fn map_copies(&self) -> Vec<(String, String, String)> {
        Vec::new()
    }
    /// A country's copy: "get" (or carry on), "stop", "drop".
    fn map_copy(&self, _code: &str, _act: &str) -> Result<(), String> {
        Err(w("fd_needs_server"))
    }
    /// Your own photo for the household: picks one (true) and sends it, or goes back to initials (false).
    fn set_photo(&self, _pick: bool) {}
    /// What notifications show on the lock screen (`everything`, `words`, `nothing`).
    fn lock_screen(&self, _id: &str) {}
    /// The privacy round's settings applied (offline mode, the proxy, What this app sent); a proxy's problem.
    fn privacy_apply(&self, _shared: &Shared) -> Option<String> {
        None
    }
    /// What Privacy and security and About show of the privacy round.
    fn privacy(&self, _now: i64) -> plenty_ui::privacy::Privacy {
        plenty_ui::privacy::Privacy::default()
    }
    /// Send feedback's details: (Android's version, its API level, the phone's maker and model).
    fn about_phone(&self) -> (String, i32, String) {
        ("?".into(), 0, String::new())
    }
    /// The map's style for the source order (phone copy, server, OpenFreeMap when `fallback` allows it); "" when
    /// nothing may be used.
    fn map_style(&self, dark: bool, fallback: bool) -> String {
        if fallback {
            plenty_ui::pins::style(&plenty_ui::pins::Tiles::OpenFreeMap, dark)
        } else {
            String::new()
        }
    }
}

thread_local! {
    static WINDOW: RefCell<Option<slint::Weak<FindWindow>>> = const { RefCell::new(None) };
    static STATE: RefCell<Option<(St, Rc<dyn AppPhone>)>> = const { RefCell::new(None) };
}

/// The state and the phone, for answers that come back later (on the screen's thread).
pub(crate) fn with_state(f: impl FnOnce(&mut Ui, &dyn AppPhone)) {
    let got = STATE.with(|s| s.borrow().clone());
    if let Some((st, phone)) = got {
        if let Ok(mut g) = st.try_borrow_mut() {
            f(&mut g, phone.as_ref());
        }
    }
}

/// The window, while the app is open.
pub(crate) fn window() -> Option<FindWindow> {
    WINDOW.with(|w| w.borrow().as_ref().and_then(|w| w.upgrade()))
}

/// Everything the screens keep while the app is open.
pub struct Ui {
    pub(crate) k: Kept,
    pub(crate) nav: Nav,
    pub(crate) shared: Shared,
    pub(crate) undo: Option<String>,
    pub(crate) map_open: bool,
    pub(crate) stop: find::people::Stop,
    /// The page on screen 7, and where Back goes.
    pub(crate) page: screens::PageKind,
    pub(crate) back_to: Vec<screens::PageKind>,
    /// The first page was opened from Settings, so Back from it goes back there (not the Map).
    pub(crate) page_from_settings: bool,
    /// The join link last opened with, so it opens Join Plenty Connect once.
    pub(crate) join_link_seen: String,
    /// The person or place beside the list on a wide screen.
    pub(crate) side: Option<screens::PageKind>,
    /// Show only my area's size (km) and hours, picked on its page before Show only my area.
    pub(crate) area_pick: (u32, u32),
    pub(crate) form: screens::Form,
    pub(crate) asking: String,
    pub(crate) choosing: String,
    pub(crate) step: i32,
    pub(crate) pill: i32,
    pub(crate) people: Vec<PersonCard>,
    /// The place form's pin: the map's middle.
    pub(crate) pin: Option<(f64, f64)>,
    /// The share-for-a-while link made this session: its address and when it ends.
    pub(crate) share: Option<(String, i64)>,
    /// The server's countries have been heard this session.
    pub(crate) countries_heard: bool,
    /// A locked backup waiting for its password (the password dialog is open).
    pub(crate) locked_backup: Option<Vec<u8>>,
}

impl Ui {
    fn ctx(&self, phone: &dyn AppPhone) -> Ctx {
        let today = jiff::Timestamp::from_millisecond(phone.now())
            .map(|t| t.to_zoned(find_logic::phone::tz(phone)).date())
            .unwrap_or(jiff::civil::date(2026, 1, 1));
        Ctx {
            app: pages::app(),
            bar: BAR,
            accent: ACCENT,
            phone_country: phone.country(),
            phone_first_day: None,
            today: (
                i32::from(today.year()),
                today.month() as u32,
                today.day() as u32,
            ),
            licence: "GPL-3.0".into(),
            credits: pages::credits(),
            internet: true,
            your_data: Vec::new(),
            lock: {
                let l = self.lock();
                (l.on, l.after_ms)
            },
            online: Vec::new(),
            privacy: phone.privacy(phone.now()),
        }
    }

    pub(crate) fn page(&self, phone: &dyn AppPhone) -> Page {
        let people = phone.household();
        let joined = phone.joined();
        self.nav.page(&self.shared, &self.ctx(phone), &|id| {
            more_pages::own_page(self, phone, id)
                .or_else(|| pages::own_page(id, &self.k, &people, joined))
                .map(|mut p| {
                    // the test build only: Are you OK? started by hand, so the ring, the plain screen, the countdown
                    // and I'm OK can be checked on a phone without a crash (the alignment findings, 17 Dec)
                    // Maps › On this phone: each country the server has, kept here for no signal (Plenty Core
                    // 0.33.0's download that carries on); its row index is its country (`map_copy_tapped`)
                    if id == pages::MAPS {
                        let rows: Vec<plenty_ui::settings::Row> = phone
                            .map_copies()
                            .into_iter()
                            .map(|(_, name, state)| plenty_ui::settings::Row::Action {
                                title: name,
                                info: Some(match state.as_str() {
                                    "kept" => w("fd_copy_kept"),
                                    "part" => w("fd_copy_part"),
                                    s if s.starts_with("fetching:") => fill(
                                        "fd_copy_fetching",
                                        &[s.trim_start_matches("fetching:")],
                                    ),
                                    _ => w("fd_copy_none"),
                                }),
                                id: "map_copy",
                                value: Some(match state.as_str() {
                                    "kept" => w("fd_copy_remove"),
                                    "part" => w("fd_copy_carry_on"),
                                    s if s.starts_with("fetching:") => w("fd_copy_stop"),
                                    _ => w("fd_copy_keep"),
                                }),
                                danger: false,
                                icon: Some("download"),
                            })
                            .collect();
                        if !rows.is_empty() {
                            p.sections.push(plenty_ui::settings::Section {
                                label: Some(w("fd_copy_section")),
                                rows,
                            });
                        }
                    }
                    // Check-ins and help › Your photo (Plenty Connect's people photos): shown to your household
                    if id == pages::CHECKINS && phone.joined() {
                        p.sections.push(plenty_ui::settings::Section {
                            label: Some(w("fd_photo_section")),
                            rows: vec![
                                plenty_ui::settings::Row::Action {
                                    title: w("fd_photo_set"),
                                    info: Some(w("fd_photo_info")),
                                    id: "photo_set",
                                    value: None,
                                    danger: false,
                                    icon: Some("person"),
                                },
                                plenty_ui::settings::Row::Action {
                                    title: w("fd_photo_remove"),
                                    info: None,
                                    id: "photo_remove",
                                    value: None,
                                    danger: false,
                                    icon: None,
                                },
                            ],
                        });
                    }
                    if id == pages::DRIVING && phone.test_build() {
                        p.sections.push(plenty_ui::settings::Section {
                            label: Some(w("fd_test_build")),
                            rows: vec![plenty_ui::settings::Row::Action {
                                title: w("fd_test_crash"),
                                info: Some(w("fd_test_crash_info")),
                                id: "test_crash",
                                value: None,
                                danger: false,
                                icon: None,
                            }],
                        });
                    }
                    p
                })
        })
    }

    fn lock(&self) -> plenty_ui::lock::Lock {
        plenty_ui::lock::Lock::from_prefs(&self.k.state.shared)
    }

    fn keep_prefs(&mut self, lock: Option<&plenty_ui::lock::Lock>) {
        let l = lock.cloned().unwrap_or_else(|| self.lock());
        let mut m = self.shared.to_prefs();
        m.extend(l.to_prefs());
        self.k.state.shared = m;
        let _ = self.k.save();
    }
}

pub(crate) type St = Rc<RefCell<Ui>>;

pub(crate) fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    model(v.into_iter().map(SharedString::from).collect())
}

fn icon(n: &str) -> slint::Image {
    app_icon(n)
        .or_else(|| plenty_ui::icons::svg(n))
        .and_then(|b| slint::Image::load_from_svg_data(b).ok())
        .unwrap_or_default()
}

fn tabs() -> ModelRc<Tab> {
    let t = |label: &str, i: &str| Tab {
        label: w(label).into(),
        icon: icon(i),
        action: false,
    };
    model(vec![
        t("fd_tab_map", "map"),
        t("fd_tab_people", "person"),
        t("fd_tab_places", "place"),
    ])
}

fn apply_look(win: &FindWindow, st: &Ui, phone: &dyn AppPhone) {
    apply_theme(win, &st.shared.choices, phone.phone_dark(), BAR, ACCENT);
}

/// A page item for the screens.
pub(crate) fn item(i: &Item) -> PageItem {
    PageItem {
        kind: i.kind,
        id: i.id.clone().into(),
        title: i.title.clone().into(),
        line: i.line.clone().into(),
        value: i.value.clone().into(),
    }
}

pub(crate) fn items(v: &[Item]) -> ModelRc<PageItem> {
    model(v.iter().map(item).collect())
}

/// A person for the screens.
pub(crate) fn person(p: &PersonCard) -> PersonData {
    let photo = photo_of(&p.id);
    PersonData {
        id: p.id.clone().into(),
        initials: p.initials.clone().into(),
        colour: slint::Color::from_rgb_u8(
            (p.colour >> 16) as u8,
            (p.colour >> 8) as u8,
            p.colour as u8,
        ),
        name: p.name.clone().into(),
        r#where: p.where_.clone().into(),
        updated: p.updated.clone().into(),
        battery: p.battery.clone().into(),
        dim: p.dim,
        me: p.me,
        has_photo: photo.is_some(),
        photo: photo.unwrap_or_default(),
    }
}

/// A person's photo kept on this phone (the server's people photos, fetched by the sync).
fn photo_of(id: &str) -> Option<slint::Image> {
    let dir = PHOTOS.with(|d| d.borrow().clone())?;
    let path = dir.join(format!("{id}.jpg"));
    path.exists()
        .then(|| slint::Image::load_from_path(&path).ok())
        .flatten()
}

thread_local! {
    /// Where people photos are kept (`<data>/photos`), set at the start.
    static PHOTOS: RefCell<Option<std::path::PathBuf>> = const { RefCell::new(None) };
}

pub(crate) fn say(win: &FindWindow, text: &str, undo: bool) {
    win.set_message_undo(undo);
    win.set_message(text.into());
}

pub(crate) fn show_settings(win: &FindWindow, st: &Ui, phone: &dyn AppPhone) {
    let p = st.page(phone);
    let main = st.nav.depth() == 0;
    win.set_settings_title(p.title.clone().into());
    win.set_settings_header(if main {
        w("app_home_name").into()
    } else {
        p.title.clone().into()
    });
    win.set_settings_line(p.description.clone().into());
    let people = phone.household();
    let joined = phone.joined();
    let icon = st.nav.header_icon(&st.shared, &st.ctx(phone), &|id| {
        more_pages::own_page(st, phone, id).or_else(|| pages::own_page(id, &st.k, &people, joined))
    });
    let (img, has, is_app) = settings_header_icon(&icon, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&p));
}

/// Settings opened at a page (or the main page with "").
pub(crate) fn open_settings(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, page: &str) {
    st.nav = Nav::default();
    if !page.is_empty() {
        st.nav.open(page);
    }
    win.set_screen(screen::SETTINGS);
    screens::close_map(st, phone);
    show_settings(win, st, phone);
}

fn settings_tapped(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, s: usize, r: usize) {
    let page = st.page(phone);
    let Some(row) = page.sections.get(s).and_then(|x| x.rows.get(r)).cloned() else {
        return;
    };
    // Maps › On this phone: the row is its country
    if matches!(
        row.base(),
        plenty_ui::settings::Row::Action { id: "map_copy", .. }
    ) {
        let first = page
            .sections
            .get(s)
            .and_then(|sec| {
                sec.rows.iter().position(|x| {
                    matches!(x, plenty_ui::settings::Row::Action { id: "map_copy", .. })
                })
            })
            .unwrap_or(0);
        if let Some((code, _, state)) = phone.map_copies().get(r.saturating_sub(first)).cloned() {
            let act = match state.as_str() {
                "kept" => "drop",
                s if s.starts_with("fetching:") => "stop",
                _ => "get",
            };
            match phone.map_copy(&code, act) {
                Ok(()) if act == "get" => say(win, &w("fd_copy_started"), false),
                Ok(()) => {}
                Err(e) => say(win, &e, false),
            }
            close_map_style(st, phone);
        }
        show_settings(win, st, phone);
        return;
    }
    // Who can see me's people rows open that person's page
    if page.id == pages::WHO && s == 1 {
        let others: Vec<(String, String)> = phone
            .household()
            .into_iter()
            .filter(|(id, _)| *id != st.k.state.me)
            .collect();
        if let Some((id, name)) = others.get(r) {
            screens::open_page(
                win,
                st,
                phone,
                screens::PageKind::Who(id.clone(), name.clone()),
            );
        }
        return;
    }
    match st.nav.tap(&row) {
        Tapped::Opened => show_settings(win, st, phone),
        Tapped::Choose {
            title,
            options,
            chosen,
        } => {
            st.choosing.clear();
            win.set_choice_title(title.into());
            win.set_choice_options(strings(options));
            win.set_choice_index(chosen as i32);
            win.set_dialog(1);
        }
        Tapped::Set(key, v) => set_value(win, st, phone, &key, &v),
        Tapped::Action(id) if more_pages::other_sync_action(win, st, phone, &id, r) => {}
        Tapped::Action(id) => settings_action(win, st, phone, &id),
        Tapped::Colour => {
            if let plenty_ui::settings::Row::Colour {
                title,
                key,
                palette,
                chosen,
                ..
            } = row.base().clone()
            {
                open_colour(win, &title, key, &palette, chosen);
            }
        }
        Tapped::Open(url) => phone.open_link(&url),
        Tapped::Join => open_join(win, phone),
        Tapped::Move(m) => more_pages::moved(win, st, phone, m),
        Tapped::Nothing => {}
    }
}

fn set_value(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str, v: &Value) {
    if key == "sync_minutes" {
        if let Value::Int(m) = v {
            st.k.state.sync_minutes = *m;
            let _ = st.k.save();
            if phone.joined() {
                phone.every(jobs::SYNC, *m);
            }
        }
        show_settings(win, st, phone);
        return;
    }
    if st.shared.set(key, v) {
        st.keep_prefs(None);
        if key == "plenty_secure_screen" {
            phone.secure_screen(matches!(v, Value::Bool(true)));
        }
        if key == "plenty_offline" || key == "plenty_proxy" {
            if let Some(problem) = phone.privacy_apply(&st.shared) {
                say(win, &problem, false);
            }
        }
    } else if pages::set(&mut st.k, key, v) && key == "sharing.on" {
        screens::sharing(st, phone);
    }
    let _ = st.k.save();
    if key == "notify.lock_screen" {
        phone.lock_screen(&st.k.text(key));
    }
    if key == "history.keep_days" || key == "drives.keep" {
        find_logic::more::keep_changed(&st.k, phone);
    }
    apply_look(win, st, phone);
    show_settings(win, st, phone);
}

fn settings_action(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    match id {
        // Plenty Core 0.33.0's own Help and Send feedback pages (Help opened the GitHub README in another app, and
        // Send feedback the mail chooser straight away)
        "help" => open_help(win),
        "help_web" => phone.open_link(&plenty_ui::help::web_page(&pages::app())),
        "android_notifications" | "notifications" => phone.open_system("notifications"),
        "plenty_bin" | "bin" | "recycle_bin" => screens::show_bin(win, st),
        "app_lock" => {
            let lock = st.lock();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lock);
        }
        "sync_now" => {
            say(win, &w("plenty_connect_syncing"), false);
            phone.run_job(jobs::SYNC, true);
        }
        // every way in to joining opens Plenty Core's one flow (Use Plenty Connect, or Scan and Paste)
        "paste" | "join" => open_join(win, phone),
        "android_permissions" | "location" => phone.open_system("app"),
        // already allowed: Android's own page for the app, where Battery › Unrestricted is, with a word on what to do
        "battery_guide" => {
            if phone.missing().contains(&find::health::Need::Battery) {
                phone.ask("battery");
            } else {
                say(win, &w("fd_battery_guide"), false);
                phone.open_system("app");
            }
        }
        "feedback" => {
            win.set_fb_details(feedback_details(phone).into());
            win.set_screen(screen::FEEDBACK);
        }
        "privacy_link" => phone.open_link("https://apps.plentysoftware.org/privacy/"),
        "made_by" | "source" => phone.open_link("https://github.com/plentysoftware/plenty-find"),
        // Help's Plenty Software row (Plenty Core before housekeeping-core passes it here)
        "plenty_software" => phone.open_link(plenty_ui::actions::WEBSITE),
        "reset_settings" => {
            st.k.settings = serde_json::Map::new();
            let _ = st.k.save();
            show_settings(win, st, phone);
        }
        "noop" => {}
        "photo_set" => phone.set_photo(true),
        "photo_remove" => phone.set_photo(false),
        id if privacy_action(id) => show_settings(win, st, phone),
        "test_crash" if phone.test_build() => phone.test_crash(st.k.num("crash.wait")),
        other if more_pages::action(win, st, phone, other) => {}
        other => screens::own_action(win, st, phone, other),
    }
}

/// The map draws again from its newest source next time (a copy kept or removed).
fn close_map_style(st: &mut Ui, phone: &dyn AppPhone) {
    screens::close_map(st, phone);
}

/// Join Plenty Connect: Plenty Core's one flow over everything (Plenty Core 0.33.0).
pub(crate) fn open_join(win: &FindWindow, phone: &dyn AppPhone) {
    if let Some(host) = phone.join_host() {
        join_open(win, host);
    }
}

/// Opened with a join link (`plentyconnect://join?…`, a QR code scanned by the phone's camera app): Join Plenty
/// Connect opens with the link in its box, one tap on Join. Each link once.
fn join_link_opened(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(link) = phone.join_link_opened() else {
        return;
    };
    if st.join_link_seen == link || plenty_sync::link::JoinLink::read(&link).is_none() {
        return;
    }
    st.join_link_seen = link.clone();
    open_join(win, phone);
    plenty_join_with(|f| f.typed(&link));
    plenty_join_show(win);
}

/// Joined from the flow: what the old paste dialog did once the server said yes.
pub(crate) fn joined_now(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.k.state.phone_only = false;
    let _ = st.k.save();
    let m = st.k.state.sync_minutes;
    phone.every(jobs::SYNC, if m > 0 { m } else { 15 });
    phone.run_job(jobs::SYNC, true);
    if st.k.state.welcomed {
        if win.get_screen() == screen::SETTINGS {
            show_settings(win, st, phone);
        } else {
            screens::show_tab(win, st, phone);
        }
    } else {
        screens::first_steps(win, st, phone, true);
    }
}

/// Help: Find's own questions, then the family's.
fn open_help(win: &FindWindow) {
    let own: Vec<(String, String)> = (1..=5)
        .map(|i| (w(&format!("fd_help_q{i}")), w(&format!("fd_help_a{i}"))))
        .collect();
    let items: Vec<HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(model(items));
    win.set_screen(screen::HELP);
}

/// What this app sent's Clear this list (Plenty Core's privacy round answers it on the phone).
fn privacy_action(id: &str) -> bool {
    id == plenty_ui::privacy::CLEAR_SENT && {
        clear_sent();
        true
    }
}

#[cfg(target_os = "android")]
fn clear_sent() {
    plenty_shell::privacy_round::clear_sent();
}

#[cfg(not(target_os = "android"))]
fn clear_sent() {}

/// Android's version from its API level ("16" for 36), for Send feedback's details.
pub(crate) fn android_version(sdk: i32) -> String {
    match sdk {
        36 => "16",
        35 => "15",
        34 => "14",
        33 => "13",
        31 | 32 => "12",
        30 => "11",
        29 => "10",
        28 => "9",
        26 | 27 => "8",
        _ => "?",
    }
    .into()
}

/// What Send feedback's tick box adds.
fn feedback_details(phone: &dyn AppPhone) -> String {
    let (android, sdk, phone_name) = phone.about_phone();
    plenty_ui::feedback::details(
        &w("app_name"),
        Some(find_logic::VERSION),
        None,
        &android,
        sdk,
        "",
        &phone_name,
    )
}

/// Undo: a delete comes back.
fn undo(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if let Some(id) = st.undo.take() {
        let _ = st.k.put_back(&id);
    }
    win.set_message(SharedString::new());
    screens::show_tab(win, st, phone);
}

/// Starts the app on the window.
pub fn run(win: &FindWindow, phone: Rc<dyn AppPhone>) {
    let dir = phone
        .data_dir()
        .unwrap_or_else(|| std::env::temp_dir().join("find"));
    let Ok(mut k) = Kept::open(&dir) else {
        phone.log("start: the store couldn't open");
        return;
    };
    k.state.zone = phone.zone();
    let shared = Shared::from_prefs(&k.state.shared);
    PHOTOS.with(|d| *d.borrow_mut() = Some(dir.join("photos")));
    // the privacy round and the lock screen's words at the start (Plenty Core 0.33.0)
    let _ = phone.privacy_apply(&shared);
    phone.lock_screen(&k.text("notify.lock_screen"));
    let st: St = Rc::new(RefCell::new(Ui {
        k,
        nav: Nav::default(),
        shared,
        undo: None,
        map_open: false,
        stop: find::people::Stop::Opening,
        page: screens::PageKind::None,
        back_to: Vec::new(),
        page_from_settings: false,
        join_link_seen: String::new(),
        side: None,
        area_pick: (find::area::DEFAULT_KM, find::area::DEFAULT_HOURS),
        form: screens::Form::default(),
        asking: String::new(),
        choosing: String::new(),
        step: 0,
        pill: 0,
        people: Vec::new(),
        pin: None,
        share: None,
        countries_heard: false,
        locked_backup: None,
    }));
    words(win);
    win.set_tabs(tabs());
    {
        let mut s = st.borrow_mut();
        phone.secure_screen(s.shared.hide_screens);
        apply_look(win, &s, phone.as_ref());
        if s.k.state.welcomed {
            win.set_screen(screen::TABS);
            win.set_tab(tab::MAP);
            screens::sharing(&s, phone.as_ref());
        } else {
            win.set_screen(screen::FIRST_OPEN);
        }
        screens::show_tab(win, &mut s, phone.as_ref());
    }
    if phone.joined() {
        let m = st.borrow().k.state.sync_minutes;
        phone.every(jobs::SYNC, if m > 0 { m } else { 15 });
        phone.run_job(jobs::SYNC, true);
        phone.refresh_countries();
    }
    phone.every(jobs::TIDY, 24 * 60);
    wire(win, &st, &phone);
    STATE.with(|s| *s.borrow_mut() = Some((st.clone(), phone.clone())));
    WINDOW.with(|w| *w.borrow_mut() = Some(win.as_weak()));
    {
        let weak = win.as_weak();
        let st2 = st.clone();
        let p2 = phone.clone();
        wire_colour(win, move |key, colour| {
            let (Some(win), Ok(mut s)) = (weak.upgrade(), st2.try_borrow_mut()) else {
                return;
            };
            s.shared.set(key, &Value::Int(i64::from(colour)));
            s.keep_prefs(None);
            apply_look(&win, &s, p2.as_ref());
            show_settings(&win, &s, p2.as_ref());
        });
    }
    {
        let (st_get, st_put, w2, p2) = (st.clone(), st.clone(), win.as_weak(), phone.clone());
        wire_lock(
            win,
            move || st_get.try_borrow().map(|s| s.lock()).unwrap_or_default(),
            move |lock, outcome| {
                let Ok(mut s) = st_put.try_borrow_mut() else {
                    return;
                };
                s.keep_prefs(Some(&lock));
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == screen::SETTINGS {
                        show_settings(&win, &s, p2.as_ref());
                    }
                }
            },
            {
                let p3 = phone.clone();
                move |then| p3.ask_fingerprint(then)
            },
        );
    }
    phone.set_shortcuts();
    {
        let mut s = st.borrow_mut();
        let lock = s.lock();
        if lock.locks(phone.now()) {
            open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
        }
        if let Some(place) = phone.opened_at() {
            screens::opened(win, &mut s, phone.as_ref(), &place);
        }
        join_link_opened(win, &mut s, phone.as_ref());
    }
    // the map's events each fifth of a second; the tab from what's kept every 5 seconds; watching renewed each minute
    let timer = slint::Timer::default();
    {
        let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
        let mut ticks: u32 = 0;
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(200),
            move || {
                let (Some(win), Ok(mut s)) = (weak.upgrade(), st.try_borrow_mut()) else {
                    return;
                };
                ticks = ticks.wrapping_add(1);
                while let Some(line) = phone.map_event() {
                    screens::map_event(&win, &mut s, phone.as_ref(), &line);
                }
                if let Some(place) = phone.opened_at() {
                    screens::opened(&win, &mut s, phone.as_ref(), &place);
                }
                if ticks.is_multiple_of(5) {
                    join_link_opened(&win, &mut s, phone.as_ref());
                }
                extra::drain(&win, &mut s, phone.as_ref());
                // Are you OK?'s seconds, each second; at nought the family is told (unless the background did)
                if ticks.is_multiple_of(5)
                    && win.get_screen() == screen::PAGE
                    && matches!(s.page, screens::PageKind::AreYouOk(_))
                {
                    if extra::take_crash(phone.now(), false).is_some() {
                        phone.stop_ring();
                        let live = s.k.num("help.live").max(30) * 60_000;
                        let _ = find_logic::act::alert(&s.k, phone.as_ref(), "crash", 0.0, live);
                        phone.run_job(jobs::SYNC, true);
                        say(&win, "Your family has been told where you are.", false);
                        screens::page_back(&win, &mut s, phone.as_ref());
                    } else {
                        screens::show_page(&win, &mut s, phone.as_ref());
                    }
                }
                if ticks.is_multiple_of(1500) && phone.joined() {
                    phone.refresh_countries();
                }
                if ticks.is_multiple_of(25) {
                    if let Ok(k) = Kept::open(s.k.dir()) {
                        // the background's records and state, read fresh (another thread writes them)
                        s.k.state.last_fix = k.state.last_fix;
                        s.k.state.last_server = k.state.last_server;
                        s.k.state.country.code = k.state.country.code.clone();
                    }
                    if win.get_screen() == screen::TABS {
                        screens::show_tab(&win, &mut s, phone.as_ref());
                    }
                }
                if ticks.is_multiple_of(300) {
                    if let screens::PageKind::Person(id, _) = &s.page {
                        if win.get_screen() == screen::PAGE {
                            phone.watch(id);
                        }
                    }
                }
            },
        );
    }
    std::mem::forget(timer);
}

fn words(win: &FindWindow) {
    let fo = plenty_ui::first_open::one_screen_join(&w("app_name"), &w("fd_promise"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_main(w("fd_start_fresh").into());
    win.set_fo_second(w("fd_bring_in_backup").into());
    win.set_fo_third(w("fd_join_connect").into());
    win.set_fo_link(w("fd_privacy_link").into());
    win.set_w_save(w("fd_save").into());
    win.set_w_settings(w("settings").into());
    win.set_w_check_in(w("fd_check_in").into());
    win.set_w_map_style(w("fd_map_style").into());
    win.set_w_more(w("fd_more").into());
    win.set_w_locate(w("fd_centre_on_me").into());
    // Plenty Core's own words for the bin, with its days filled in
    let bin = plenty_ui::bin::words();
    win.set_bin_explain(bin.explain.into());
    win.set_bin_nothing(bin.nothing.into());
    win.set_bin_empty_label(bin.empty.into());
    win.set_bin_restore(bin.restore.into());
    win.set_w_cancel(w("cancel").into());
    win.set_w_close(w("plenty_core_back").into());
}

fn wire(win: &FindWindow, st: &St, phone: &Rc<dyn AppPhone>) {
    macro_rules! on {
        ($name:ident, |$w:ident, $s:ident, $p:ident $(, $a:ident : $t:ty)*| $body:block) => {{
            let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
            win.$name(move |$($a: $t),*| {
                let Some($w) = weak.upgrade() else { return Default::default() };
                let Ok(mut guard) = st.try_borrow_mut() else { return Default::default() };
                let $s: &mut Ui = &mut guard;
                let $p: &dyn AppPhone = phone.as_ref();
                $body
            });
        }};
    }
    on!(on_undo, |win, st, phone| {
        undo(&win, st, phone);
    });
    on!(on_side_tapped, |win, st, phone, id: SharedString| {
        screens::side_tapped(&win, st, phone, &id);
    });
    on!(on_tab_chosen, |win, st, phone, i: i32| {
        st.side = None;
        win.set_side_open(false);
        win.set_tab(i);
        win.set_search(SharedString::new());
        st.pill = 0;
        screens::show_tab(&win, st, phone);
    });
    on!(on_settings_opened, |win, st, phone| {
        open_settings(&win, st, phone, "");
    });
    on!(on_searched, |win, st, phone, _t: SharedString| {
        screens::show_tab(&win, st, phone);
    });
    on!(on_pill_tapped, |win, st, phone, i: i32| {
        st.pill = i.max(0);
        screens::show_tab(&win, st, phone);
    });
    on!(on_title_tapped, |win, st, phone| {
        screens::open_page(&win, st, phone, screens::PageKind::SwitchTo);
    });
    on!(on_check_in, |win, st, phone| {
        screens::open_page(&win, st, phone, screens::PageKind::CheckIn);
    });
    // the header's Map style picks the map's look straight away (it opened Settings › Maps, and Back went to Settings)
    on!(on_map_style, |win, st, phone| {
        let _ = phone;
        st.choosing = "map_style".into();
        win.set_choice_title(w("fd_map_style").into());
        win.set_choice_options(strings(vec![
            w("fd_style_theme"),
            w("fd_style_dark"),
            w("fd_style_light"),
        ]));
        let chosen = match st.k.text("maps.style").as_str() {
            "dark" => 1,
            "light" => 2,
            _ => 0,
        };
        win.set_choice_index(chosen);
        win.set_dialog(1);
    });
    on!(on_more, |win, st, phone| {
        screens::open_page(&win, st, phone, screens::PageKind::More);
    });
    on!(on_strip_pressed, |win, st, phone| {
        screens::strip_pressed(&win, st, phone);
    });
    on!(on_map_moved, |win, st, phone, dx: f32, dy: f32| {
        let _ = (win, st);
        phone.map_gesture("drag", dx, dy, 0.0);
    });
    on!(on_map_zoomed, |win, st, phone, f: f32, x: f32, y: f32| {
        let _ = (win, st);
        phone.map_gesture("zoom", f, x, y);
    });
    on!(on_map_tapped, |win, st, phone, x: f32, y: f32| {
        let _ = (win, st);
        phone.map_gesture("tap", x, y, 0.0);
    });
    on!(on_map_locate, |win, st, phone| {
        let _ = win;
        if let Some(h) = find_logic::act::here(&st.k) {
            phone.map_go((h.lat, h.lon), 15.0);
        }
    });
    on!(on_handle_tapped, |win, st, phone| {
        st.stop = st.stop.up(st.people.len());
        screens::show_tab(&win, st, phone);
    });
    on!(on_panel_swiped, |win, st, phone, up: bool| {
        st.stop = if up {
            st.stop.up(st.people.len())
        } else {
            st.stop.down()
        };
        screens::show_tab(&win, st, phone);
    });
    on!(on_person_tapped, |win, st, phone, id: SharedString| {
        screens::open_person(&win, st, phone, &id);
    });
    on!(on_main_tapped, |win, st, phone| {
        screens::main_tapped(&win, st, phone);
    });
    on!(on_item_tapped, |win, st, phone, id: SharedString| {
        screens::item_tapped(&win, st, phone, &id);
    });
    on!(on_fo_start, |win, st, phone| {
        screens::first_steps(&win, st, phone, false);
    });
    on!(on_fo_backup, |win, st, phone| {
        open_settings(&win, st, phone, ids::YOUR_DATA);
    });
    on!(on_fo_join, |win, st, phone| {
        settings_action(&win, st, phone, "paste");
    });
    on!(on_fo_privacy, |win, st, phone| {
        let _ = (win, st);
        phone.open_link("https://apps.plentysoftware.org/privacy/");
    });
    on!(on_s_main_tapped, |win, st, phone| {
        screens::step_main(&win, st, phone);
    });
    on!(on_s_second_tapped, |win, st, phone| {
        screens::step_second(&win, st, phone);
    });
    on!(on_s_item, |win, st, phone, id: SharedString| {
        screens::step_item(&win, st, phone, &id);
    });
    on!(on_link_cancelled, |win, st, phone| {
        let _ = phone;
        st.locked_backup = None;
        win.set_link_secret(false);
    });
    on!(on_link_done, |win, st, phone, text: SharedString| {
        let _ = phone;
        // the dialog now only asks a locked backup's password (joining is Plenty Core's flow)
        if st.locked_backup.is_some() {
            more_pages::backup_password(&win, st, &text);
        }
    });
    on!(on_help_web, |win, st, phone| {
        settings_action(&win, st, phone, "help_web");
    });
    on!(on_fb_sent, |win,
                     st,
                     phone,
                     email: bool,
                     message: SharedString,
                     add: bool| {
        let _ = st;
        let form = plenty_ui::feedback::Form::new(&pages::app(), &feedback_details(phone));
        let link = if email {
            form.email(&message, add)
        } else {
            form.github(&message, add)
        };
        match link {
            Some(l) => phone.open_link(&l),
            None => say(&win, &w("plenty_core_feedback_empty"), false),
        }
    });
    on!(on_page_back, |win, st, phone| {
        screens::page_back(&win, st, phone);
    });
    on!(on_pg_tapped, |win, st, phone, id: SharedString| {
        screens::page_tapped(&win, st, phone, &id);
    });
    on!(on_pg_main_tapped, |win, st, phone| {
        screens::page_main(&win, st, phone);
    });
    on!(on_fm_text, |win, st, phone, i: i32, t: SharedString| {
        let _ = phone;
        screens::form_set(&win, st, i.max(0) as usize, Some(t.to_string()), None);
    });
    on!(on_fm_chip, |win, st, phone, i: i32, j: i32| {
        let _ = phone;
        screens::form_set(&win, st, i.max(0) as usize, None, Some(j.max(0) as usize));
    });
    on!(on_fm_choose, |win, st, phone, i: i32| {
        let _ = phone;
        screens::form_choose(&win, st, i.max(0) as usize);
    });
    on!(on_fm_switch, |win, st, phone, i: i32, on: bool| {
        let _ = phone;
        let v = if on { "on".to_string() } else { String::new() };
        screens::form_set(&win, st, i.max(0) as usize, Some(v), None);
    });
    on!(on_fm_save, |win, st, phone| {
        screens::save_form(&win, st, phone);
    });
    on!(on_form_back, |win, st, phone| {
        screens::form_back(&win, st, phone);
    });
    on!(on_asked, |win, st, phone, yes: bool| {
        screens::asked(&win, st, phone, yes);
    });
    on!(on_settings_back, |win, st, phone| {
        if st.nav.back() {
            show_settings(&win, st, phone);
        } else {
            win.set_screen(if st.k.state.welcomed {
                screen::TABS
            } else {
                screen::FIRST_OPEN
            });
            screens::show_tab(&win, st, phone);
        }
    });
    on!(
        on_settings_searched,
        |win, st, phone, text: SharedString| {
            st.nav.query = text.to_string();
            show_settings(&win, st, phone);
        }
    );
    on!(on_settings_tapped, |win, st, phone, s: i32, r: i32| {
        settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
    });
    on!(
        on_settings_toggled,
        |win, st, phone, s: i32, r: i32, _on: bool| {
            settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
        }
    );
    on!(on_chose, |win, st, phone, i: i32| {
        if !st.choosing.is_empty() {
            screens::chose(&win, st, phone, i);
        } else {
            let pick = (i >= 0).then_some(i as usize);
            if let Some((key, v)) = st.nav.chose(pick) {
                set_value(&win, st, phone, &key, &v);
            }
        }
    });
    on!(on_bin_restored, |win, st, phone, i: i32| {
        let _ = phone;
        if let Some((id, _, _)) = st.k.in_bin().get(i.max(0) as usize).cloned() {
            let _ = st.k.put_back(&id);
        }
        screens::show_bin(&win, st);
    });
    on!(on_bin_empty, |win, st, phone| {
        let _ = st.k.store.empty_bin(phone.now(), true);
        screens::show_bin(&win, st);
    });
}

/// Now, ms since 1970.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// What Who can see me's person page shows (used by `screens`).
pub(crate) fn who_items(st: &Ui, person: &str, name: &str) -> Vec<Item> {
    use find::visibility::What;
    let v = find_logic::act::visibility(&st.k);
    let mut out = vec![Item::label(&format!("What {name} can see of you"))];
    for wh in What::ALL {
        let on = v.sees(person, wh);
        out.push(Item::row(
            &format!("vis:{}", wh.key()),
            wh.row(),
            "",
            if on { "On" } else { "Off" },
        ));
    }
    out.push(Item::row(
        "",
        "Crash and help alerts",
        "In an emergency, anyone in your family may be the one who can help.",
        "Always",
    ));
    out.push(Item::button(
        "stop_sharing",
        &fill("fd_sharing_with", &[name]).replace("Sharing with", "Stop sharing with"),
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake(std::path::PathBuf);
    impl Phone for Fake {
        fn now(&self) -> i64 {
            1_797_204_600_000
        }
        fn zone(&self) -> String {
            "Australia/Brisbane".into()
        }
        fn seed(&self) -> u64 {
            1
        }
        fn data_dir(&self) -> Option<std::path::PathBuf> {
            Some(self.0.clone())
        }
    }
    impl AppPhone for Fake {}

    #[test]
    fn the_app_starts_and_every_tab_and_settings_page_shows() {
        let dir = std::env::temp_dir().join(format!("find-app-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let Ok(win) = FindWindow::new() else {
            return;
        };
        let phone: Rc<dyn AppPhone> = Rc::new(Fake(dir.clone()));
        run(&win, phone.clone());
        assert_eq!(win.get_screen(), screen::FIRST_OPEN);
        win.invoke_fo_start();
        assert_eq!(win.get_screen(), screen::STEP);
        for _ in 0..4 {
            win.invoke_s_main_tapped();
        }
        assert_eq!(win.get_screen(), screen::TABS);
        for t in 0..3 {
            win.invoke_tab_chosen(t);
        }
        win.invoke_main_tapped();
        assert_eq!(win.get_screen(), screen::FORM);
        win.invoke_form_back();
        win.invoke_settings_opened();
        assert_eq!(win.get_screen(), screen::SETTINGS);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
