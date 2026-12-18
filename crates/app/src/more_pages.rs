//! Settings › Plenty Connect, Backups, Permissions and Other ways to sync: Plenty Core's pages filled with what Find
//! has (the audit of 17 Dec 2026 found these rows only reopened the main page). Plenty Connect syncs the `find`
//! collection; Other ways to sync sends the same records to a paired phone on the same Wi-Fi when this phone isn't
//! joined; Backups keep a backup a day (the newest 7) and a second copy in a folder the person picks, and bring one
//! back in (Settings › Backups, Your data's Choose what to import and Move from a file, and first open's Bring in a
//! backup, which opens Your data): Android's document picker, opened only when the person taps.

use find_logic::phone::jobs;
use find_logic::{fill, w};
use plenty_ui::settings::{ids, Page, Row, Section};

use crate::screens::{self, PageKind};
use crate::{say, screen, show_settings, AppPhone, FindWindow, Ui};

/// The page for `id` when it's one of these, or None.
pub(crate) fn own_page(st: &Ui, phone: &dyn AppPhone, id: &str) -> Option<Page> {
    match id {
        ids::CONNECT => Some(connect_page(st, phone)),
        ids::BACKUPS => Some(backups_page(st, phone)),
        ids::PERMISSIONS => Some(permissions_page(phone)),
        other => other_sync_page(phone, other),
    }
}

/// Settings › Plenty Connect, with what Find sends and what stays on this phone.
pub(crate) fn connect_page(st: &Ui, phone: &dyn AppPhone) -> Page {
    use plenty_ui::settings::{Connect, Encrypted, SyncNow};
    let c = phone.client();
    let joined = c.as_ref().is_some_and(|c| c.is_joined());
    let encrypted = match c.as_ref() {
        Some(c) if c.needs_rejoin() => Encrypted::Rejoin,
        Some(c) if c.is_key_checked() => Encrypted::Yes,
        Some(c) if c.is_encrypted() => Encrypted::Unchecked,
        _ => Encrypted::No,
    };
    let minutes = st.k.state.sync_minutes;
    let mut p = plenty_ui::settings::connect(&Connect {
        description: None,
        note: None,
        joined,
        needs_rejoin: c.as_ref().is_some_and(|c| c.needs_rejoin()),
        server: c.as_ref().and_then(|c| c.server_name()),
        person: c.as_ref().and_then(|c| c.person_name()),
        device: c.as_ref().and_then(|c| c.device_name()),
        home: c.as_ref().and_then(|c| c.home()),
        away: c.as_ref().and_then(|c| c.away()),
        encrypted,
        last_sync: st.k.state.last_server,
        now: phone.now(),
        last_problem: None,
        sync_now: SyncNow::Idle,
        waiting_for: None,
        every: if minutes > 0 { minutes } else { 15 },
        kinds: Vec::new(),
        stays_here: Vec::new(),
        welcome_back: None,
    });
    // joining is by pasting the link (Find's own dialog)
    for s in &mut p.sections {
        s.rows
            .retain(|r| !matches!(r, Row::Action { id: "scan", .. }));
    }
    p.sections.retain(|s| !s.rows.is_empty());
    p.sections.push(Section {
        label: Some(w("fd_what_sends")),
        rows: vec![
            plenty_ui::settings::make::note(&w("fd_sends_list")),
            plenty_ui::settings::make::note(&w("fd_stays_here")),
        ],
    });
    p
}

/// Settings › Backups: a backup a day, the newest 7 kept, Back up now, a folder the person picks.
pub(crate) fn backups_page(st: &Ui, phone: &dyn AppPhone) -> Page {
    let last = phone
        .data_dir()
        .map(|d| find_logic::data::last_backup(&d.join("backups")))
        .unwrap_or(0);
    let tree = &st.k.state.backup_tree;
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: (!tree.is_empty()).then(|| w("fd_picked_folder")),
        every: "DAILY".into(),
        password: false,
        joined: false,
        to_connect: false,
        last,
        now: phone.now(),
        problem: None,
        keep: 7,
    });
    p.description = w("fd_backups_desc");
    for s in &mut p.sections {
        s.rows.retain(|r| matches!(r, Row::Action { .. }));
    }
    p.sections.retain(|s| !s.rows.is_empty());
    p.sections.push(Section {
        label: None,
        rows: vec![Row::Action {
            title: w("fd_bring_back"),
            info: Some(w("fd_bring_back_info")),
            id: "bring_back",
            value: None,
            danger: false,
            icon: Some("import"),
        }],
    });
    p
}

