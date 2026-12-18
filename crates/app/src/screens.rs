//! Find's screens: the three tabs (with the map and the people panel), the pages (a person, a day, drives, a drive,
//! Check in, Show only my area, Switch to, Invite, Share for a while, Get help, Fix Find, Who can see me for one
//! person), the setup steps, the forms (a place, a group) and the bin.

use find::health::{strip, strip_line, Need, Strip};
use find::people::Stop;
use find_logic::act;
use find_logic::views::{self, Item};
use find_logic::{fill, w};
use slint::SharedString;

use crate::{
    items, model, person, say, screen, strings, tab, AppPhone, FindWindow, FormField, PanelRow, Ui,
};

/// What the page screen shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PageKind {
    /// Nothing.
    #[default]
    None,
    /// A person (id, name).
    Person(String, String),
    /// A person's day (id, name, day offset back from today).
    Day(String, String, i64),
    /// A person's drives (id, name).
    Drives(String, String),
    /// A drive (person id, start).
    Drive(String, i64),
    /// Check in.
    CheckIn,
    /// Show only my area.
    Area,
    /// Switch to (groups).
    SwitchTo,
    /// Invite.
    Invite,
    /// Share for a while.
    ShareLink,
    /// Get help.
    Help,
    /// Help sent.
    HelpSent,
    /// Fix Find.
    Fix,
    /// Who can see me, one person (id, name).
    Who(String, String),
    /// The Map's ⋮ menu as a page.
    More,
    /// Are you OK? after a possible crash (when it happened).
    AreYouOk(i64),
    /// Travelling: a country the server hasn't got (its code).
    Travel(String),
    /// Other ways to sync's pairing code: the link as a QR code for the other phone to scan.
    PairCode(String),
    /// A saved place (its id): what it is, Change and Delete.
    Place(String),
    /// Transfer between devices' Send to a device nearby: the offer's link as a QR code for the other device.
    Nearby(String),
}

/// The form on screen 8.
#[derive(Debug, Clone, Default)]
pub struct Form {
    /// "place", "group", "group_while".
    pub kind: String,
    /// The fields.
    pub fields: Vec<(String, String, usize)>,
    /// Changed since it opened.
    pub changed: bool,
    /// The place being changed ("" for a new one).
    pub id: String,
}

/// Takes the map away when leaving the Map tab.
pub(crate) fn close_map(st: &mut Ui, phone: &dyn AppPhone) {
    if st.map_open {
        phone.map_close();
        st.map_open = false;
    }
}

/// Starts or stops the sharing service as the settings say.
pub(crate) fn sharing(st: &Ui, phone: &dyn AppPhone) {
    if st.k.on("sharing.on") && st.k.state.welcomed {
        let group = if st.k.state.phone_only {
            w("fd_just_you")
        } else {
            w("fd_family")
        };
        phone.start_sharing(
            &find::words::sharing_title(&group),
            find::live::sharing_line(true),
        );
    } else {
        phone.stop_sharing();
    }
}

fn joined(st: &Ui, phone: &dyn AppPhone) -> bool {
    phone.joined() && !st.k.state.phone_only
}

fn people(st: &mut Ui, phone: &dyn AppPhone) {
    let names = phone.household();
    let mph = false;
    st.people = views::people(
        &st.k,
        &names,
        phone.now(),
        st.k.on("drives.show_speed"),
        mph,
    );
}

fn show_strip(win: &FindWindow, st: &Ui, phone: &dyn AppPhone) -> Vec<Need> {
    let missing = phone.missing();
    let now = phone.now();
    let offline_ms = if joined(st, phone) && st.k.state.last_server > 0 {
        now - st.k.state.last_server
    } else {
        0
    };
    // No GPS: the sharing service says how long Find has wanted a fix (moving or watched) without one
    let s = strip(
        &missing,
        joined(st, phone) || !st.k.state.phone_only,
        offline_ms,
        phone.no_fix_ms(),
        st.k.state.ok_offline,
        st.k.state.ok_no_gps,
    );
    win.set_strip_shown(s.is_some() && !(s == Some(Strip::NoServer) && win.get_tab() == tab::MAP));
    match s {
        Some(Strip::Health) => {
            win.set_strip_title(w("fd_isnt_working").into());
            win.set_strip_line(strip_line(&missing).unwrap_or_default().into());
            win.set_strip_button(w("fd_fix_it").into());
            win.set_strip_bad(true);
        }
        Some(Strip::Offline) => {
            let at = st.k.state.last_server;
            win.set_strip_title(w("fd_offline").into());
            win.set_strip_line(find::health::offline_line(&views::clock(at, &st.k)).into());
            win.set_strip_button(w("fd_ok").into());
            win.set_strip_bad(false);
        }
        Some(Strip::NoGps) => {
            win.set_strip_title(w("fd_no_gps").into());
            win.set_strip_line(find::health::NO_GPS_LINE.into());
            win.set_strip_button(w("fd_ok").into());
            win.set_strip_bad(false);
        }
        Some(Strip::NoServer) | None => {
            win.set_strip_title(w("fd_no_server_title").into());
            win.set_strip_line(w("fd_not_connected_card").into());
            win.set_strip_button(w("fd_join").into());
            win.set_strip_bad(false);
        }
    }
    missing
}

/// The tab on screen.
pub(crate) fn show_tab(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    people(st, phone);
    if st.side.is_some() && win.get_tab() != tab::MAP {
        show_side(win, st, phone);
    }
    let missing = show_strip(win, st, phone);
    let t = win.get_tab();
    win.set_pills(strings(Vec::new()));
    win.set_people(model(Vec::new()));
    win.set_paused_people(model(Vec::new()));
    win.set_people_label(SharedString::new());
    win.set_paused_label(SharedString::new());
    win.set_tab_items(model(Vec::new()));
    win.set_main_action(SharedString::new());
    let is_joined = joined(st, phone);
    match t {
        tab::MAP => {
            // the tab's name as its title (Standard §5.1); who's shown leads the line under it, and a tap on the title
            // still opens Switch to
            let group = if is_joined {
                w("fd_family")
            } else {
                w("fd_just_you")
            };
            win.set_tab_title(w("fd_tab_map").into());
            let cant_see = missing.iter().any(|n| n.hides_me());
            let (line, dot) = views::status(&st.k, is_joined, false, cant_see, None, phone.now());
            win.set_tab_status(
                if line.is_empty() {
                    group
                } else {
                    format!("{group} · {line}")
                }
                .into(),
            );
            win.set_status_dot(dot.is_some());
            win.set_status_dot_good(dot == Some(true));
            show_map(win, st, phone);
            crate::extra::maybe_offer(win, st, phone);
        }
        tab::PEOPLE => {
            close_map(st, phone);
            win.set_tab_title(w("fd_tab_people").into());
            win.set_tab_status(SharedString::new());
            win.set_search_hint(w("fd_search_people").into());
            let q = win.get_search().to_lowercase();
            let shown: Vec<views::PersonCard> = st
                .people
                .iter()
                .filter(|p| q.is_empty() || p.name.to_lowercase().contains(q.as_str()))
                .cloned()
                .collect();
            let sharing: Vec<_> = shown
                .iter()
                .filter(|p| !p.paused && !p.me)
                .map(person)
                .collect();
            let paused: Vec<_> = shown
                .iter()
                .filter(|p| p.paused && !p.me)
                .map(person)
                .collect();
            let mut pills = vec![w("fd_family")];
            pills.extend(act::groups(&st.k, phone.now()).into_iter().map(|g| g.1));
            win.set_pills(strings(pills));
            win.set_pill_chosen(st.pill);
            if !sharing.is_empty() {
                win.set_people_label(w("fd_sharing_with_you").into());
            }
            if !paused.is_empty() {
                win.set_paused_label(w("fd_not_sharing").into());
            }
            win.set_people(model(sharing));
            win.set_paused_people(model(paused));
            let mut v = vec![Item::label(&w("fd_you"))];
            let now = phone.now();
            if act::paused(&st.k, now) {
                let until = st.k.num("sharing.pause_until");
                v.push(Item::row(
                    "resume",
                    &fill("fd_paused_until", &[&views::clock(until, &st.k)]),
                    "",
                    &w("fd_resume"),
                ));
            } else {
                let group = if is_joined {
                    w("fd_family")
                } else {
                    w("fd_just_you")
                };
                v.push(Item::row(
                    "pause",
                    &fill("fd_sharing_with", &[&group]),
                    "",
                    &w("fd_pause"),
                ));
            }
            v.push(Item::row("me", &w("fd_your_day"), "", ""));
            // the strip above already says it unless this phone chose to work alone (it said it twice)
            if !is_joined && st.k.state.phone_only {
                v.push(Item::warning(
                    "join",
                    &w("fd_no_server_title"),
                    &w("fd_not_connected_card"),
                    &w("fd_join"),
                ));
            } else if st.people.len() <= 1 {
                v.push(Item::note(&w("fd_nobody_yet")));
            }
            win.set_tab_items(crate::items(&v));
            if is_joined {
                win.set_main_action(w("fd_invite").into());
            }
        }
        _ => {
            close_map(st, phone);
            win.set_tab_title(w("fd_tab_places").into());
            win.set_tab_status(SharedString::new());
            win.set_search_hint(w("fd_search_places").into());
            win.set_pills(strings(vec![w("fd_all"), w("fd_familys"), w("fd_mine")]));
            win.set_pill_chosen(st.pill);
            let mut v = Vec::new();
            let list = views::places(&st.k, st.pill.max(0) as usize, &win.get_search());
            if list.is_empty() {
                v.push(Item::note(&w("fd_no_places")));
            }
            for (id, title, line, chips) in list {
                v.push(Item::row(&format!("place:{id}"), &title, &line, ""));
                if !chips.is_empty() {
                    v.push(Item::note(&chips));
                }
            }
            v.push(Item::note(&w("fd_places_note")));
            win.set_tab_items(crate::items(&v));
            win.set_main_action(w("fd_add_place").into());
        }
    }
}

