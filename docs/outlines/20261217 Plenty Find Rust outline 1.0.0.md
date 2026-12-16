20261217 · Plenty Find Rust outline · 1.0.0

# Plenty Find 0.1.0 in Rust: the build outline

**For:** Declan and the helpers on Plenty Find. **From:** the Find helper, 17 December 2026, after the design handover 2.0.0 (all of it), the 47 pictures, the family review answers 1.0.0, the new apps and privacy answers 1.2.0 and the rebuild playbook 1.0.0. Declan's go is already given (16 Dec: A1 yes, R5 yes, Q58, Q59), so this outline is the plan being built, not a question. Questions that are truly new are in §10.

## 1. What and where

| | |
|---|---|
| App | **Plenty Find** · home-screen name **Find** · `org.plentysoftware.find` (debug `.debug`) · 0.1.0 (beta), `VERSION_CODE` 1 (× 10 + ABI) |
| Repo | `plentysoftware/plenty-find`, branch `rust` (the repo was empty: `rust` is its first branch; the main session releases to `main`) |
| Core | branch `find-core` (worktree `~/plenty/plenty-core-find`) from `refuel-core` (a72550a: the shared map) |
| Plenty Connect | branch `find-connect` (worktree `~/plenty/plenty-connect-find`), Rust `server/`, draft PR, tests on GitHub only |
| Family | Plenty Apps, F-Droid repo `plenty-fdroid`, GPL-3.0, the family's release key |
| Look | coral bars `#C2452D`, sky accent `#5CC8FF` (dark text `#00151F` on it), navy icon tile `#16324F`, the Ping logo; true black by default |

## 2. The map: decided, not tested again

Declan's Q59 and the Refuel build settle §13.2's map test: **MapLibre Android 11.8.0 in the shell** (`android-map`, `plenty_shell::map`), drawn under the see-through Rust screen with Core's `PinMap` piece on top. Find reuses it as it is (refuel-core): person pins are `plenty_ui::pins` with a round picture-or-initials form added (§5). Sources, in order: a phone copy of the country (`pmtiles://file://…`), the household's server (its style and PMTiles), OpenFreeMap when `maps.fallback` is on. Never `tile.openstreetmap.org`.

## 3. Three crates in the app (the family shape, as Refuel and Little Joey)

- **`crates/find` (the engine):** plain Rust, no Android, every rule in §8 of the handover with unit tests. Modules:
  - `fix` the fix filter (accuracy over 100 m dropped, jumps over 300 km/h dropped, a simple Kalman smoother);
  - `track` the Still / Walking / Driving / Watched / Low battery / Paused machine with rates as settings, and what the shell is asked for in each (GPS rate, passive, significant motion, accelerometer, the screen signals);
  - `send` batching (60 s moving, 15 s driving, at once for arrive, leave, help and crash), the offline queue oldest first;
  - `places` circles, arrive and leave with the wait, leave at radius + 50 m, "not here by", "phone went quiet", low battery once per dip, place suggestions (150 m, 3+ days in 14, 2+ hours, Home or Work or Other, once a day, Not now for 30 days);
  - `drives` start and end, kept at 1 km and 3 min, Douglas–Peucker at 10 m, top speed as the best 10-second average, fast driving, hard braking, fast starts, phone use, "I was a passenger", the weekly summary (Sunday 6 pm, Monday to Sunday);
  - `crash` the detector (4 g jolt over 60 ms, then under 5 km/h within 10 s from 30+, then still 20 s; once per 5 minutes; only driving, battery over 10%, joined, on), tested with recorded and synthetic traces, no false alarm from any non-crash trace;
  - `visibility` everyone sees everything by default, per person and per kind, "Where I am" off turns off "Where I've been", crash and help always go;
  - `area` Show only my area (a random centre within the radius, fixed for the session, the end time);
  - `history` days, stays, retention (30/60/90/365/typed 1–3650/until deleted), Delete history's "how far back", nightly clean-up into the bin;
  - `live` watch renewals (every 60 s, stops 10 minutes after the last), the status line words;
  - `health` the six checks in order, the strip's words, offline after 60 s, no GPS after 2 minutes;
  - `people` the panel's order (moving first, then by name, You last), the stops (no Show all with 6 or fewer), the "where" words ("Driving", "At Work", "Offline · 2 h");
  - `model` the `find` collection's kinds (§9.3) as records, unknown fields kept;
  - `settings` every key, default and the P list (checked against the "Stays on this phone" words);
  - `export` `.plentyfind` (`PLENTYFIND1`), GPX, KML, CSV both ways, OwnTracks JSON in;
  - `words` every word a person sees that isn't Core's.
