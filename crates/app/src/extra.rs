//! The newer pieces of Find's screens: Export my history, the typed Keep, the check-in messages, medical notes and
//! your number (forms on Settings), Are you OK? (the countdown after a possible crash, with Plenty Core's ring), the
//! share-for-a-while link with its QR code, the travelling panel (a country the server hasn't got), the server's
//! countries, and Call and Message (Android's own dial and SMS screens, never calling or sending by itself).

use std::sync::Mutex;

use find_logic::views::{self, Item};
use find_logic::{act, more, w};
use slint::SharedString;

use crate::screens::{self, Form, PageKind};
use crate::{model, say, screen, strings, AppPhone, FindWindow, FormField, Ui};

/// A crash waiting for an answer: (when it happened, when the family is told). Whoever takes it tells them.
pub(crate) static CRASH: Mutex<Option<(i64, i64)>> = Mutex::new(None);
/// A share-for-a-while link made in the background: the address and when it ends, or the problem.
pub(crate) static SHARE: Mutex<Option<Result<(String, i64), String>>> = Mutex::new(None);
/// One of the server's countries: (code, name, bytes, ready).
pub(crate) type Country = (String, String, u64, bool);
/// The server's countries heard in the background.
pub(crate) static COUNTRIES: Mutex<Option<Vec<Country>>> = Mutex::new(None);
/// What the server said to asking for a country: (code, the words to show).
pub(crate) static ASKED: Mutex<Option<(String, String)>> = Mutex::new(None);

/// Takes the crash waiting, if its time has come (`now` past its deadline) or `always`.
pub(crate) fn take_crash(now: i64, always: bool) -> Option<i64> {
    let mut c = CRASH.lock().ok()?;
    match *c {
        Some((t, due)) if always || now >= due => {
            *c = None;
            Some(t)
        }
        _ => None,
    }
}

/// The settings forms this module keeps.
pub(crate) fn is_settings_form(kind: &str) -> bool {
    matches!(
        kind,
        "keep_typed" | "checkin_messages" | "help_notes" | "my_number"
    )
}

/// Settings actions this module answers; false when it isn't one.
pub(crate) fn own_action(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) -> bool {
    match id {
        "export_history" => {
            if more::days_kept(&st.k) == 0 {
                nothing_to_export(win, st);
                return true;
            }
            st.choosing = "export_history".into();
            win.set_choice_title("Export my history · Which kind of file?".into());
            win.set_choice_options(strings(vec![
                "GPX · maps and fitness apps".into(),
                "KML · Google Earth".into(),
                "CSV · a spreadsheet".into(),
            ]));
            win.set_choice_index(0);
            win.set_dialog(1);
            true
        }
        k if is_settings_form(k) => {
            open_form(win, st, phone, k);
            true
        }
        _ => false,
    }
}

/// Export my history in the chosen format, through Android's share sheet.
pub(crate) fn export(win: &FindWindow, st: &Ui, phone: &dyn AppPhone, format: usize) {
    let today = jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(find_logic::phone::tz(phone)).date().to_string())
        .unwrap_or_default();
    match more::export_history(&st.k, format, &today) {
        Some((name, mime, bytes)) => {
            if let Err(e) = phone.share_file(&name, mime, &bytes) {
                say(win, &e, false);
            }
        }
        None => say(win, "No history to export yet.", false),
    }
}

/// Nothing kept yet: said in a dialog with OK that stays until it's read (a passing message under the page was easy
/// to miss, and the screens walk took it for a page change and went back a page).
fn nothing_to_export(win: &FindWindow, st: &mut Ui) {
    st.asking = "info".into();
    win.set_ask_title("Export my history".into());
    win.set_ask_text(
        "No history to export yet. Find keeps where you've been once location is on and it's had a day to gather it."
            .into(),
    );
    win.set_ask_yes(w("ok").into());
    win.set_ask_no(SharedString::new());
    win.set_ask_danger(false);
    win.set_dialog(9);
}