/// Whether the map is drawn dark: Settings › Maps › Map style (with the theme, always dark, always light).
pub(crate) fn map_dark(st: &Ui, phone: &dyn AppPhone) -> bool {
    match st.k.text("maps.style").as_str() {
        "dark" => true,
        "light" => false,
        _ => phone.phone_dark(),
    }
}

/// Where the map opens without a fix yet: the whole of the phone's country (Australia's middle), else the world.
fn no_fix_view(phone: &dyn AppPhone) -> ((f64, f64), f64) {
    match phone.country().as_str() {
        "AU" => ((-26.0, 134.0), 3.3),
        "NZ" => ((-41.0, 173.0), 4.5),
        "GB" => ((54.0, -2.5), 4.8),
        "IE" => ((53.4, -8.0), 5.8),
        "US" => ((39.5, -98.5), 3.0),
        "CA" => ((57.0, -96.0), 2.6),
        _ => ((20.0, 0.0), 1.2),
    }
}

fn show_map(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let (here, zoom) = match act::here(&st.k) {
        Some(p) => ((p.lat, p.lon), 13.0),
        None => no_fix_view(phone),
    };
    if !st.map_open {
        let style = phone.map_style(map_dark(st, phone), st.k.on("maps.fallback"));
        win.set_map_credit(plenty_ui::pins::credit(&plenty_ui::pins::Tiles::OpenFreeMap).into());
        if !style.is_empty() {
            phone.map_open(&style, here, zoom);
            st.map_open = true;
        }
    }
    let faces: Vec<plenty_ui::pins::Face> = st
        .people
        .iter()
        .filter_map(|p| {
            let (lat, lon) = p.at?;
            Some(plenty_ui::pins::Face {
                id: p.id.clone(),
                lat,
                lon,
                initials: p.initials.clone(),
                colour: p.colour,
                label: p.label.clone(),
                dim: p.dim,
            })
        })
        .collect();
    phone.map_people(&plenty_ui::pins::people_geojson(&faces));
    let mut circles: Vec<plenty_ui::pins::Circle> = act::places(&st.k)
        .iter()
        .map(|p| plenty_ui::pins::Circle {
            lat: p.at.lat,
            lon: p.at.lon,
            radius_m: p.radius_m,
            colour: find_logic::ACCENT,
        })
        .collect();
    if let Some(a) = act::area(&st.k, phone.now()) {
        circles.push(plenty_ui::pins::Circle {
            lat: a.centre.lat,
            lon: a.centre.lon,
            radius_m: a.radius_m,
            colour: find_logic::BAR,
        });
    }
    phone.map_circles(&plenty_ui::pins::circles_geojson(&circles));
    // the panel
    let n = st.people.len();
    if n <= 6 && st.stop == Stop::Up {
        st.stop = Stop::Opening;
    }
    win.set_panel_stop(match st.stop {
        Stop::Opening => 0,
        Stop::Up => 1,
        Stop::Down => 2,
    });
    win.set_panel_handle(st.stop.handle(n).into());
    win.set_panel_label(if st.stop == Stop::Up {
        fill("fd_family_count", &[&w("fd_family"), &n.to_string()]).into()
    } else {
        SharedString::new()
    });
    let shown: Vec<_> = st
        .people
        .iter()
        .take(st.stop.showing(n))
        .map(person)
        .collect();
    let rows: Vec<PanelRow> = shown
        .chunks(2)
        .filter_map(|c| {
            let a = c.first()?.clone();
            Some(PanelRow {
                a,
                b: c.get(1).cloned().unwrap_or_default(),
                has_b: c.len() == 2,
            })
        })
        .collect();
    win.set_panel(model(rows));
    let mut extra = Vec::new();
    if !joined(st, phone) {
        extra.push(Item::warning(
            "join",
            &w("fd_no_server_title"),
            &w("fd_not_connected_card"),
            &w("fd_join"),
        ));
        let today = today_items_line(st, phone);
        extra.push(Item::row("me", &fill("fd_today_card", &[&today]), "", ""));
    }
    win.set_panel_items(crate::items(&extra));
}

fn today_items_line(st: &Ui, phone: &dyn AppPhone) -> String {
    let (day, start) = day_of(phone, 0);
    let pts = find_logic::share::day_points(&st.k, &st.k.state.me, &day);
    let drives = views::drives_between(&st.k, &st.k.state.me, start, start + 86_400_000);
    format!(
        "{} places · {} drives · {:.0} km",
        find::history::stays(&pts).len(),
        drives.len(),
        find::history::km(&pts)
    )
}

/// The local day `back` days ago: ("2026-12-14", its start in ms).
fn day_of(phone: &dyn AppPhone, back: i64) -> (String, i64) {
    let tz = find_logic::phone::tz(phone);
    let Ok(now) = jiff::Timestamp::from_millisecond(phone.now()) else {
        return (String::new(), 0);
    };
    let date = now.to_zoned(tz.clone()).date();
    let date = date
        .checked_sub(jiff::Span::new().days(back))
        .unwrap_or(date);
    let start = date
        .to_zoned(tz)
        .map(|z| z.timestamp().as_millisecond())
        .unwrap_or(0);
    (date.to_string(), start)
}

/// The Map's map told something.
pub(crate) fn map_event(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, line: &str) {
    match plenty_ui::pins::MapEvent::from_line(line) {
        Some(plenty_ui::pins::MapEvent::Pin(id)) if win.get_screen() == screen::TABS => {
            open_person(win, st, phone, &id);
        }
        Some(plenty_ui::pins::MapEvent::Moved(v)) if win.get_screen() == screen::FORM => {
            st.pin = Some(((v.south + v.north) / 2.0, (v.west + v.east) / 2.0));
        }
        _ => {}
    }
}