/// Settings › Permissions: what Fix Find checks, each asked for again from its row.
pub(crate) fn permissions_page(phone: &dyn AppPhone) -> Page {
    use find::health::Need as N;
    let missing = phone.missing();
    let need = |n: N, id: &'static str, title: &str, why: &str| plenty_ui::settings::Need {
        id,
        title: w(title),
        why: w(why),
        allowed: !missing.contains(&n),
    };
    plenty_ui::settings::permissions(
        &[
            need(
                N::LocationOn,
                "perm:location_on",
                "fd_perm_location_on",
                "fd_perm_location_on_why",
            ),
            need(
                N::AllTheTime,
                "perm:background",
                "fd_perm_background",
                "fd_perm_background_why",
            ),
            need(
                N::Precise,
                "perm:location",
                "fd_perm_precise",
                "fd_perm_precise_why",
            ),
            need(
                N::Battery,
                "perm:battery",
                "fd_perm_battery",
                "fd_perm_battery_why",
            ),
            need(
                N::Notifications,
                "perm:notifications",
                "plenty_perm_notifications",
                "fd_perm_notifications_why",
            ),
        ],
        Vec::new(),
    )
}

/// Settings' actions for these pages; true when it was one of them.
pub(crate) fn action(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) -> bool {
    if let Some(which) = id.strip_prefix("perm:") {
        phone.ask(which);
        return true;
    }
    match id {
        "leave" | "leave_all" => leave_ask(win, st, id == "leave_all"),
        "backup_now" => back_up_now(win, st, phone),
        "backup_folder" | "choose_folder" => pick_backup_folder(phone),
        "bring_back" | "choose_import" => pick_backup(phone),
        "choose_export" => share_backup(win, st, phone),
        _ => return false,
    }
    true
}

/// Transfer between devices' buttons and Your data's What's stored (Plenty Core 0.32.0's `Tapped::Move`): each one
/// does what it says (they did nothing before: the alignment findings, 17 Dec 2026).
pub(crate) fn moved(
    win: &FindWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    m: plenty_ui::transfer::Move,
) {
    use plenty_ui::transfer::Move;
    match m {
        Move::Save => save_everything(win, st, phone),
        Move::Share => share_backup(win, st, phone),
        Move::Nearby => send_nearby(win, st, phone),
        Move::FromFile => pick_backup(phone),
        Move::Scan => scan_nearby(phone),
        Move::WhatsStored => whats_stored(win, st, phone),
    }
}

/// Save to a folder: the Export everything file, where the person chooses.
fn save_everything(win: &FindWindow, st: &Ui, phone: &dyn AppPhone) {
    match find_logic::data::backup(&st.k, phone) {
        Ok(zip) => phone.save_file(
            &find_logic::data::backup_name(phone),
            "application/zip",
            zip,
            Box::new(|ok| {
                later(move |win, _st, _phone| {
                    if ok {
                        say(win, &w("fd_move_saved"), false);
                    }
                });
            }),
        ),
        Err(e) => say(win, &e, false),
    }
}

/// Send to a device nearby: everything offered once over the Wi-Fi, its code on a page for the other device to scan.
/// The page closes itself once the other device has it.
fn send_nearby(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((host, package)) = phone.nearby() else {
        say(win, &w("plenty_move_no_wifi"), false);
        return;
    };
    let zip = match find_logic::data::backup(&st.k, phone) {
        Ok(z) => z,
        Err(e) => {
            say(win, &e, false);
            return;
        }
    };
    match find_logic::plenty_backup::lan::send(&host, &package, &w("app_home_name"), zip) {
        Ok((offer, sender)) => {
            screens::open_page(win, st, phone, PageKind::Nearby(offer.link()));
            std::thread::spawn(move || {
                let sent = sender.join().unwrap_or(false);
                later(move |win, st, phone| {
                    if matches!(st.page, PageKind::Nearby(_)) {
                        screens::page_back(win, st, phone);
                    }
                    if sent {
                        say(win, &w("plenty_move_nearby_done"), false);
                    }
                });
            });
        }
        Err(_) => say(win, &w("plenty_move_no_wifi"), false),
    }
}