/// A settings form (the typed Keep, check-in messages, medical notes, your number).
pub(crate) fn open_form(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, kind: &str) {
    screens::close_map(st, phone);
    let field = |kind: i32, key: &str, label: &str, value: &str, hint: &str| FormField {
        kind,
        key: key.into(),
        label: label.into(),
        value: value.into(),
        hint: hint.into(),
        ..FormField::default()
    };
    let mut f: Vec<FormField> = Vec::new();
    let title = match kind {
        "keep_typed" => {
            let days = st.k.num("history.keep_days");
            let now = if days > 0 {
                days.to_string()
            } else {
                String::new()
            };
            f.push(field(1, "days", "Days to keep (1 to 3650)", &now, "30"));
            f.push(field(
                4,
                "",
                "Anything older is cleared by itself each night, on this phone and on the server, and waits in the recycle bin for 30 days.",
                "",
                "",
            ));
            "Keep history for".to_string()
        }
        "checkin_messages" => {
            let msgs = find_logic::pages::checkin_messages(&st.k);
            for i in 0..6 {
                let m = msgs.get(i).map_or("", String::as_str);
                f.push(field(
                    0,
                    &format!("m{i}"),
                    &format!("Message {}", i + 1),
                    m,
                    "",
                ));
            }
            f.push(field(
                4,
                "",
                "These are the chips on Check in. Empty ones are left out.",
                "",
                "",
            ));
            "Check-in messages".to_string()
        }
        "help_notes" => {
            f.push(field(
                0,
                "notes",
                "Medical notes",
                &st.k.text("help.notes"),
                "Allergies, medicines, who to call",
            ));
            f.push(field(
                4,
                "",
                "Shown to your family with a help or crash alert. Plain text only, not medical advice. Leave it empty to turn it off.",
                "",
                "",
            ));
            "Medical notes for family".to_string()
        }
        _ => {
            let n = more::number_of(&st.k, &st.k.state.me).unwrap_or_default();
            f.push(field(0, "number", "Your phone number", &n, "+61 4…"));
            f.push(field(
                4,
                "",
                "Your family's Call and Message buttons use it. It goes only to your household's own server. Leave it empty to take it away.",
                "",
                "",
            ));
            "Your number".to_string()
        }
    };
    st.form = Form {
        kind: kind.into(),
        fields: f
            .iter()
            .map(|x| (x.key.to_string(), x.value.to_string(), 0))
            .collect(),
        changed: false,
        id: String::new(),
    };
    win.set_fm_map(false);
    win.set_fm_title(title.into());
    win.set_fm_fields(model(f));
    win.set_fm_problem(SharedString::new());
    win.set_screen(screen::FORM);
}

/// Saves a settings form; back to Settings when it worked.
pub(crate) fn save_form(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let vals: Vec<(String, String)> = st
        .form
        .fields
        .iter()
        .map(|f| (f.0.clone(), f.1.trim().to_string()))
        .collect();
    let get = |k: &str| {
        vals.iter()
            .find(|f| f.0 == k)
            .map(|f| f.1.clone())
            .unwrap_or_default()
    };
    let kind = st.form.kind.clone();
    let result: Result<(), String> = match kind.as_str() {
        "keep_typed" => match get("days").parse::<i64>() {
            Ok(d) if (1..=3650).contains(&d) => {
                st.k.set("history.keep_days", serde_json::json!(d));
                let _ = st.k.save();
                more::keep_changed(&st.k, phone);
                Ok(())
            }
            _ => Err("Type a number of days from 1 to 3650.".into()),
        },
        "checkin_messages" => {
            let list: Vec<String> = (0..6)
                .map(|i| get(&format!("m{i}")))
                .filter(|m| !m.is_empty())
                .map(|m| m.chars().take(60).collect())
                .collect();
            if list.is_empty() {
                Err("Keep at least one message.".into())
            } else {
                st.k.set("checkin.messages", serde_json::json!(list));
                st.k.save()
            }
        }
        "help_notes" => {
            let notes: String = get("notes").chars().take(500).collect();
            st.k.set("help.notes", serde_json::json!(notes));
            st.k.save()
        }
        _ => more::set_number(&st.k, phone, &get("number")),
    };
    match result {
        Ok(()) => {
            st.form = Form::default();
            phone.run_job(find_logic::phone::jobs::SYNC, true);
            back_to_settings(win, st, phone);
        }
        Err(e) => win.set_fm_problem(e.into()),
    }
}