/// Opened from a shortcut, a widget or the tile.
pub(crate) fn opened(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    if !st.k.state.welcomed {
        return;
    }
    match place {
        "checkin" | "shortcut:checkin" => open_page(win, st, phone, PageKind::CheckIn),
        "help" | "shortcut:help" => open_page(win, st, phone, PageKind::Help),
        "pause" | "shortcut:pause" | "tile:pause" => {
            let now = phone.now();
            if act::paused(&st.k, now) {
                act::pause(&mut st.k, phone, 0);
            } else {
                act::pause(&mut st.k, phone, now + 3_600_000);
            }
            win.set_screen(screen::TABS);
            win.set_tab(tab::PEOPLE);
            show_tab(win, st, phone);
        }
        p if p.starts_with("person:") => {
            open_person(win, st, phone, p.trim_start_matches("person:"))
        }
        p if p.starts_with("crash:") => {
            let t = p.trim_start_matches("crash:").parse::<i64>().unwrap_or(0);
            open_page(win, st, phone, PageKind::AreYouOk(t));
        }
        p if p.starts_with("maps:") => {
            let code = p.trim_start_matches("maps:").to_ascii_uppercase();
            if code.len() == 2 && code.chars().all(|c| c.is_ascii_uppercase()) {
                open_page(win, st, phone, PageKind::Travel(code));
            }
        }
        _ => {}
    }
}

/// Opens a person's page (and starts live mode for them).
pub(crate) fn open_person(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(p) = st.people.iter().find(|p| p.id == id).cloned() else {
        return;
    };
    if !p.me {
        phone.watch(id);
    }
    open_page_or_side(
        win,
        st,
        phone,
        PageKind::Person(p.id.clone(), p.name.clone()),
    );
}

/// A person or a place: beside the list on a wide screen (Plenty Core 0.33.0's two columns), else its own page.
pub(crate) fn open_page_or_side(
    win: &FindWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    kind: PageKind,
) {
    if win.get_screen() == screen::TABS && win.get_tab() != tab::MAP && win.get_people_wide() {
        st.side = Some(kind);
        show_side(win, st, phone);
    } else {
        open_page(win, st, phone, kind);
    }
}

/// The person or place beside the list: drawn as its page would be, into the side's own rows.
pub(crate) fn show_side(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_side_empty(
        w(if win.get_tab() == tab::PEOPLE {
            "fd_side_person"
        } else {
            "fd_side_place"
        })
        .into(),
    );
    let Some(kind) = st.side.clone() else {
        win.set_side_open(false);
        return;
    };
    let was = std::mem::replace(&mut st.page, kind);
    show_page(win, st, phone);
    st.page = was;
    win.set_side_title(win.get_pg_title());
    win.set_side_subtitle(win.get_pg_subtitle());
    win.set_side_items(win.get_pg_items());
    win.set_side_open(true);
}

/// A row beside the list: what it does on its own page (a day, drives, Change this place…).
pub(crate) fn side_tapped(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(kind) = st.side.clone() else { return };
    let was = std::mem::replace(&mut st.page, kind);
    page_tapped(win, st, phone, id);
    if win.get_screen() == screen::TABS {
        st.page = was;
        show_side(win, st, phone);
    }
}

/// Opens a page.
pub(crate) fn open_page(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, kind: PageKind) {
    if win.get_screen() == screen::PAGE && st.page != PageKind::None {
        st.back_to.push(st.page.clone());
    } else {
        st.back_to.clear();
        st.page_from_settings = win.get_screen() == screen::SETTINGS;
    }
    st.page = kind;
    close_map(st, phone);
    win.set_screen(screen::PAGE);
    show_page(win, st, phone);
}