/// Scan another device's code: what it offers, fetched over the Wi-Fi and brought in as a backup file would be.
fn scan_nearby(phone: &dyn AppPhone) {
    phone.scan_code(
        &w("plenty_move_scan"),
        Box::new(|code| {
            let Some(code) = code else { return };
            later(move |win, _st, _phone| {
                let Some(offer) = find_logic::plenty_backup::lan::Offer::parse(code.trim()) else {
                    say(win, &w("fd_move_failed"), false);
                    return;
                };
                say(win, &w("fd_move_receiving"), false);
                std::thread::spawn(move || {
                    let mut got = Vec::new();
                    let ok = find_logic::plenty_backup::lan::receive(&offer, &mut got).is_ok();
                    later(move |win, st, phone| {
                        if ok && !got.is_empty() {
                            bring_back(win, st, phone, &got);
                        } else {
                            say(win, &w("fd_move_failed"), false);
                        }
                    });
                });
            });
        }),
    );
}

/// What's stored: how many places, groups, check-ins and days of history Find keeps, and the space it takes.
fn whats_stored(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    use find::model::Kind;
    let n = |k: Kind| st.k.all(k).len().to_string();
    // history comes in batches (`<person>.h.<day>.<n>`): count the days
    let days: std::collections::BTreeSet<String> =
        st.k.all(Kind::History)
            .into_iter()
            .filter_map(|r| {
                let (who, rest) = r.id.split_once(".h.")?;
                Some(format!("{who}.{}", rest.split('.').next()?))
            })
            .collect();
    let own = vec![
        fill("fd_stored_places", &[&n(Kind::Place)]),
        fill("fd_stored_groups", &[&n(Kind::Group)]),
        fill("fd_stored_history", &[&days.len().to_string()]),
        fill("fd_stored_drives", &[&n(Kind::Drive)]),
        fill("fd_stored_bin", &[&st.k.in_bin().len().to_string()]),
    ];
    let dir = phone.data_dir();
    let (title, text) = plenty_ui::transfer::whats_stored(dir.as_deref(), &own);
    ask(win, st, "stored", &title, &text, &w("ok"), "", false);
}

/// A question on Find's dialog, answered in [`asked`].
#[allow(clippy::too_many_arguments)]
fn ask(
    win: &FindWindow,
    st: &mut Ui,
    about: &str,
    title: &str,
    text: &str,
    yes: &str,
    no: &str,
    danger: bool,
) {
    st.asking = about.to_string();
    win.set_ask_title(title.into());
    win.set_ask_text(text.into());
    win.set_ask_yes(yes.into());
    win.set_ask_no(no.into());
    win.set_ask_danger(danger);
    win.set_dialog(9);
}

/// This page's questions answered; true when it was one of them.
pub(crate) fn asked(phone: &dyn AppPhone, about: &str, yes: bool) -> bool {
    match about {
        "leave_all" | "leave_one" => {
            if yes {
                leave(phone, about == "leave_all");
            }
        }
        "pair" => pair_answered(yes),
        "stored" => {}
        _ => return false,
    }
    true
}

fn leave_ask(win: &FindWindow, st: &mut Ui, all: bool) {
    let (title, text) = if all {
        (
            w("plenty_connect_leave_all"),
            w("plenty_connect_leave_all_info"),
        )
    } else {
        (
            w("plenty_connect_leave"),
            w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
        )
    };
    ask(
        win,
        st,
        if all { "leave_all" } else { "leave_one" },
        &title,
        &text,
        &title,
        &w("cancel"),
        true,
    );
}

fn leave(phone: &dyn AppPhone, all: bool) {
    let Some(c) = phone.client() else { return };
    std::thread::spawn(move || {
        let r: Result<(), String> = c.leave(all).map_err(|e| e.message);
        later(move |win, st, phone| {
            if r.is_ok() {
                phone.every(jobs::SYNC, 0);
            }
            let said = r
                .map(|()| w("plenty_connect_left_keep"))
                .unwrap_or_else(|e| e);
            say(win, &said, false);
            show_settings(win, st, phone);
        });
    });
}

