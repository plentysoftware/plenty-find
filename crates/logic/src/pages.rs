//! Find's own Settings pages (handover §7) as data, on Plenty Core's `plenty_ui::settings`. Plenty Core draws them
//! and keeps the family order; Find gives its own section and pages.

use plenty_ui::settings::{ids, make, App, Page, Row, Value};

use crate::keep::Kept;
use crate::w;

/// Sharing my location.
pub const SHARING: &str = "fd_sharing";
/// Who can see me.
pub const WHO: &str = "fd_who";
/// Driving and safety.
pub const DRIVING: &str = "fd_driving";
/// Location history.
pub const HISTORY: &str = "fd_history";
/// Places and alerts.
pub const PLACES: &str = "fd_places";
/// Maps.
pub const MAPS: &str = "fd_maps";
/// Check-ins and help.
pub const CHECKINS: &str = "fd_checkins";

/// Find for Plenty Core's Settings.
pub fn app() -> App {
    App {
        name: w("app_home_name"),
        description: w("fd_settings_line"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![make::section(
            Some(&w("fd_g_find")),
            vec![
                make::opens(&w("fd_set_sharing"), "share", SHARING),
                make::opens(&w("fd_set_driving"), "car", DRIVING),
                make::opens(&w("fd_set_history"), "history", HISTORY),
                make::opens(&w("fd_set_places"), "place", PLACES),
                make::opens(&w("fd_set_maps"), "map", MAPS),
                make::opens(&w("fd_set_checkins"), "checkin", CHECKINS),
            ],
        )],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-find#help".into()),
        version: crate::VERSION.into(),
        home_assistant: false,
        widgets: Vec::new(),
        bottom_bar: true,
        export: Default::default(),
    }
}

/// The crates and projects About thanks, and the ideas Find took (ideas only, no code).
pub fn credits() -> Vec<String> {
    [
        "Plenty Core (GPL-3.0)",
        "Slint (GPL-3.0)",
        "MapLibre Native (BSD-2-Clause)",
        "jiff (MIT or Unlicense)",
        "serde and serde_json (MIT or Apache-2.0)",
        "Map data © OpenStreetMap contributors, through Protomaps and OpenFreeMap",
        "Ideas from Life360, OwnTracks, Traccar, Dawarich, OpenFamily, Grid and Starling",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

fn int(k: &Kept, key: &str) -> Value {
    Value::Int(k.num(key))
}

fn opts(list: &[(i64, &str)]) -> Vec<(Value, String)> {
    list.iter()
        .map(|(v, s)| (Value::Int(*v), s.to_string()))
        .collect()
}

fn texts(list: &[(&str, &str)]) -> Vec<(Value, String)> {
    list.iter()
        .map(|(v, s)| (Value::Text(v.to_string()), s.to_string()))
        .collect()
}

/// What people the Who can see me page lists: (id, name).
pub type People = Vec<(String, String)>;

/// Find's own page, if `id` is one.
pub fn own_page(id: &str, k: &Kept, people: &People, joined: bool) -> Option<Page> {
    let needs = |r: Row| {
        if joined {
            r
        } else {
            r.lined(&w("fd_needs_server"))
        }
    };
    Some(match id {
        SHARING => make::page(
            SHARING,
            &w("fd_set_sharing"),
            &w("fd_set_sharing_line"),
            vec![
                make::section(
                    None,
                    vec![
                        // without a server it says nothing is shared yet (it read as on and sharing: the phone check of 18 Dec)
                        if joined {
                            make::toggle("Share my location", None, "sharing.on", k.on("sharing.on"), None)
                        } else {
                            make::toggle("Share my location", None, "sharing.on", k.on("sharing.on"), None)
                                .lined(&w("fd_sharing_alone"))
                        },
                        make::opens(&w("fd_set_who"), "eye", WHO),
                        make::action("Pause sharing", None, "pause_menu", Some(&pause_value(k)), false)
                            .lined("For a time, or until a time"),
                        make::action(&w("fd_show_area"), Some("A random point inside the circle is its middle, so the middle never gives you away."), "area", None, false)
                            .lined(&find::area::row_line(2, 6)),
                        needs(make::action(&w("fd_share_for_a_while"), None, "share_links", None, false)),
                    ],
                ),
                make::section(
                    Some("How often"),
                    vec![
                        make::note("When someone's watching: every 5 sec. Only while someone has you open; it stops 10 minutes after they close it."),
                        make::choice("When driving", None, "rate.driving", opts(&[(10, "Every 10 sec"), (15, "Every 15 sec"), (30, "Every 30 sec")]), int(k, "rate.driving")),
                        make::choice(
                            "When walking",
                            None,
                            "rate.walking",
                            opts(&[(60, "Every minute or 100 m"), (120, "Every 2 min or 200 m"), (300, "Every 5 min or 500 m")]),
                            int(k, "rate.walking"),
                        ),
                        make::note("When still: GPS is off until you move."),
                    ],
                ),
                make::section(
                    Some("Battery"),
                    vec![
                        make::choice(
                            "Slow down when the battery is low",
                            None,
                            "battery.slow_below",
                            opts(&[(10, "Below 10%"), (15, "Below 15%"), (20, "Below 20%"), (30, "Below 30%"), (0, "Never")]),
                            int(k, "battery.slow_below"),
                        ),
                        make::toggle("Share my battery level", None, "sharing.battery", k.on("sharing.battery"), None),
                        make::note("Battery use this week: measured on this phone, and shown here after a few days."),
                        make::action("If Android keeps stopping Find", None, "battery_guide", None, false),
                    ],
                ),
                make::section(
                    Some("Being open"),
                    vec![make::toggle("Show who looked at me", None, "looked.on", k.on("looked.on"), Some("And let others see when you look at them"))],
                ),
            ],
        ),
        WHO => {
            let v = crate::act::visibility(k);
            let rows = vec![make::toggle(
                "New people in Family see me",
                None,
                "visibility.new_people",
                v.new_people,
                Some("Anyone who joins later starts with everything"),
            )];
            let mut family = Vec::new();
            for (pid, name) in people.iter().filter(|(p, _)| *p != k.state.me) {
                family.push(make::action(name, None, "who_person", Some(v.summary(pid)), false));
            }
            if family.is_empty() {
                family.push(make::note(&w("fd_nobody_yet")));
            }
            make::page(
                WHO,
                &w("fd_set_who"),
                &w("fd_set_who_line"),
                vec![make::section(None, rows), make::section(Some(&w("fd_family")), family)],
            )
        }
        DRIVING => make::page(
            DRIVING,
            &w("fd_set_driving"),
            &w("fd_set_driving_line"),
            vec![
                make::section(
                    Some("Drives"),
                    vec![
                        make::toggle(&w("fd_notice_drives"), None, "drives.on", k.on("drives.on"), Some("Starts when you're moving faster than 25 km/h")),
                        make::toggle("Show my speed on the map", None, "drives.show_speed", k.on("drives.show_speed"), None),
                        make::choice(
                            "Keep drive details",
                            None,
                            "drives.keep",
                            opts(&[(0, "Same as history"), (30, "30 days"), (90, "90 days"), (365, "365 days"), (-1, "Until I delete them")]),
                            int(k, "drives.keep"),
                        ),
                        make::opens("Who sees my drives and reports", "eye", WHO),
                    ],
                ),
                make::section(
                    Some("Crash detection"),
                    vec![
                        needs(make::toggle(
                            &w("fd_crash"),
                            Some("Find looks for a hard jolt, then the car stopping and staying put. It can miss a crash or mistake a bump for one. Everything is worked out on this phone."),
                            "crash.on",
                            joined && k.on("crash.on"),
                            Some("Only while driving faster than 30 km/h"),
                        )),
                        make::choice("Time to answer", None, "crash.wait", opts(&[(30, "30 seconds"), (60, "60 seconds"), (90, "90 seconds")]), int(k, "crash.wait")),
                        make::choice(
                            "Who's told",
                            None,
                            "crash.tell",
                            texts(&[("everyone", "Everyone who sees you"), ("chosen", "People I choose")]),
                            Value::Text(k.text("crash.tell")),
                        ),
                        make::toggle("Also offer to call 000", None, "crash.offer_000", k.on("crash.offer_000"), None),
                    ],
                ),
                make::section(
                    Some("Drive reports"),
                    vec![
                        make::choice(
                            "Fast driving",
                            None,
                            "reports.fast",
                            opts(&[(100, "Over 100 km/h"), (110, "Over 110 km/h"), (120, "Over 120 km/h"), (130, "Over 130 km/h"), (0, "Off")]),
                            int(k, "reports.fast"),
                        ),
                        make::toggle("Hard braking and fast starts", None, "reports.harsh", k.on("reports.harsh"), None),
                        make::toggle("Phone in use while moving", None, "reports.phone", k.on("reports.phone"), Some("Only when the screen is unlocked while you're driving")),
                        make::toggle("Weekly drive summary", None, "reports.weekly", k.on("reports.weekly"), None),
                        make::note("Crash detection can miss a crash or mistake a bump for one. Everything is worked out on this phone."),
                    ],
                ),
            ],
        ),
        HISTORY => {
            let keep = find::history::Keep::from_days(k.num("history.keep_days"));
            make::page(
                HISTORY,
                &w("fd_set_history"),
                &w("fd_set_history_line"),
                vec![make::section(
                    None,
                    vec![
                        make::toggle("Keep location history", None, "history.on", k.on("history.on"), None),
                        make::choice(
                            "Keep it for",
                            None,
                            "history.keep_days",
                            opts(&[(30, "30 days"), (60, "60 days"), (90, "90 days"), (365, "365 days"), (0, "Until I delete it")]),
                            int(k, "history.keep_days"),
                        )
                        .lined("30, 60, 90 or 365 days, a number you type, or Until I delete it"),
                        make::action("Keep it for a number of days", None, "keep_typed", Some(&keep.line()), false),
                        // nothing kept yet: a line that says so, not a button that can only say so (its message, then dialog, took
                        // the screens walk out of the app at large text and sideways)
                        if crate::more::days_kept(k) == 0 {
                            make::note("Export my history (GPX, KML or CSV): nothing to export yet. Find keeps where you've been once location is on.")
                        } else {
                            make::action("Export my history", None, "export_history", None, false).lined("GPX, KML or CSV")
                        },
                        make::action("Delete history", None, "delete_history", None, true),
                        make::note("Anything older than you keep is cleared by itself each night. Deleted history waits in the recycle bin for 30 days."),
                    ],
                )],
            )
        }
        PLACES => make::page(
            PLACES,
            &w("fd_set_places"),
            &w("fd_set_places_line"),
            vec![
                make::section(
                    Some("Arriving and leaving"),
                    vec![
                        needs(make::toggle("Arrive and leave alerts", None, "alerts.places", k.on("alerts.places"), None)),
                        make::choice("Wait before telling", None, "alerts.dwell", opts(&[(1, "1 minute"), (2, "2 minutes"), (5, "5 minutes")]), int(k, "alerts.dwell"))
                            .lined("Stops alerts when someone just drives past"),
                        make::choice(
                            "Quiet hours",
                            Some("Crash and help always come through."),
                            "alerts.quiet",
                            texts(&[("22:00-06:00", "10 pm – 6 am"), ("21:00-07:00", "9 pm – 7 am"), ("off", "Off")]),
                            Value::Text(k.text("alerts.quiet")),
                        ),
                    ],
                ),
                make::section(
                    Some(&w("fd_tab_people")),
                    vec![
                        needs(make::choice("Low battery alerts", None, "alerts.low_battery", opts(&[(0, "Off"), (10, "10%"), (15, "15%"), (20, "20%")]), int(k, "alerts.low_battery"))),
                        needs(make::toggle("Someone stopped sharing", None, "alerts.stopped", k.on("alerts.stopped"), None)),
                        needs(make::choice(
                            "Someone's phone went quiet",
                            Some("Worked out on this phone from when each person last updated. Not while they've paused."),
                            "alerts.quiet_after",
                            opts(&[(0, "Off"), (1, "After 1 hour"), (2, "After 2 hours"), (4, "After 4 hours"), (8, "After 8 hours")]),
                            int(k, "alerts.quiet_after"),
                        )),
                    ],
                ),
                make::section(
                    Some(&w("fd_tab_places")),
                    vec![make::toggle("Suggest places", None, "places.suggest", k.on("places.suggest"), Some("Find notices where you spend time and offers to save it. Worked out on this phone"))],
                ),
            ],
        ),
        MAPS => make::page(
            MAPS,
            &w("fd_set_maps"),
            &w("fd_set_maps_line"),
            vec![
                make::section(Some("On your server"), {
                    let here = k.state.country.code.as_deref();
                    let mut rows: Vec<_> = k
                        .state
                        .countries
                        .iter()
                        .map(|c| make::note(&format!("{}: {}", c.1, crate::more::countries_line(c, here))))
                        .collect();
                    if rows.is_empty() && joined {
                        rows.push(make::note("No countries yet. When you open Find in a country, the server is asked for its map."));
                    }
                    rows.push(make::note("A country is added when anyone in your household is there, and the server keeps it up to date. Only an admin can remove one, on the Plenty Connect web page."));
                    rows
                }),
                make::section(
                    Some("This phone"),
                    vec![
                        make::toggle("Download copies only on Wi-Fi", None, "maps.wifi_only", k.on("maps.wifi_only"), None),
                        make::toggle("Ask before using mobile data", None, "maps.ask_data", k.on("maps.ask_data"), None),
                    ],
                ),
                make::section(
                    Some("Map"),
                    vec![
                        make::choice(
                            &w("fd_map_style"),
                            None,
                            "maps.style",
                            texts(&[("theme", "Dark with the theme"), ("dark", "Always dark"), ("light", "Always light")]),
                            Value::Text(k.text("maps.style")),
                        ),
                        make::choice(
                            "When the server can't be reached",
                            Some("OpenFreeMap is a free map service. It sees which part of the map you look at, not who you are."),
                            "maps.fallback",
                            texts(&[("yes", "Use OpenFreeMap"), ("no", "Show nothing")]),
                            Value::Text(if k.on("maps.fallback") { "yes".into() } else { "no".into() }),
                        ),
                    ],
                ),
            ],
        ),
        CHECKINS => make::page(
            CHECKINS,
            &w("fd_set_checkins"),
            &w("fd_set_checkins_line"),
            vec![
                make::section(
                    Some("Check-ins"),
                    vec![
                        make::action("Check-in messages", None, "checkin_messages", Some(&checkin_messages(k).join(", ")), false),
                        make::action(
                            "Your number",
                            Some("For your family's Call and Message"),
                            "my_number",
                            Some(&crate::more::number_of(k, &k.state.me).unwrap_or_else(|| "Not added".to_string())),
                            false,
                        ),
                        needs(make::toggle("Ask someone to check in", None, "checkin.requests", k.on("checkin.requests"), Some("Lets family send you a request"))),
                    ],
                ),
                make::section(
                    Some(&w("fd_get_help")),
                    vec![
                        needs(make::toggle("Help button", None, "help.on", joined && k.on("help.on"), None)),
                        make::choice("Hold for", None, "help.hold", opts(&[(2, "2 seconds"), (3, "3 seconds"), (5, "5 seconds")]), int(k, "help.hold")),
                        make::choice(
                            "Help goes to",
                            None,
                            "help.tell",
                            texts(&[("everyone", "Everyone who sees you"), ("chosen", "People I choose")]),
                            Value::Text(k.text("help.tell")),
                        ),
                        make::choice("Live location after help", None, "help.live", opts(&[(30, "30 min"), (60, "1 h"), (120, "2 h")]), int(k, "help.live")),
                        make::action(&w("fd_get_help"), None, "get_help", None, false),
                    ],
                ),
                make::section(
                    Some("In an emergency"),
                    vec![
                        make::note("Emergency number: 000. Get help's Call button rings it; nothing is called by itself."),
                        make::action("Medical notes for family", Some("Shown to your family with a help or crash alert. Plain text only, not medical advice."), "help_notes", Some(if k.text("help.notes").is_empty() { "Off" } else { "On" }), false),
                    ],
                ),
            ],
        ),
        ids::NOTIFICATIONS => notifications(k),
        _ => return None,
    })
}

fn pause_value(k: &Kept) -> String {
    if k.num("sharing.pause_until") > 0 {
        "Paused".into()
    } else {
        "Off".into()
    }
}

/// The check-in messages.
pub fn checkin_messages(k: &Kept) -> Vec<String> {
    k.get("checkin.messages")
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

fn notifications(k: &Kept) -> Page {
    use find::words::Channel;
    let mut rows = Vec::new();
    for c in Channel::ALL {
        let r = match (c, c.key()) {
            (Channel::Sharing, _) => make::action(
                c.name(),
                Some("Android needs this while Find shares your location."),
                "android_notifications",
                Some("Always on"),
                false,
            ),
            (Channel::Alerts, _) => make::action(
                c.name(),
                Some("So nobody misses an emergency."),
                "android_notifications",
                Some("Always on"),
                false,
            ),
            (_, Some(key)) => make::toggle(c.name(), None, key, k.on(key), None),
            _ => continue,
        };
        rows.push(r);
    }
    // On the lock screen (Plenty Core 0.33.0's lock-screen words): who's where stays off a locked phone if wanted
    rows.push(make::choice(
        "On the lock screen",
        Some("A locked phone can show everything, only \"Something to see in Find\", or nothing from Find."),
        "notify.lock_screen",
        texts(&[
            ("everything", "Everything"),
            ("words", "Find's words only"),
            ("nothing", "Nothing"),
        ]),
        Value::Text(k.text("notify.lock_screen")),
    ));
    rows.push(make::action(
        "Android's notification settings",
        None,
        "android_notifications",
        None,
        false,
    ));
    make::page(
        ids::NOTIFICATIONS,
        "Notifications",
        "What Find tells you, and how",
        vec![make::section(None, rows)],
    )
}

/// Keeps a setting from a Settings row; false when it isn't Find's.
pub fn set(k: &mut Kept, key: &str, v: &Value) -> bool {
    if find::settings::default_of(key).is_none() {
        return false;
    }
    let json = match (key, v) {
        ("maps.fallback", Value::Text(t)) => serde_json::Value::Bool(t == "yes"),
        (_, Value::Bool(b)) => serde_json::Value::Bool(*b),
        (_, Value::Int(i)) => serde_json::Value::from(*i),
        (_, Value::Text(t)) => serde_json::Value::String(t.clone()),
    };
    k.set(key, json);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_shows() {
        let d = tempfile::tempdir().unwrap();
        let k = Kept::open(d.path()).unwrap();
        let people = vec![("mum".to_string(), "Mum".to_string())];
        for id in [
            SHARING,
            WHO,
            DRIVING,
            HISTORY,
            PLACES,
            MAPS,
            CHECKINS,
            ids::NOTIFICATIONS,
        ] {
            let p = own_page(id, &k, &people, true).unwrap();
            assert!(!p.sections.is_empty(), "{id}");
        }
        assert!(own_page("nope", &k, &people, true).is_none());
        assert_eq!(app().own.len(), 1);
        let mut k = k;
        assert!(set(&mut k, "maps.fallback", &Value::Text("no".into())));
        assert!(!k.on("maps.fallback"));
        assert!(!set(&mut k, "other.key", &Value::Bool(true)));
    }
}