pub(crate) fn show_page(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let now = phone.now();
    let is_joined = joined(st, phone);
    let mut sub = String::new();
    let mut main = String::new();
    win.set_pg_alarm(false);
    let (title, v): (String, Vec<Item>) = match st.page.clone() {
        PageKind::AreYouOk(_) => {
            let (t, v, m) = crate::extra::are_you_ok(win, st, phone);
            main = m;
            (t, v)
        }
        PageKind::Travel(code) => {
            let (t, v, m) = crate::extra::travel(&code);
            main = m;
            (t, v)
        }
        PageKind::None => (String::new(), Vec::new()),
        PageKind::PairCode(link) => {
            win.set_pg_qr(crate::extra::qr_image(&link));
            let v = vec![
                Item::note(&fill("plenty_sync_qr_hint", &[&w("app_name")])),
                Item {
                    kind: 8,
                    title: w("plenty_sync_pair_title"),
                    ..Item::default()
                },
            ];
            (w("plenty_sync_pair_title"), v)
        }
        PageKind::Place(id) => place_page(&st.k, &id),
        PageKind::Nearby(link) => {
            win.set_pg_qr(crate::extra::qr_image(&link));
            let v = vec![
                Item::note(&fill("plenty_move_nearby_hint", &[&w("app_home_name")])),
                Item {
                    kind: 8,
                    title: w("plenty_move_nearby_qr"),
                    ..Item::default()
                },
            ];
            (w("plenty_move_nearby"), v)
        }
        PageKind::Person(id, name) => {
            let card = st
                .people
                .iter()
                .find(|p| p.id == id)
                .cloned()
                .unwrap_or_default();
            sub = card.updated.clone();
            let (_, start) = day_of(phone, 0);
            let today = views::drives_between(&st.k, &id, start, start + 86_400_000);
            let top = today
                .iter()
                .map(|d| d.top)
                .fold(None, |a: Option<f64>, t| Some(a.map_or(t, |a| a.max(t))));
            let kmh =
                st.k.one(&format!("{id}.now"))
                    .and_then(|r| r.num("speed_kmh"))
                    .unwrap_or(0.0);
            let mut v = views::person(&card, top, kmh);
            let (day, _) = day_of(phone, 0);
            let pts = find_logic::share::day_points(&st.k, &id, &day);
            v.push(Item::label(&format!("Today · {day}")));
            v.extend(views::day(&pts, &today, &st.k).into_iter().skip(3));
            (if card.me { w("fd_your_day") } else { name }, v)
        }
        PageKind::Day(id, name, back) => {
            let (day, start) = day_of(phone, back);
            sub = day.clone();
            let pts = find_logic::share::day_points(&st.k, &id, &day);
            let drives = views::drives_between(&st.k, &id, start, start + 86_400_000);
            let mut v = vec![
                Item::button("day:earlier", "Day before"),
                Item::button("day:later", "Day after"),
            ];
            v.extend(views::day(&pts, &drives, &st.k));
            let t = if id == st.k.state.me {
                w("fd_your_day")
            } else {
                fill("fd_persons_day", &[&name])
            };
            (t, v)
        }
        PageKind::Drives(id, name) => {
            let (_, start) = day_of(phone, 6);
            let this = views::drives_between(&st.k, &id, start, now + 1);
            let last = views::drives_between(&st.k, &id, start - 7 * 86_400_000, start);
            let fast = st.k.num("reports.fast") as f64;
            (
                fill("fd_persons_drives", &[&name]),
                views::drives(&this, &last, fast, &st.k),
            )
        }
        PageKind::Drive(id, start) => {
            let d = views::drives_between(&st.k, &id, start, start + 1)
                .into_iter()
                .next();
            let fast = st.k.num("reports.fast") as f64;
            (
                format!("Drive · {}", views::clock(start, &st.k)),
                d.map(|d| views::drive(&d, fast, &st.k)).unwrap_or_default(),
            )
        }
        PageKind::CheckIn => {
            let acc =
                st.k.state
                    .last_fix
                    .map(|(_, _, _, a)| a.round().to_string())
                    .unwrap_or_else(|| "?".into());
            let mut v = vec![Item::note(&if acc == "?" {
                w("fd_where_unknown")
            } else {
                fill("fd_youre_here", &[&acc])
            })];
            if is_joined {
                for (i, m) in find_logic::pages::checkin_messages(&st.k)
                    .iter()
                    .enumerate()
                {
                    v.push(Item::button(&format!("checkin:{i}"), m));
                }
                v.push(Item::note(&fill("fd_send_to", &[&w("fd_family")])));
            } else {
                // no one to tell: the way to join, not message buttons that look live (the phone check of 18 Dec)
                v.push(Item::note(&w("fd_needs_server")));
                v.push(Item::main("join", &w("fd_join_connect")));
            }
            (w("fd_check_in"), v)
        }
        PageKind::Area => {
            let mut v = vec![
                Item::note(&w("fd_area_line")),
                Item::label(&w("fd_how_big")),
            ];
            // a size and a time are picked (the picked one filled in), then Show only my area starts it
            let (km_now, h_now) = st.area_pick;
            // chips that say which is picked, also to a screen reader (two button styles said nothing: the phone check)
            let pick = |id: String, t: String, on: bool| Item {
                kind: 9,
                id,
                title: t,
                value: if on { "on".into() } else { String::new() },
                ..Item::default()
            };
            for km in find::area::SIZES_KM {
                v.push(pick(
                    format!("area_km:{km}"),
                    format!("{km} km"),
                    km == km_now,
                ));
            }
            v.push(Item::label(&w("fd_how_long")));
            for h in find::area::HOURS {
                v.push(pick(format!("area_h:{h}"), format!("{h} h"), h == h_now));
            }
            v.push(Item::main(
                "area_go",
                &format!("{} · {km_now} km for {h_now} h", w("fd_show_area")),
            ));
            if act::area(&st.k, now).is_some() {
                v.push(Item::button("area_stop", "Stop showing only my area"));
            }
            (w("fd_show_area"), v)
        }
        PageKind::SwitchTo => {
            let mut v = vec![Item::row(
                "group:",
                &w("fd_family"),
                "The whole household",
                if st.k.state.group.is_empty() {
                    "On the map"
                } else {
                    ""
                },
            )];
            for (id, name, members, ends) in act::groups(&st.k, now) {
                let line = if ends > 0 {
                    format!("Ends {}", views::clock(ends, &st.k))
                } else {
                    format!("{} people", members.len())
                };
                v.push(Item::row(
                    &format!("group:{id}"),
                    &name,
                    &line,
                    if st.k.state.group == id {
                        "On the map"
                    } else {
                        ""
                    },
                ));
            }
            v.push(Item::button("new_group", &w("fd_new_group")));
            v.push(Item::button("group_while", &w("fd_group_for_a_while")));
            v.push(Item::note(&w("fd_groups_note")));
            (w("fd_switch_to"), v)
        }
        PageKind::Invite => {
            let name = phone.household_name().unwrap_or_else(|| w("fd_family"));
            let mut v = vec![Item::note(&fill("fd_invite_line", &[&name]))];
            let using: Vec<String> = st
                .people
                .iter()
                .filter(|p| !p.updated.is_empty())
                .map(|p| p.id.clone())
                .collect();
            for (id, n) in phone.household() {
                if id != st.k.state.me && !using.contains(&id) {
                    v.push(Item::row(&format!("ask:{id}"), &n, "", &w("fd_ask")));
                }
            }
            v.push(Item::row(
                "open_connect",
                &fill("fd_someone_new", &[&name]),
                "",
                "",
            ));
            v.push(Item::button("share_link", &w("fd_share_for_a_while")));
            (w("fd_invite"), v)
        }
        PageKind::ShareLink => {
            let (t, v, m) = crate::extra::share_page(win, st, phone, is_joined);
            main = m;
            (t, v)
        }
        PageKind::Help => {
            let hold = st.k.num("help.hold").max(2);
            win.set_pg_hold_ms(i32::try_from(hold * 1000).unwrap_or(3000));
            let number = find::settings::emergency_number(&phone.country());
            let mut v = vec![Item::note(&fill("fd_help_line", &[&hold.to_string()]))];
            if is_joined && st.k.on("help.on") {
                v.push(Item {
                    kind: 7,
                    id: "help_send".into(),
                    title: w("fd_hold_for_help"),
                    ..Item::default()
                });
            } else {
                v.push(Item::note(&w("fd_needs_server")));
            }
            v.push(Item::button("dial", &fill("fd_call_number", &[number])));
            v.push(Item::note(&fill("fd_help_note", &[number])));
            (w("fd_get_help"), v)
        }
        PageKind::HelpSent => {
            let names: Vec<String> = st
                .people
                .iter()
                .filter(|p| !p.me)
                .map(|p| p.name.clone())
                .collect();
            win.set_pg_alarm(true);
            let v = vec![Item::number(
                &find::words::help_sent(&find::people::told_line(&names)),
                "",
                "",
            )];
            main = w("fd_im_ok_now");
            (w("fd_get_help"), v)
        }
        PageKind::Fix => {
            let missing = phone.missing();
            let mut v = vec![
                Item::warning("", &w("fd_isnt_working"), &w("fd_fix_card"), ""),
                Item::label(&find::health::to_fix(missing.len())),
            ];
            for n in Need::ALL {
                let (name, why) = n.row();
                let done = !missing.contains(&n);
                if n == Need::Stopped && done {
                    continue;
                }
                v.push(Item::row(
                    &format!("fix:{}", n as i32),
                    name,
                    why,
                    &if done { w("fd_done") } else { w("fd_fix") },
                ));
            }
            v.push(Item::note(&w("fd_fix_note")));
            (w("fd_fix_find"), v)
        }
        PageKind::Who(id, name) => (name.clone(), crate::who_items(st, &id, &name)),
        PageKind::More => {
            // Pause sharing (also the tile) is here as well as on People and in Settings › Sharing
            let pause = if act::paused(&st.k, now) {
                Item::row("more:resume", &w("fd_resume"), "", "")
            } else {
                Item::row("more:pause", &w("fd_pause_sharing"), "", "")
            };
            let v = vec![
                pause,
                Item::row("more:switch", &w("fd_switch_to"), "", ""),
                Item::row("more:area", &w("fd_show_area"), "", ""),
                Item::row("more:help", &w("fd_get_help"), "", ""),
                Item::row("more:day", &w("fd_your_day"), "", ""),
            ];
            (w("fd_more"), v)
        }
    };
    win.set_pg_title(title.into());
    win.set_pg_subtitle(sub.into());
    win.set_pg_main(main.into());
    win.set_pg_items(items(&v));
}

/// Back from a page.
pub(crate) fn page_back(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let was_who = matches!(
        st.page,
        PageKind::Who(..) | PageKind::PairCode(_) | PageKind::Nearby(_)
    );
    if matches!(st.page, PageKind::PairCode(_)) {
        // nobody can use the code once it's closed
        crate::more_pages::code_closed();
    }
    if let Some(p) = st.back_to.pop() {
        st.page = p;
        show_page(win, st, phone);
        return;
    }
    st.page = PageKind::None;
    if was_who || std::mem::take(&mut st.page_from_settings) {
        win.set_screen(screen::SETTINGS);
        crate::show_settings(win, st, phone);
        return;
    }
    win.set_screen(screen::TABS);
    show_tab(win, st, phone);
}