/// Leaves a settings form for Settings.
pub(crate) fn back_to_settings(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.form = Form::default();
    win.set_screen(screen::SETTINGS);
    crate::show_settings(win, st, phone);
}

// ---------------------------------------------------------------- Are you OK?

/// The Are you OK? page (Pic 30): the seconds left, I'm OK, Tell my family now, Call 000.
pub(crate) fn are_you_ok(
    win: &FindWindow,
    st: &Ui,
    phone: &dyn AppPhone,
) -> (String, Vec<Item>, String) {
    win.set_pg_alarm(true);
    let now = phone.now();
    let left = CRASH
        .lock()
        .ok()
        .and_then(|c| c.map(|(_, due)| ((due - now) / 1000).max(0)));
    let number = find::settings::emergency_number(&phone.country());
    let mut v = Vec::new();
    match left {
        Some(s) => {
            v.push(Item::number(
                "Find felt what could be a crash.",
                &format!("{s}"),
                "seconds until your family is told where you are",
            ));
            v.push(Item::button("crash_tell", "Tell my family now"));
        }
        None => v.push(Item::note(
            "Nothing is waiting. If you need help, use Get help.",
        )),
    }
    if st.k.on("crash.offer_000") {
        v.push(Item::button(
            "crash_dial",
            &find_logic::fill("fd_call_number", &[number]),
        ));
    }
    v.push(Item::note(
        "Crash detection can miss a crash or mistake a bump for one. It doesn't call emergency services for you.",
    ));
    let main = if left.is_some() {
        "I'm OK".to_string()
    } else {
        String::new()
    };
    (w("fd_are_you_ok"), v, main)
}

/// I'm OK: nobody is told.
pub(crate) fn im_ok(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let _ = take_crash(0, true);
    phone.stop_ring();
    say(win, "Glad you're OK. Nobody was told.", false);
    screens::page_back(win, st, phone);
}

/// A button on Are you OK?.
pub(crate) fn are_you_ok_tapped(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    match id {
        "crash_tell" => {
            if take_crash(0, true).is_some() {
                phone.stop_ring();
                let live = st.k.num("help.live").max(30) * 60_000;
                let _ = act::alert(&st.k, phone, "crash", 0.0, live);
                phone.run_job(find_logic::phone::jobs::SYNC, true);
                say(win, "Your family has been told where you are.", false);
            }
            screens::page_back(win, st, phone);
        }
        "crash_dial" => phone.dial(find::settings::emergency_number(&phone.country())),
        _ => {}
    }
}

// ---------------------------------------------------------------- share for a while

pub(crate) fn qr_image(text: &str) -> slint::Image {
    match plenty_ui::qr::rgba(text, 8) {
        Some((wd, ht, bytes)) => {
            slint::Image::from_rgba8(
                slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&bytes, wd, ht),
            )
        }
        None => slint::Image::default(),
    }
}

/// Share for a while (Pic 27): how long, then the link, its QR code and Share.
pub(crate) fn share_page(
    win: &FindWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    joined: bool,
) -> (String, Vec<Item>, String) {
    let now = phone.now();
    if st.share.as_ref().is_some_and(|(_, ends)| *ends <= now) {
        st.share = None;
    }
    let mut v = vec![Item::note(
        "For someone outside the household, like a friend picking you up. They see your first name and where you are, in a browser with no app, until the link ends.",
    )];
    match &st.share {
        Some((url, ends)) => {
            v.push(Item::number(
                "Your link",
                url,
                &format!("Ends {}", views::clock(*ends, &st.k)),
            ));
            win.set_pg_qr(qr_image(url));
            v.push(Item {
                kind: 8,
                title: "The link as a QR code, to scan from this screen".into(),
                ..Item::default()
            });
            v.push(Item::button("share_send", "Share the link"));
            v.push(Item::note(
                "An admin can stop it early on the Plenty Connect web page.",
            ));
        }
        None if joined => {
            v.push(Item::label("How long?"));
            v.push(Item::button("share:60", "For 1 hour"));
            v.push(Item::button("share:240", "For 4 hours"));
            v.push(Item::button("share:1440", "For a day"));
            v.push(Item::note(&w("fd_share_needs_public")));
        }
        None => v.push(Item::note(&w("fd_needs_server"))),
    }
    (w("fd_share_for_a_while"), v, String::new())
}