/// Back up now: a backup into the app's own folder (the newest 7 kept), and into the picked folder if there is one.
fn back_up_now(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(dir) = phone.data_dir().map(|d| d.join("backups")) else {
        return;
    };
    let mut r = find_logic::data::daily_backup(&st.k, phone, &dir);
    if r.is_ok() && !st.k.state.backup_tree.is_empty() {
        r = phone.backup_to_folder(&st.k, &st.k.state.backup_tree);
    }
    say(
        win,
        &r.map(|()| w("fd_backed_up")).unwrap_or_else(|e| e),
        false,
    );
    show_settings(win, st, phone);
}

/// Your data's Choose what to export: a backup through Android's share sheet.
fn share_backup(win: &FindWindow, st: &Ui, phone: &dyn AppPhone) {
    let r = find_logic::data::backup(&st.k, phone).and_then(|zip| {
        phone.share_file(
            &find_logic::data::backup_name(phone),
            "application/zip",
            &zip,
        )
    });
    if let Err(e) = r {
        say(win, &e, false);
    }
}

/// Bring a backup back in: the person picks the file (Android's document picker).
fn pick_backup(phone: &dyn AppPhone) {
    phone.pick_file(
        "application/*",
        Box::new(|got| {
            let Some(file) = got else { return };
            later(move |win, st, phone| bring_back(win, st, phone, &file));
        }),
    );
}

/// Brings a picked backup back in; a locked one asks for its password first.
fn bring_back(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, file: &[u8]) {
    use find_logic::data::{restore, Problem};
    match restore(&mut st.k, phone, file, None) {
        Err(Problem::NeedsPassword) => {
            st.locked_backup = Some(file.to_vec());
            win.set_link_title(w("fd_backup_password_title").into());
            win.set_link_hint(w("fd_backup_password_hint").into());
            win.set_link_text(slint::SharedString::new());
            win.set_link_problem(w("fd_backup_locked").into());
            win.set_link_secret(true);
            win.set_dialog(8);
        }
        Err(p) => say(win, &p.words(), false),
        Ok(b) => {
            say(win, &b.words(), false);
            show_settings(win, st, phone);
        }
    }
}

/// The password typed for the waiting locked backup: opened away from the screen (it's slow on purpose), then
/// brought in; a wrong one says so and the dialog stays.
pub(crate) fn backup_password(win: &FindWindow, st: &mut Ui, password: &str) {
    let Some(file) = st.locked_backup.clone() else {
        return;
    };
    if password.is_empty() {
        win.set_link_problem(w("fd_backup_locked").into());
        return;
    }
    win.set_link_problem(w("fd_bringing_back").into());
    let password = password.to_string();
    std::thread::spawn(move || {
        let r = find_logic::data::unlock(&file, &password);
        later(move |win, st, phone| {
            // cancelled meanwhile
            if st.locked_backup.is_none() {
                return;
            }
            match r {
                Ok(zip) => {
                    st.locked_backup = None;
                    win.set_link_secret(false);
                    win.set_dialog(0);
                    // the opened backup isn't locked, so it goes straight in
                    bring_back(win, st, phone, &zip);
                }
                Err(p) => win.set_link_problem(p.words().into()),
            }
        });
    });
}

fn pick_backup_folder(phone: &dyn AppPhone) {
    phone.pick_folder(Box::new(|got| {
        let Some(tree) = got else { return };
        later(move |win, st, phone| {
            st.k.state.backup_tree = tree.clone();
            let _ = st.k.save();
            if let Err(e) = phone.backup_to_folder(&st.k, &tree) {
                say(win, &e, false);
            }
            show_settings(win, st, phone);
        });
    }));
}

// ---------------------------------------------------------------- Sync with another device

/// Pairing: stops the code being shown, and the person's answer to "Check the code".
#[derive(Default)]
struct Pairing {
    stop: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    answer: Option<std::sync::mpsc::Sender<bool>>,
    running: bool,
}

thread_local! {
    static PAIRING: std::cell::RefCell<Pairing> = std::cell::RefCell::new(Pairing::default());
}

fn pairing<R>(f: impl FnOnce(&mut Pairing) -> R) -> R {
    PAIRING.with(|p| f(&mut p.borrow_mut()))
}

/// Later on the screen's thread, with the window and the state.
fn later(f: impl FnOnce(&FindWindow, &mut Ui, &dyn AppPhone) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        let Some(win) = crate::window() else { return };
        crate::with_state(|st, phone| f(&win, st, phone));
    });
}