/// A row or button on a page.
pub(crate) fn page_tapped(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let now = phone.now();
    match (st.page.clone(), id) {
        (PageKind::Person(pid, name), "day") => {
            open_page(win, st, phone, PageKind::Day(pid, name, 0))
        }
        (PageKind::Person(pid, name), "drives") => {
            open_page(win, st, phone, PageKind::Drives(pid, name))
        }
        (PageKind::Person(pid, _), "directions") => {
            if let Some(at) = st.people.iter().find(|p| p.id == pid).and_then(|p| p.at) {
                phone.directions(at);
            }
        }
        (PageKind::Person(pid, name), "call") => {
            crate::extra::call_or_message(win, st, phone, &pid, &name, true)
        }
        (PageKind::Person(pid, name), "message") => {
            crate::extra::call_or_message(win, st, phone, &pid, &name, false)
        }
        (PageKind::AreYouOk(_), x) => crate::extra::are_you_ok_tapped(win, st, phone, x),
        (PageKind::Place(pid), "place_change") => edit_place(win, st, phone, &pid),
        (PageKind::Place(pid), "place_delete") => {
            st.asking = format!("delete_place:{pid}");
            win.set_ask_title(w("fd_place_delete").into());
            win.set_ask_text(w("fd_place_delete_text").into());
            win.set_ask_yes(w("fd_delete").into());
            win.set_ask_no(w("cancel").into());
            win.set_ask_danger(true);
            win.set_dialog(9);
        }
        (PageKind::ShareLink, x) => crate::extra::share_tapped(win, st, phone, x),
        (PageKind::Travel(_), "travel_no") => page_back(win, st, phone),
        (PageKind::Person(..), "tell_home" | "tell_battery") => {
            say(win, "Saved: you'll be told.", false)
        }
        (PageKind::Day(pid, name, back), "day:earlier") => {
            st.page = PageKind::Day(pid, name, back + 1);
            show_page(win, st, phone);
        }
        (PageKind::Day(pid, name, back), "day:later") => {
            st.page = PageKind::Day(pid, name, (back - 1).max(0));
            show_page(win, st, phone);
        }
        (PageKind::Day(pid, ..) | PageKind::Drives(pid, _) | PageKind::Person(pid, _), d)
            if d.starts_with("drive:") =>
        {
            if let Ok(start) = d.trim_start_matches("drive:").parse::<i64>() {
                open_page(win, st, phone, PageKind::Drive(pid, start));
            }
        }
        (PageKind::Drive(pid, start), "passenger") => {
            if pid == st.k.state.me {
                act::passenger(&st.k, phone, &find::model::drive_id(&pid, start), true);
                say(
                    win,
                    "Taken out of your reports. It's kept as a trip.",
                    false,
                );
            }
        }
        (PageKind::CheckIn, c) if c.starts_with("checkin:") => {
            let i: usize = c.trim_start_matches("checkin:").parse().unwrap_or(0);
            let msg = find_logic::pages::checkin_messages(&st.k)
                .get(i)
                .cloned()
                .unwrap_or_default();
            if act::check_in(&st.k, phone, &msg, "", None).is_ok() {
                phone.run_job(find_logic::phone::jobs::SYNC, true);
                say(win, &w("fd_checked_in"), false);
                page_back(win, st, phone);
            }
        }
        (PageKind::Area, a) if a.starts_with("area_km:") || a.starts_with("area_h:") => {
            // picking a size or a time stays on the page (it went straight back to the Map)
            if let Some(km) = a.strip_prefix("area_km:").and_then(|x| x.parse().ok()) {
                st.area_pick.0 = km;
            }
            if let Some(h) = a.strip_prefix("area_h:").and_then(|x| x.parse().ok()) {
                st.area_pick.1 = h;
            }
            show_page(win, st, phone);
        }
        (PageKind::Area, "area_go") => {
            let (km, h) = st.area_pick;
            match act::show_area(&mut st.k, phone, km, now + i64::from(h) * 3_600_000) {
                Some(a) => {
                    say(
                        win,
                        &find::area::ends_line(&views::clock(a.until, &st.k)),
                        false,
                    );
                    page_back(win, st, phone);
                }
                None => say(win, "Find needs to know where you are first.", false),
            }
        }
        (PageKind::Area, "area_stop") => {
            let _ = act::show_area(&mut st.k, phone, 1, now);
            page_back(win, st, phone);
        }
        (PageKind::SwitchTo, g) if g.starts_with("group:") => {
            st.k.state.group = g.trim_start_matches("group:").to_string();
            let _ = st.k.save();
            page_back(win, st, phone);
        }
        (PageKind::SwitchTo, "new_group") => open_form(win, st, phone, "group"),
        (PageKind::SwitchTo, "group_while") => open_form(win, st, phone, "group_while"),
        (PageKind::Invite, "share_link") => open_page(win, st, phone, PageKind::ShareLink),
        (PageKind::Invite, "open_connect") => {
            phone.open_link("https://plentysoftware.org/connect/")
        }
        (PageKind::Invite, a) if a.starts_with("ask:") => say(win, &w("fd_waiting"), false),
        (PageKind::Help, "help_send") => {
            let live = st.k.num("help.live").max(30) * 60_000;
            if act::alert(&st.k, phone, "help", 0.0, live).is_ok() {
                phone.run_job(find_logic::phone::jobs::SYNC, true);
                open_page(win, st, phone, PageKind::HelpSent);
            }
        }
        (PageKind::Help, "dial") => phone.dial(find::settings::emergency_number(&phone.country())),
        (PageKind::Fix, f) if f.starts_with("fix:") => {
            let n: i32 = f.trim_start_matches("fix:").parse().unwrap_or(-1);
            let which = match n {
                0 => "location_on",
                1 => "background",
                2 => "location",
                3 => "battery",
                4 => "notifications",
                5 => "notifications",
                _ => "battery_guide",
            };
            phone.ask(which);
        }
        (PageKind::Who(pid, _), v) if v.starts_with("vis:") => {
            let key = v.trim_start_matches("vis:");
            if let Some(what) = find::visibility::What::ALL.iter().find(|x| x.key() == key) {
                let on = act::visibility(&st.k).sees(&pid, *what);
                act::set_visibility(&st.k, phone, &pid, Some(*what), !on);
                show_page(win, st, phone);
            }
        }
        (PageKind::Who(_, name), "stop_sharing") => {
            st.asking = "stop_sharing".into();
            win.set_ask_title(format!("Stop sharing with {name}?").into());
            win.set_ask_text(
                format!(
                    "{name} won't see anything of yours in Find. You can share again any time."
                )
                .into(),
            );
            win.set_ask_yes("Stop sharing".into());
            win.set_ask_no(w("cancel").into());
            win.set_ask_danger(true);
            win.set_dialog(9);
        }
        (PageKind::More, "more:pause") => item_tapped(win, st, phone, "pause"),
        (PageKind::More, "more:resume") => {
            act::pause(&mut st.k, phone, 0);
            show_page(win, st, phone);
        }
        (PageKind::More, "more:switch") => open_page(win, st, phone, PageKind::SwitchTo),
        (PageKind::More, "more:area") => open_page(win, st, phone, PageKind::Area),
        (PageKind::More, "more:help") => open_page(win, st, phone, PageKind::Help),
        (PageKind::More, "more:day") => {
            let me = st.k.state.me.clone();
            open_page(win, st, phone, PageKind::Day(me, w("fd_you"), 0));
        }
        (PageKind::CheckIn, "join") => crate::settings_action(win, st, phone, "paste"),
        _ => {}
    }
}

/// The page's pinned main button.
pub(crate) fn page_main(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match st.page {
        PageKind::HelpSent => {
            let _ = act::alert(&st.k, phone, "ok", 0.0, 0);
            phone.run_job(find_logic::phone::jobs::SYNC, true);
            st.back_to.clear();
            page_back(win, st, phone);
        }
        PageKind::AreYouOk(_) => crate::extra::im_ok(win, st, phone),
        PageKind::Travel(ref code) => {
            let code = code.clone();
            crate::extra::travel_get(win, st, phone, &code);
        }
        _ => {}
    }
}