/// A button on Share for a while.
pub(crate) fn share_tapped(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if let Some(m) = id.strip_prefix("share:") {
        let minutes = m.parse::<i64>().unwrap_or(60);
        phone.make_share_link(&w("fd_share_for_a_while"), minutes, "spot");
        say(win, "Making the link…", false);
    } else if id == "share_send" {
        if let Some((url, _)) = &st.share {
            phone.share_text(url);
        }
    }
}

// ---------------------------------------------------------------- countries and travelling

/// The travelling panel (Pic 15): a country the household's server hasn't got.
pub(crate) fn travel(code: &str) -> (String, Vec<Item>, String) {
    let name = plenty_ui::region::country_name(code);
    let v = vec![
        Item::note(&format!(
            "Get maps for {name}? The server at home downloads them, so everyone's map there comes from home. Until it's done, the map comes from OpenFreeMap."
        )),
        Item::button("travel_no", "Not now"),
    ];
    (format!("You're in {name}"), v, "Get maps".to_string())
}

/// Get maps.
pub(crate) fn travel_get(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, code: &str) {
    phone.ask_country(code);
    if !st.k.state.asked.iter().any(|c| c == code) {
        st.k.state.asked.push(code.to_string());
        let _ = st.k.save();
    }
    say(
        win,
        &format!(
            "Asking the server at home for the map of {}…",
            plenty_ui::region::country_name(code)
        ),
        false,
    );
    screens::page_back(win, st, phone);
}

/// Offers the country this phone is in when the server hasn't got it (once a day per country, and not one asked for).
pub(crate) fn maybe_offer(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(code) = st.k.state.country.code.clone() else {
        return;
    };
    if !phone.joined() || st.k.state.phone_only || !st.countries_heard {
        return;
    }
    let has = st.k.state.countries.iter().any(|c| c.0 == code);
    if has || st.k.state.asked.contains(&code) {
        return;
    }
    if st.k.state.country.offer(phone.now(), &code) {
        let _ = st.k.save();
        screens::open_page(win, st, phone, PageKind::Travel(code));
    }
}

/// Takes in what the background found: a share link, the server's countries, a country asked for.
pub(crate) fn drain(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let share = SHARE.lock().ok().and_then(|mut s| s.take());
    match share {
        Some(Ok(link)) => {
            st.share = Some(link);
            if st.page == PageKind::ShareLink && win.get_screen() == screen::PAGE {
                screens::show_page(win, st, phone);
            }
        }
        Some(Err(e)) => say(win, &e, false),
        None => {}
    }
    if let Some(list) = COUNTRIES.lock().ok().and_then(|mut c| c.take()) {
        st.k.state.countries = list;
        st.countries_heard = true;
        let _ = st.k.save();
    }
    if let Some((_, words)) = ASKED.lock().ok().and_then(|mut a| a.take()) {
        say(win, &words, false);
        phone.refresh_countries();
    }
}

/// Call or Message someone: the number they gave, through Android's own dial or SMS screen.
pub(crate) fn call_or_message(
    win: &FindWindow,
    st: &Ui,
    phone: &dyn AppPhone,
    person: &str,
    name: &str,
    call: bool,
) {
    match more::number_of(&st.k, person) {
        Some(n) if call => phone.dial(&n),
        Some(n) => phone.message(&n),
        None => say(
            win,
            &format!("{name} hasn't added their number yet. They can, in Find's Settings › Check-ins and help."),
            false,
        ),
    }
}