- **`crates/logic`:** the store, sync with Plenty Connect (the `find` collection and the live channel), the `Phone` trait the app gives it, views (what each screen shows) and pages (Settings).
- **`crates/app`:** the Slint screens (`find.slint`), `lib.rs`, `screens.rs`, `android.rs` (hooks, widgets, tile, shortcuts), its own workspace as every family app.
- **`android/`:** the manifest (Plenty Core's activity, the location service, the boot receiver, widgets, the tile, shortcuts, the ten channels), proguard rules (keep `org.plentysoftware.shell.**` and the manifest classes, `-dontwarn androidx.activity.result.contract.ActivityResultContract`).
- **Workflows:** `build.yml` (engine and logic tests, clippy, cargo-deny, the app for Android, debug APKs `plenty-find-debug`) and `release.yml` (Plenty Apps family, `plenty-fdroid`).

## 4. Screens (Pic 02 to 47), all in 0.1.0

First open, Use Plenty Connect?, Steps 1–3, First person on the server, Not connected; Map (three panel stops, the strips, the travelling panel, no-server map), Switch to, New group, Group for a while, Show only my area, Check in; People, a person, a day, drives and the weekly report, a drive, Invite, Share for a while; Places, Add a place; Are you OK? (styled and plain), the family crash alert, Get help, Help sent; Fix Find; Settings and its pages (§7.1–7.12); widgets (Family, Person, Check in), the Quick Settings tile, the shortcuts `checkin`, `help`, `pause`.

## 5. Plenty Core pieces (branch `find-core`)

Already there and reused: the shared map (`map`, `android-map`, `pins`, `PinMap`, `ChipsWithMore`), `listen` (the keep-alive service), `plenty_sync::live` (the long poll), `WarningCard`, `ring` and the plain screen (Clock's), widgets, the tile, shortcuts, `background`, `permission`, notifications, the photo picker.

New, each with tests:
1. **Shell `tracking`** (Java `PlentyTracking`): the location foreground service (type `location`) with the app's notification words; fixes from GPS, network and passive at the rate Rust asks for, handed to Rust as lines; Android's proximity alerts for places; the significant-motion one-shot; restart after boot. No Google services. Rust side: `Ask` (what to listen to), `Fix::from_line`.
2. **Shell `presence`** (Java `PlentyPresence`): the "screen unlocked" (`USER_PRESENT`) and "screen on/off" signals, registered only while asked (Find asks only while driving), counted and timed; Rust reads the latest.
3. **Shell `motion`**: the accelerometer at a chosen rate (50 Hz for crash detection) into a ring buffer that Rust drains, only while driving.
4. **Map tiles from the server** (`plenty_sync::countries`, `plenty_ui::pins::Tiles::Server`): the server's `maps-tiles` feature, its country list, asking for a country, the style address (signed), and the order phone copy → server → OpenFreeMap. Refuel uses the same.
5. **Pins for people**: a round pin with initials on the person's colour (or picture) and a small label, and circles (places, areas) as GeoJSON for the map.
6. **The top strip** (`WarningCard` as a strip) and **`MapPanel`** (map above, a two-column `PeopleGrid` below, three stops, the handle a 48dp button, No swiping honoured).

Held in Core (built in Find's own engine for now, moved when a second app needs them): the Kalman filter and the tracking machine (Little Joey's walks later), the crash and harsh-driving detectors.

## 6. Plenty Connect (branch `find-connect`, Rust `server/`)

1. Collection `find` (app entry `find`, `org.plentysoftware.find`) with the §9.3 kinds, and **filtering per reader**: each person's `visibility` record is applied before `location`, `history`, `drive` (events only with `reports`) or the battery fields go to another person; `area` replaces `location` while on; `alertevent` crash and help always go.
2. **Watching**, on 0.32.0's live channel (`POST /api/v1/live`, Little Joey's): `POST /api/v1/find/watch {person}` makes the watched person's devices hear "watch" with `until` = now + 10 minutes.
3. **`maps-tiles`**: countries on request (`POST /api/v1/maps/country {code}`), cut from Protomaps' daily build, kept up to date weekly, removed by admins only; `GET /api/v1/maps/countries`; PMTiles served with range requests to joined phones; country maps don't count to anyone's storage (decided). Refuel waits for this.
4. **`sharelink`**: `GET /s/<token>`, a plain public page (first name, the map from OpenFreeMap in the browser, live position or area, "Updated N sec ago", the end), no cookies, strict CSP, "This link has ended", 128-bit tokens, rate-limited.
5. **Person photos** (decided: in): a small picture per person, synced to household phones.
6. **Home Assistant**: home or away for people an admin ticks; arrived, left, help, crash events if ticked.
7. Nightly clean-up of `history` and `drive` per person's Keep setting, into Recently deleted for 30 days.
8. Black-box tests for each, old apps unaffected.

## 7. Crates and licences

`serde`, `serde_json` (MIT/Apache-2.0) in the engine, with our own geometry (haversine, point in circle, Douglas–Peucker) instead of `geo` (small and enough); `jiff` in logic for local days and the weekly summary; `zip` for `.plentyfind`; GPX and KML written and read by our own small code (the formats are simple; `gpx`/`kml` would add `xml-rs` and more); `country-boundaries` (the StreetComplete data, ISC) for the country from a position if it's under 2 MB, else the server answers which country (§10 Q2). The map engine (C++) stays in the shell's `android-map`, as Declan agreed.

## 8. Order of work

Part A (laptop): this outline · the engine with tests · Core pieces · the app (every screen, Settings, widgets, `android/`, workflows) · the Plenty Connect pieces. Push after each, Build and Check green.
Part B (the Pixel): every screen, the background service and its notification, the screen signals while driving (a short drive by Declan), the map from OpenFreeMap and the server, "press power 5 times" tested (the row hidden unless it works), the battery day (target under 5% in 24 hours), screenshots, STATUS, the card and the log. The main session releases Core, Plenty Connect and Find.

## 9. Decisions made for Declan (also in STATUS)

- The map test of §13.2 is not run: Q59 and Refuel's build chose MapLibre Android in the shell.
- The Kalman filter, tracking machine and detectors start in Find's engine and move to Core when a second app uses them (Core rule 14 then applies).
- Our own small geometry instead of `geo`; GPX and KML by our own code.
- Watching is Find's own endpoint on the 0.32.0 live channel rather than a new stream.
- Country maps on the server don't count to storage; no-server mode uses OpenFreeMap only; person photos are in this Plenty Connect update; "press power 5 times" is shown only if the Pixel test shows it works (all from the card).

## 10. New questions (building goes on with the suggestion)

1. **Street names** (`maps-where`): suggest held for 0.1.0; place names and "Near Home" meanwhile.
2. **Country from a position:** suggest `country-boundaries` if under 2 MB; otherwise the phone asks the server only when it moves country.
3. **Protomaps' build:** the server reaches `build.protomaps.com` (a new outside address for the server, said on the privacy pages).