/// The strip's button.
pub(crate) fn strip_pressed(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let missing = phone.missing();
    if !missing.is_empty() {
        open_page(win, st, phone, PageKind::Fix);
    } else if !joined(st, phone) && st.k.state.phone_only {
        crate::settings_action(win, st, phone, "paste");
    } else {
        st.k.state.ok_offline = true;
        st.k.state.ok_no_gps = true;
        let _ = st.k.save();
        show_tab(win, st, phone);
    }
}

/// The tab's main action: Invite on People, Add a place on Places.
pub(crate) fn main_tapped(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if win.get_tab() == tab::PEOPLE {
        open_page(win, st, phone, PageKind::Invite);
    } else {
        open_form(win, st, phone, "place");
    }
}

/// A row on a tab.
pub(crate) fn item_tapped(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    match id {
        "join" => crate::settings_action(win, st, phone, "paste"),
        "pause" => {
            st.choosing = "pause".into();
            win.set_choice_title("Pause sharing".into());
            win.set_choice_options(strings(vec![
                "For 1 hour".into(),
                "For 2 hours".into(),
                "For 4 hours".into(),
                "For 8 hours".into(),
            ]));
            win.set_choice_index(0);
            win.set_dialog(1);
        }
        "resume" => {
            act::pause(&mut st.k, phone, 0);
            show_tab(win, st, phone);
        }
        "me" => {
            let me = st.k.state.me.clone();
            open_page(win, st, phone, PageKind::Day(me, w("fd_you"), 0));
        }
        // a place opens its own page (Change, Delete); a tap went straight to "Delete it?" before (the phone check)
        p if p.starts_with("place:") => {
            let pid = p.trim_start_matches("place:").to_string();
            open_page_or_side(win, st, phone, PageKind::Place(pid));
        }
        _ => {}
    }
}

/// A choice that isn't a setting.
pub(crate) fn chose(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, i: i32) {
    let what = std::mem::take(&mut st.choosing);
    if i < 0 {
        return;
    }
    if let Some(f) = what.strip_prefix("form:") {
        if let Ok(f) = f.parse::<usize>() {
            form_set(win, st, f, None, Some(i as usize));
        }
        return;
    }
    match what.as_str() {
        "map_style" => {
            let v = ["theme", "dark", "light"]
                .get(i as usize)
                .copied()
                .unwrap_or("theme");
            st.k.set("maps.style", serde_json::Value::String(v.into()));
            let _ = st.k.save();
            close_map(st, phone);
            show_tab(win, st, phone);
        }
        "pause" => {
            let hours = [1, 2, 4, 8].get(i as usize).copied().unwrap_or(1);
            act::pause(&mut st.k, phone, phone.now() + hours * 3_600_000);
            if win.get_screen() == screen::PAGE {
                show_page(win, st, phone);
            } else {
                show_tab(win, st, phone);
            }
        }
        "export_history" => crate::extra::export(win, st, phone, i as usize),
        "delete_history" => {
            let today = jiff::Timestamp::from_millisecond(phone.now())
                .map(|t| t.to_zoned(find_logic::phone::tz(phone)).date())
                .unwrap_or(jiff::civil::date(2026, 1, 1));
            let back = [
                find::history::Back::Months6,
                find::history::Back::Year1,
                find::history::Back::Years2,
                find::history::Back::Years3,
                find::history::Back::All,
            ]
            .get(i as usize)
            .copied()
            .unwrap_or(find::history::Back::Year1);
            let n = act::delete_history(&st.k, phone, back.first_kept(today));
            say(
                win,
                &format!("{} · {n} to the recycle bin", back.card(today)),
                false,
            );
        }
        _ => {}
    }
}

/// A question answered.
pub(crate) fn asked(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, yes: bool) {
    let what = std::mem::take(&mut st.asking);
    if crate::more_pages::asked(phone, &what, yes) {
        return;
    }
    match what.as_str() {
        "stop_sharing" if yes => {
            if let PageKind::Who(id, _) = st.page.clone() {
                act::set_visibility(&st.k, phone, &id, None, false);
                show_page(win, st, phone);
            }
        }
        d if d.starts_with("delete_place:") && yes => {
            let id = d.trim_start_matches("delete_place:").to_string();
            if st.k.bin(&id, phone.now()).is_ok() {
                st.undo = Some(id);
                say(win, "Deleted", true);
            }
            st.side = None;
            win.set_side_open(false);
            if matches!(st.page, PageKind::Place(_)) {
                st.page = PageKind::None;
                st.back_to.clear();
                win.set_screen(screen::TABS);
            }
            show_tab(win, st, phone);
        }
        "leave_form" => {
            if yes {
                save_form(win, st, phone);
            } else if crate::extra::is_settings_form(&st.form.kind) {
                crate::extra::back_to_settings(win, st, phone);
            } else {
                st.form = Form::default();
                close_map(st, phone);
                win.set_screen(screen::TABS);
                show_tab(win, st, phone);
            }
        }
        _ => {}
    }
}

/// Find's own Settings actions.
pub(crate) fn own_action(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    match id {
        "pause_menu" => item_tapped(win, st, phone, "pause"),
        "area" => open_page(win, st, phone, PageKind::Area),
        "share_links" => open_page(win, st, phone, PageKind::ShareLink),
        "get_help" => open_page(win, st, phone, PageKind::Help),
        "delete_history" => {
            st.choosing = "delete_history".into();
            win.set_choice_title(
                "Delete history · How far back? It waits in the recycle bin for 30 days.".into(),
            );
            win.set_choice_options(strings(vec![
                "Older than 6 months".into(),
                "Older than 1 year".into(),
                "Older than 2 years".into(),
                "Older than 3 years".into(),
                "All of it".into(),
            ]));
            win.set_choice_index(1);
            win.set_dialog(1);
        }
        other => {
            if !crate::extra::own_action(win, st, phone, other) {
                phone.log(&format!("settings: {id} not here yet"));
            }
        }
    }
}

/// First open's steps (`joined`: after joining, step 1 shows; without a server, Not connected first).
pub(crate) fn first_steps(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, after_join: bool) {
    st.step = if after_join || phone.joined() { 1 } else { 0 };
    show_step(win, st, phone);
}

fn show_step(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_screen(screen::STEP);
    let household = phone
        .household_name()
        .unwrap_or_else(|| "your household".into());
    let (step, title, line, items, main, second): (
        String,
        String,
        String,
        Vec<Item>,
        String,
        String,
    ) = match st.step {
        0 => (
            String::new(),
            w("fd_no_server_title"),
            w("fd_no_server_line"),
            vec![
                Item::note(&w("fd_still_works")),
                Item::note(&w("fd_off_until")),
            ],
            w("fd_join_connect"),
            w("fd_phone_only"),
        ),
        1 => {
            let names: Vec<String> = phone.household().into_iter().map(|(_, n)| n).collect();
            (
                w("fd_step1"),
                fill("fd_s1_title", &[&household]),
                w("fd_s1_line"),
                vec![
                    Item::number("", "", &w("fd_s1_card")),
                    Item::note(&find::people::names_line(&names, 3)),
                ],
                w("fd_continue"),
                w("fd_change_in_settings"),
            )
        }
        // without a server, Not connected comes first and step 1 (everyone can see you) is skipped: "1 of 2", "2 of 2"
        2 => (
            w(if phone.joined() {
                "fd_step2"
            } else {
                "fd_step1_of2"
            }),
            w("fd_s2_title"),
            w(if phone.joined() {
                "fd_s2_line"
            } else {
                "fd_s2_line_alone"
            }),
            vec![Item::note(&w("fd_s2_steps")), Item::note(&w("fd_s2_note"))],
            w("fd_allow_location"),
            w("fd_not_now"),
        ),
        _ => {
            let joined = phone.joined();
            let crash = if joined {
                w("fd_crash_line")
            } else {
                format!("{} · {}", w("fd_crash_line"), w("fd_needs_server"))
            };
            (
                w(if joined { "fd_step3" } else { "fd_step2_of2" }),
                w("fd_s3_title"),
                String::new(),
                vec![
                    Item::row(
                        "s3:drives",
                        &w("fd_notice_drives"),
                        &w("fd_notice_drives_line"),
                        if st.k.on("drives.on") { "On" } else { "Off" },
                    ),
                    Item::row(
                        "s3:crash",
                        &w("fd_crash"),
                        &crash,
                        if joined && st.k.on("crash.on") {
                            "On"
                        } else {
                            "Off"
                        },
                    ),
                    Item::note(find::words::CRASH_NOTE),
                ],
                w("fd_start_using"),
                String::new(),
            )
        }
    };
    win.set_s_step(step.into());
    win.set_s_title(title.into());
    win.set_s_line(line.into());
    win.set_s_items(crate::items(&items));
    win.set_s_main(main.into());
    win.set_s_second(second.into());
}