/// Other ways to sync's pages (Plenty Core's), or None.
pub(crate) fn other_sync_page(phone: &dyn AppPhone, id: &str) -> Option<Page> {
    use plenty_ui::settings;
    if ![ids::OTHER_SYNC, settings::PHONE, "pair"].contains(&id) {
        return None;
    }
    let mut o = phone.other_sync_status()?;
    o.running = o.running || pairing(|p| p.running);
    Some(match id {
        ids::OTHER_SYNC => settings::other_sync(&o),
        settings::PHONE => settings::phone_sync(&o),
        _ => settings::pair_page(&w("app_name")),
    })
}

/// Other ways to sync's actions; true when it was one of them.
pub(crate) fn other_sync_action(
    win: &FindWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    row: usize,
) -> bool {
    match id {
        "phone_sync_now" => sync_now(win, st, phone),
        "pair" => {
            st.nav.open("pair");
            show_settings(win, st, phone);
        }
        "pair_show" => pair(phone, None),
        "pair_scan" => {
            phone.scan_code(
                &w("plenty_sync_scan_prompt"),
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    later(move |win, _st, phone| {
                        say(win, &w("plenty_sync_connecting"), false);
                        pair(phone, Some(code));
                    });
                }),
            );
        }
        "unpair" => {
            phone.unpair(row);
            show_settings(win, st, phone);
        }
        _ => return false,
    }
    true
}

/// Sync now with the paired phones.
fn sync_now(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if pairing(|p| p.running) {
        return;
    }
    pairing(|p| p.running = true);
    say(win, &w("plenty_sync_syncing"), false);
    show_settings(win, st, phone);
    phone.other_sync(
        true,
        Box::new(move |problem| {
            later(move |win, st, phone| {
                pairing(|p| p.running = false);
                say(
                    win,
                    &problem.unwrap_or_else(|| w("plenty_sync_done")),
                    false,
                );
                if win.get_screen() == screen::SETTINGS {
                    show_settings(win, st, phone);
                }
            });
        }),
    );
}

fn pair(phone: &dyn AppPhone, scanned: Option<String>) {
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    if scanned.is_none() {
        if let Some(old) = pairing(|p| p.stop.replace(stop.clone())) {
            old.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let check: Box<dyn Fn(String, String) -> bool + Send + Sync> = Box::new(|name, code| {
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        later(move |win, st, _phone| {
            pairing(|p| p.answer = Some(tx));
            win.set_dialog(0);
            let (title, body, yes, no) = plenty_ui::settings::pair_check(&name, &code);
            ask(win, st, "pair", &title, &body, &yes, &no, false);
        });
        rx.recv_timeout(std::time::Duration::from_secs(180))
            .unwrap_or(false)
    });
    phone.pair(
        scanned,
        Box::new(|link| {
            later(move |win, st, phone| {
                screens::open_page(win, st, phone, PageKind::PairCode(link));
            });
        }),
        check,
        stop,
        Box::new(|r| {
            later(move |win, st, phone| {
                pairing(|p| {
                    p.stop = None;
                    p.answer = None;
                });
                if win.get_dialog() == 9 && st.asking == "pair" {
                    st.asking.clear();
                    win.set_dialog(0);
                }
                // the code's page closes once paired or stopped
                if matches!(st.page, PageKind::PairCode(_)) {
                    st.page = PageKind::None;
                    st.back_to.clear();
                    win.set_screen(screen::SETTINGS);
                }
                match r {
                    Ok(name) => {
                        if st.nav.stack.last().map(String::as_str) == Some("pair") {
                            st.nav.stack.pop();
                        }
                        say(win, &fill("plenty_sync_paired_with", &[&name]), false);
                        show_settings(win, st, phone);
                        sync_now(win, st, phone);
                    }
                    Err(problem) if problem.is_empty() => show_settings(win, st, phone),
                    Err(problem) => {
                        say(win, &problem, false);
                        show_settings(win, st, phone);
                    }
                }
            });
        }),
    );
}

/// The code was closed: nobody can use it any more.
pub(crate) fn code_closed() {
    if let Some(stop) = pairing(|p| p.stop.take()) {
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The answer to "Check the code".
fn pair_answered(yes: bool) {
    if let Some(tx) = pairing(|p| p.answer.take()) {
        let _ = tx.send(yes);
    }
}