/// A step's main button.
pub(crate) fn step_main(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match st.step {
        0 => {
            crate::settings_action(win, st, phone, "paste");
            return;
        }
        2 => phone.ask("location"),
        3 => {
            st.k.state.welcomed = true;
            st.k.state.phone_only = !phone.joined();
            let _ = st.k.save();
            sharing(st, phone);
            win.set_screen(screen::TABS);
            win.set_tab(tab::MAP);
            show_tab(win, st, phone);
            return;
        }
        _ => {}
    }
    st.step += 1;
    show_step(win, st, phone);
}

/// A step's second button.
pub(crate) fn step_second(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match st.step {
        0 => {
            st.k.state.phone_only = true;
            let _ = st.k.save();
            st.step = 2;
        }
        1 => {
            st.step = 2;
            crate::open_settings(win, st, phone, find_logic::pages::WHO);
            return;
        }
        _ => st.step += 1,
    }
    show_step(win, st, phone);
}

/// A row on a step (step 3's switches).
pub(crate) fn step_item(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let key = match id {
        "s3:drives" => "drives.on",
        "s3:crash" if phone.joined() => "crash.on",
        _ => return,
    };
    let on = st.k.on(key);
    st.k.set(key, serde_json::Value::Bool(!on));
    let _ = st.k.save();
    show_step(win, st, phone);
}

/// Opens a form.
pub(crate) fn open_form(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, kind: &str) {
    close_map(st, phone);
    st.form = Form {
        kind: kind.into(),
        fields: Vec::new(),
        changed: false,
        id: String::new(),
    };
    let mut f: Vec<FormField> = Vec::new();
    let text = |key: &str, label: &str| FormField {
        kind: 0,
        key: key.into(),
        label: label.into(),
        ..FormField::default()
    };
    let chips = |key: &str, label: &str, opts: Vec<String>, chosen: i32| FormField {
        kind: 2,
        key: key.into(),
        label: label.into(),
        options: strings(opts),
        chosen,
        ..FormField::default()
    };
    let switch = |key: &str, label: &str, on: bool| FormField {
        kind: 3,
        key: key.into(),
        label: label.into(),
        value: if on { "on".into() } else { SharedString::new() },
        ..FormField::default()
    };
    let note = |t: &str| FormField {
        kind: 4,
        label: t.into(),
        ..FormField::default()
    };
    win.set_fm_map(kind == "place");
    if kind == "place" {
        let (at, zoom) = match act::here(&st.k) {
            Some(p) => ((p.lat, p.lon), 16.0),
            None => no_fix_view(phone),
        };
        let style = phone.map_style(map_dark(st, phone), st.k.on("maps.fallback"));
        if !style.is_empty() {
            phone.map_open(&style, at, zoom);
            st.map_open = true;
        }
        st.pin = Some(at);
    }
    let title = match kind {
        "place" => {
            f.push(note(&w("fd_pin_here")));
            f.push(text("name", &w("fd_name")));
            f.push(chips(
                "kind",
                &w("fd_kind"),
                find::places::Kind::ALL
                    .iter()
                    .map(|k| k.word().to_string())
                    .collect(),
                0,
            ));
            f.push(chips(
                "size",
                &w("fd_size"),
                vec![
                    "50 m".into(),
                    "150 m".into(),
                    "300 m".into(),
                    "500 m".into(),
                    "1 km".into(),
                ],
                1,
            ));
            f.push(chips(
                "whose",
                &w("fd_whose"),
                vec![w("fd_familys"), w("fd_mine")],
                0,
            ));
            f.push(note(&w("fd_tell_me_when")));
            f.push(switch("arrives", &w("fd_anyone_arrives"), true));
            f.push(switch("leaves", &w("fd_anyone_leaves"), true));
            w("fd_add_place")
        }
        "group_while" => {
            f.push(text("name", &w("fd_name")));
            f.push(chips(
                "ends",
                &w("fd_ends"),
                vec!["In 1 day".into(), "In 3 days".into(), "In a week".into()],
                1,
            ));
            f.push(note(&w("fd_group_ends_note")));
            f.push(note(&w("fd_whos_in_it")));
            for p in st.people.iter().filter(|p| !p.me) {
                f.push(switch(&format!("member:{}", p.id), &p.name, true));
            }
            w("fd_group_for_a_while")
        }
        _ => {
            f.push(text("name", &w("fd_name")));
            f.push(note(&w("fd_whos_in_it")));
            for p in st.people.iter().filter(|p| !p.me) {
                f.push(switch(&format!("member:{}", p.id), &p.name, true));
            }
            w("fd_new_group")
        }
    };
    st.form.fields = f
        .iter()
        .map(|x| {
            (
                x.key.to_string(),
                x.value.to_string(),
                x.chosen.max(0) as usize,
            )
        })
        .collect();
    win.set_fm_title(title.into());
    win.set_fm_fields(model(f));
    win.set_fm_problem(SharedString::new());
    win.set_screen(screen::FORM);
}

/// A field changed.
pub(crate) fn form_set(
    win: &FindWindow,
    st: &mut Ui,
    i: usize,
    text: Option<String>,
    chip: Option<usize>,
) {
    if let Some(f) = st.form.fields.get_mut(i) {
        if let Some(t) = text {
            f.1 = t;
        }
        if let Some(c) = chip {
            f.2 = c;
            let fields = win.get_fm_fields();
            if let Some(mut row) = slint::Model::row_data(&fields, i) {
                row.chosen = c as i32;
                slint::Model::set_row_data(&fields, i, row);
            }
        }
        st.form.changed = true;
    }
}

fn field<'a>(st: &'a Ui, key: &str) -> Option<&'a (String, String, usize)> {
    st.form.fields.iter().find(|f| f.0 == key)
}

/// Save.
pub(crate) fn save_form(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if crate::extra::is_settings_form(&st.form.kind) {
        crate::extra::save_form(win, st, phone);
        return;
    }
    let name = field(st, "name").map(|f| f.1.clone()).unwrap_or_default();
    let members: Vec<String> = st
        .form
        .fields
        .iter()
        .filter(|f| f.0.starts_with("member:") && f.1 == "on")
        .map(|f| f.0.trim_start_matches("member:").to_string())
        .collect();
    let result = match st.form.kind.as_str() {
        "place" => {
            let pinned = st.pin.map(|(lat, lon)| find::geo::Point::new(lat, lon));
            let Some(at) = pinned.or_else(|| act::here(&st.k)) else {
                win.set_fm_problem(
                    "Find needs to know where you are first: allow location, then try again."
                        .into(),
                );
                return;
            };
            let sizes = [50.0, 150.0, 300.0, 500.0, 1000.0];
            let form = act::PlaceForm {
                id: (!st.form.id.is_empty()).then(|| st.form.id.clone()),
                name: name.clone(),
                kind: find::places::Kind::ALL
                    .get(field(st, "kind").map_or(0, |f| f.2))
                    .copied()
                    .unwrap_or_default(),
                at,
                radius_m: sizes
                    .get(field(st, "size").map_or(1, |f| f.2))
                    .copied()
                    .unwrap_or(150.0),
                family: field(st, "whose").map_or(0, |f| f.2) == 0,
                arrives: field(st, "arrives").is_some_and(|f| f.1 == "on"),
                leaves: field(st, "leaves").is_some_and(|f| f.1 == "on"),
            };
            act::save_place(&st.k, phone, &form).map(|_| ())
        }
        "group_while" => {
            let days = [1, 3, 7]
                .get(field(st, "ends").map_or(1, |f| f.2))
                .copied()
                .unwrap_or(3);
            act::save_group(
                &st.k,
                phone,
                &name,
                &members,
                phone.now() + days * 86_400_000,
            )
            .map(|_| ())
        }
        _ => act::save_group(&st.k, phone, &name, &members, 0).map(|_| ()),
    };
    match result {
        Ok(()) => {
            st.form = Form::default();
            st.pin = None;
            close_map(st, phone);
            phone.run_job(find_logic::phone::jobs::SYNC, true);
            win.set_screen(screen::TABS);
            show_tab(win, st, phone);
        }
        Err(e) => {
            say(win, &e, false);
            win.set_fm_problem(e.into());
        }
    }
}

/// A form's choice row tapped: its choices in the choice dialog (`chose` takes the answer as `form:<row>`).
pub(crate) fn form_choose(win: &FindWindow, st: &mut Ui, i: usize) {
    let fields = win.get_fm_fields();
    let Some(row) = slint::Model::row_data(&fields, i) else {
        return;
    };
    st.choosing = format!("form:{i}");
    win.set_choice_title(row.label.clone());
    win.set_choice_options(row.options.clone());
    win.set_choice_index(row.chosen);
    win.set_dialog(1);
}

/// A place's own page: what it is, who's told, and Change and Delete.
fn place_page(k: &find_logic::keep::Kept, id: &str) -> (String, Vec<Item>) {
    let Some(r) = k.one(id) else {
        return (w("fd_tab_places"), vec![Item::note(&w("fd_place_gone"))]);
    };
    let name = r.str("name").unwrap_or_default().to_string();
    let kind = r
        .fields
        .get("kind_of")
        .and_then(|v| serde_json::from_value::<find::places::Kind>(v.clone()).ok())
        .unwrap_or_default();
    let radius = r.num("radius_m").unwrap_or(150.0);
    let size = if radius >= 1000.0 {
        format!("{:.0} km", radius / 1000.0)
    } else {
        format!("{radius:.0} m")
    };
    let family = r.str("owner") == Some("household");
    let on = |what: &str| {
        r.fields
            .get("alerts")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|a| {
                a.iter()
                    .any(|x| x.get("on").and_then(serde_json::Value::as_str) == Some(what))
            })
    };
    let told = match (on("arrive"), on("leave")) {
        (true, true) => w("fd_told_both"),
        (true, false) => w("fd_told_arrive"),
        (false, true) => w("fd_told_leave"),
        _ => w("fd_told_none"),
    };
    let v = vec![
        Item::row("", &w("fd_kind"), "", kind.word()),
        Item::row("", &w("fd_size"), "", &size),
        Item::row(
            "",
            &w("fd_whose"),
            "",
            &w(if family { "fd_familys" } else { "fd_mine" }),
        ),
        Item::row("", &w("fd_tell_me_when"), "", &told),
        Item::row(
            "place_change",
            &w("fd_place_change"),
            &w("fd_place_change_line"),
            "",
        ),
        Item::row(
            "place_delete",
            &w("fd_place_delete"),
            &w("fd_place_delete_line"),
            "",
        ),
    ];
    (name, v)
}

/// Change a saved place: Add a place's form with what it has, the map at the place (its pin is the map's middle).
fn edit_place(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(r) = st.k.one(id) else { return };
    open_form(win, st, phone, "place");
    st.form.id = id.to_string();
    win.set_fm_title(w("fd_place_change").into());
    if let (Some(lat), Some(lon)) = (r.num("lat"), r.num("lon")) {
        st.pin = Some((lat, lon));
        if st.map_open {
            phone.map_go((lat, lon), 16.0);
        }
    }
    let kind = r
        .fields
        .get("kind_of")
        .and_then(|v| serde_json::from_value::<find::places::Kind>(v.clone()).ok())
        .unwrap_or_default();
    let kind_i = find::places::Kind::ALL
        .iter()
        .position(|k| *k == kind)
        .unwrap_or(0);
    let radius = r.num("radius_m").unwrap_or(150.0);
    let size_i = [50.0, 150.0, 300.0, 500.0, 1000.0]
        .iter()
        .position(|s| (*s - radius).abs() < 1.0)
        .unwrap_or(1);
    let whose_i = usize::from(r.str("owner") != Some("household"));
    let on = |what: &str| {
        r.fields
            .get("alerts")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|a| {
                a.iter()
                    .any(|x| x.get("on").and_then(serde_json::Value::as_str) == Some(what))
            })
    };
    let flag = |b: bool| if b { "on".to_string() } else { String::new() };
    let set: Vec<(&str, Option<String>, Option<usize>)> = vec![
        (
            "name",
            Some(r.str("name").unwrap_or_default().to_string()),
            None,
        ),
        ("kind", None, Some(kind_i)),
        ("size", None, Some(size_i)),
        ("whose", None, Some(whose_i)),
        ("arrives", Some(flag(on("arrive"))), None),
        ("leaves", Some(flag(on("leave"))), None),
    ];
    let fields = win.get_fm_fields();
    for (key, text, chosen) in set {
        let Some(i) = st.form.fields.iter().position(|f| f.0 == key) else {
            continue;
        };
        if let Some(f) = st.form.fields.get_mut(i) {
            if let Some(t) = &text {
                f.1 = t.clone();
            }
            if let Some(c) = chosen {
                f.2 = c;
            }
        }
        if let Some(mut row) = slint::Model::row_data(&fields, i) {
            if let Some(t) = text {
                row.value = t.into();
            }
            if let Some(c) = chosen {
                row.chosen = c as i32;
            }
            slint::Model::set_row_data(&fields, i, row);
        }
    }
    st.form.changed = false;
}

/// Back from a form: "Save your changes?" when something changed.
pub(crate) fn form_back(win: &FindWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if st.form.changed {
        st.asking = "leave_form".into();
        win.set_ask_title(w("fd_save_changes").into());
        win.set_ask_text(SharedString::new());
        win.set_ask_yes(w("fd_save").into());
        win.set_ask_no(w("fd_dont_save").into());
        win.set_ask_danger(false);
        win.set_dialog(9);
        return;
    }
    if crate::extra::is_settings_form(&st.form.kind) {
        crate::extra::back_to_settings(win, st, phone);
        return;
    }
    st.form = Form::default();
    close_map(st, phone);
    win.set_screen(screen::TABS);
    show_tab(win, st, phone);
}

/// The recycle bin.
pub(crate) fn show_bin(win: &FindWindow, st: &Ui) {
    win.set_bin_title(w("plenty_bin").into());
    let items: Vec<crate::BinItem> =
        st.k.in_bin()
            .into_iter()
            .map(|(_, what, at)| crate::BinItem {
                title: what.into(),
                line: views::clock(at, &st.k).into(),
            })
            .collect();
    win.set_bin_items(model(items));
    win.set_screen(screen::BIN);
}
