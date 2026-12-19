# Plenty Find: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-find/releases/tag/v0.22.0 (pre-release, beta), from `main` d469a01, Release run 50453087396, on Plenty Core 0.33.0 (b75dbcd).
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50454794276 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50457546982 green; plentysoftware.org/apps/find/ shows 0.22.0.
- **Old releases:** none deleted; 0.1.0 kept as the fallback. Tags kept.

## 0.22.0 ready (18 Dec 2026, the alignment round): on Plenty Core 0.33.0 in the end, released 19 Dec (above)
- **On Plenty Core 0.33.0 (19 Dec):** submodule at v0.33.0 (b75dbcd). Join through Core's one flow (links opened from outside too; the first steps' button says Next, as the family's first opens); Help and Send feedback pages; the privacy round; ChoiceDialog; lock-screen words (Settings › Notifications › On the lock screen); **people photos** (Settings › Check-ins and help › Your photo, the household's photos on People and the panel); **a country's map kept on the phone** (Settings › Maps › On this phone, carries on, honours Wi-Fi only and Ask before mobile data); **two columns** (a person or a place beside the list); Export my history with nothing kept is a line, not a button. Household check added. Forms keep their fields at their own height (the one-field Keep history for box filled the page at large text and the walk lost its place). One debug key. Runs: **all green at 4f55bc3** (Build 50440666639, Screens 50440666685, Household 50440666593). Ready to release; the main session pushes it to `main`.
- **Paused (18 Dec, heat):** 3e0209b pushed (Export with nothing kept as a dialog); its Build 50254515469 and Screens 50254515470 were queued. 0851726: Build 50244520548 green; Screens 50244520559 green on five screens, large text red on Export my history's passing message (fixed in 3e0209b). Next: watch 3e0209b's runs to green.
- **Version** 0.22.0, VERSION_CODE 2 (APKs 21, 22, 23). Submodule at Core `origin/main` 43bf3ad (0.32.0's content; the
  `v0.32.0` tag is the same code). Release note `.github/release-note.md` written for Declan's users.
- **Core 0.32.0 moves:** `Tapped::Move` answered in `more_pages::moved` (Save to a folder through `save_file`, Share,
  Send to a device nearby with `plenty_backup::lan::send` and its code on a page, From a file, Scan another device's
  code with `lan::receive`, What's stored from `plenty_ui::transfer::whats_stored` with places, groups, days of
  history, drives and the bin); `sync_restoring` with `StoreRestore` and `Engine::ready_to_push` in `sync::round`;
  `crates/logic/src/rekey.rs` gone (Plenty Core's `plenty_store::rekey`); the restore no longer sets the household
  share again (Core's `bin.json` carries it; `Kept::put_back` keeps a binned thing household-shared for a backup
  made before 0.32.0); AppInfo already sent `group` and `install`; Slint from `tools/slint.sh` in Build, Release and
  Screens, `crates/app/Cargo.toml` names `../../../slint`; licence GPL-3.0-only (already); Screens job given 150 min.
- **Phone findings fixed** (click-through 1.2.0 §2): Centre on me no longer covered (the floating Check in is gone;
  Check in stays in the header); a place opens its own page with **Change this place** (the Add a place form, filled,
  the map at the place) and **Delete this place** (was straight to "Delete it?"); a form's problem shows at the top and
  as a message (Save with no name looked dead); the first steps read "Step 1 of 2 / 2 of 2" without a server, with
  words for using Find alone; People no longer shows "not connected" twice; Map style picks the look in one dialog
  (it opened Settings › Maps); Check in without a server offers Join instead of live-looking message buttons;
  "Travelled 0 km" (was -0); Add a place's Kind, Size and Whose are rows that open their choices (the form fit under
  Save); Show only my area's sizes and times are chips that say which is picked (also to TalkBack), its go button says
  the size and time; Share my location says nothing is shared until joining; Pause sharing is in the Map's More; the
  map opens on the whole country (or the world) without a fix instead of Townsville at street level.
- **Alignment findings fixed** (part 3 §7): the Map tab's title is "Map" (who's shown leads the line under it); rows
  that only showed a value (When still, When someone's watching, Battery use this week, Emergency number, the server's
  countries) are notes, not dead buttons; If Android keeps stopping Find opens Android's page for Find when the
  battery setting is already right; **the test build's Try Are you OK?** (Settings › Driving and safety, only in
  `org.plentysoftware.find.debug`) rings as after a crash with the countdown; Settings › Maps' "Show nothing" is
  honoured (OpenFreeMap was always used); the **No GPS strip** is built (the sharing service says how long Find has
  wanted a fix without one).
- **Runs:** see "0.22.0 runs" below.
- **Left, and why:**
  - Join Plenty Connect's QR scan and "use the Plenty Connect on this phone" (findings 14): Core 0.33.0's one Join
    flow (PR #15), per the brief; done when the main session says it merged.
  - A Household check (part 3 §0.2): its walk joins through the app's own join link and Join button, which is the
    join code Core 0.33.0 replaces; written with that flow.
  - The red "Find isn't working properly" strip on a fresh phone (finding 5) is the design's (Pic 12), kept; the
    duplicate People banner is gone.
  - Large text's "You · Waiting" card under the bottom bar (part 3 §7.5) and the walk ending early: checked in the
    next Screens and on the Pixel.

### Feature parity (0.22.0)
Find is new (no Kotlin app): parity is the outline 1.0.0 (§4 screens, §3 engine), the README, the F-Droid
description and everything decided since (this STATUS, the family review answers, Standard 3.3.0).
- [x] Map: household on one map, circles, three-stop panel, Switch to from the title, live while watched
- [x] People: a person, a day of history, drives and the weekly report, a drive, Call and Message (dial/messages only)
- [x] Places: add (pin = map's middle), **change and delete (0.22.0)**, arrive/leave, not here by, phone quiet, low battery, suggestions
- [x] Drives: top speed, fast driving, hard braking, fast starts, phone use, I was a passenger
- [x] Who sees what per person and kind, Show only my area, Pause sharing (People, Settings, More, the tile)
- [x] Check in (and its messages editor), Get help (hold), Help sent, Are you OK? (ring, plain screen, countdown), the family crash alert
- [x] Share for a while (1 h, 4 h, a day): link, QR code, Share
- [x] History: keep 30/60/90/365/typed/until deleted, Delete history, Export my history (GPX, KML, CSV), OwnTracks/GPX/KML/CSV in
- [x] Maps: the server's country map with the map token, OpenFreeMap fallback (and **Show nothing honoured, 0.22.0**), the travelling panel, the country worked out on the phone
- [x] Strips: Fix Find (health), offline, **No GPS (0.22.0)**, not connected
- [x] First open, Use Plenty Connect, the steps, Not connected
- [x] Widgets (Family, Person, Check in), the Pause sharing tile, shortcuts (check in, help, pause)
- [x] Plenty Connect join (paste), Sync every, Leave, What this app sends; Other ways to sync (pairing)
- [x] Your data: backups a day (7 kept, with the bin), Back up now, a folder, bring a backup back in (locked too); **Transfer between devices and What's stored (0.22.0)**
- [x] Make it yours, Accessibility, Format, Privacy and security (App lock, Hide from screenshots), Help, Send feedback, About
- [ ] Street names (`maps-where`): needs a Plenty Connect server feature (an address lookup on the household server, so no position goes elsewhere); for Plenty Connect 0.35.0 or later, not the app.
- [ ] Keeping a country's map on the phone (`maps.copies`): needs Plenty Core's resumable download of the server's PMTiles (a country is hundreds of MB), shared with Refuel: a Core item.
- [ ] Setting your own photo in Find and photos on the pins: Plenty Core's client has no call for the server's `people-photos` yet, and the pins have no picture form: a Core item (Find and Plenty Connect's web page).
- [ ] Press power 5 times for help: decided (card) to show only if the Pixel test shows Android lets it work; untested until the phone round.
- [ ] A live map on the share-for-a-while page: decided 17 Dec (the server's strict CSP; needs MapLibre GL JS served by Plenty Connect): a Plenty Connect item.

## Where it's at (17 Dec 2026): part A done, all three checks green (see the second session); first session below
- **0.1.0 (beta) released (17 Dec, evening)** without the phone click-check, at Declan's word, on Plenty Core 0.31.2 (submodule at `v0.31.2`, 67ab370): `main` 7e3e1a2 (pushed as that exact commit; `main` was made then), tag `v0.1.0`, https://github.com/plentysoftware/plenty-find/releases/tag/v0.1.0 (Release 50055762570, started by hand on `main` because a new branch's push doesn't meet release.yml's `gradle.properties` path filter; its tell-fdroid job green). Build and Screens green on that commit on `rust` (50046757122, 50046757196) and on `main` (50055728008, 50055728092). Three APKs (arm64 13, armv7 11, x86_64 12; version code 1 as set), each signed with the family key 1a5e1a45…45d83b (checked with apksigner). New for the release: `.github/release-note.md`, the family README (from Health's, the shared Help), `docs/icon.svg` ("Ping") and the download badges. The default branch is now `main`, as News. F-Droid's listing and the website page are another helper's job. Needs Plenty Connect 0.34.0 or newer to share.
- **On Plenty Core 0.31.1 (17 Dec):** the `plenty-core` submodule is at the released `v0.31.1` (488bed2; a text box opens the keyboard only on a tap), not this app's own Core branch; 0.30.0's changes are in (Help's Plenty Software row answered with `Tapped::Open`, privacy and export at their defaults, Slint's private keyboard patch after the download); the Screens check uses the submodule's own `tools/screens.py` (it carries on after a form's Save) instead of the `screens-tool` branch's. Gradle gets 4 GB on GitHub on the command line (with `-p android` it never read the repo's `gradle.properties`, so packaging ran on the 512 MB default and sometimes ran out). The bin in backups is Plenty Core's `plenty_store::binfile` (`bin.json`, each with its deletion day, shared with the household as before); a backup made before still brings its bin back (tests). `rust` 9888077: Build 50003490530 and Screens 50003490475 green. The walk now goes past Keep history for's Save to the end of Settings (88 pictures on the phone, was 54).
- **Screens check (17 Dec):** `.github/workflows/screens.yml` runs Plenty Core's `tools/screens.py` on pushes to `rust` and `main` on six screens (phone, large text, small phone, tablet, sideways, dark), results on `ci-results` as `screens-rust*`. Before the first start, `tools/screens_seed.sh` puts a made-up person in `files/rust` (records from `tools/screens_seed_data.py`, written into the store by `crates/logic/examples/screens_seed.rs`; the state file with screenshots allowed and True black), reads every file back and fails on a mismatch. The tool is Core's `screens-tool` branch (fcc6cc2: taps under the bottom bar, first-open fixes, no Scan the QR code on the camera-less emulator) until it reaches this app's core. Seed: two made-up places (Home and School) at made-up spots in a Brisbane park. `rust` 2741ed3, Screens 49939939338 green on all six (24 pictures each), Build 49939938871 green. Fixed from the pictures: **Android's Back closed Find from anywhere** (the window had no Back depth; now dialogs, pages, forms, Settings, then the Map); the map's Settings button was named by its word key (`plenty_settings`, which doesn't exist; now Settings), so a screen reader said the key; the Recycle bin said "%1$d days" (now Core's bin words). **For the next pass:** Settings › Sharing my location › Show only my area: tapping a size goes straight to the Map, so the check stops there and the pages after it aren't pictured yet; the join dialog's box has no label; the map's tiles are blank on the emulator; the Places tab (with the seeded places) isn't pictured (the check walks Settings).
- **Screens fix (17 Dec, second pass):** Show only my area picks a size and a time on its page (the picked ones filled in), then its Show only my area row starts it (it jumped straight to the Map on the first tap); a page opened from Settings goes back to Settings. `rust` 74a5a7d, Build 49944689476 and Screens 49944689427 green; the walk now reaches Location history (54 pictures, was 24). **Left:** it stops after Save in Keep history for (the walker taps Save, which rightly closes the form: a limit of Core's screens.py); the join dialog's box has no label.
- **Join box label (17 Dec):** the Join Plenty Connect dialog's box is named Paste a join link (Plenty Core's `plenty_connect_paste`), so a screen reader says what it's for; it had no label. `rust` 9c4aa23, Build 49984161415 and Screens 49984161330 green; picture 008 shows the label.
- Branch `rust` (this repo's only branch) at `c88f91a`, **Build green** (run 49837388573: engine, logic and app tests, Android clippy, the debug APKs `plenty-find-debug`). Outline 1.0.0 (`docs/outlines/`), handover 2.0.0 and the 47 pictures.
- **Engine** (`crates/find`, 52 unit tests + 17 doc tests, Build green): the fix filter and Kalman smoother, the
  tracking modes (still, walking, driving, watched, low battery, paused) and what the shell listens to, sending and
  the offline queue, places (arrive, leave, not here by, phone went quiet, low battery once per dip, suggestions),
  drives (top speed as the best 10 s, fast driving, hard braking, fast starts, phone use, the week), crash detection
  (no detection from driving, potholes, a speed bump, a dropped phone, a slammed door, hard braking, a kerb), who
  sees what, Show only my area, history and keeping, live mode words, Find's health, the people panel, the records,
  settings with the P list, GPX/KML/CSV both ways and OwnTracks in, the notification channels and words.
- **Logic** (`crates/logic`): what's kept (store, settings, state; records shared with the household), the changes
  people make, the sharing round (fixes → `<me>.now`, day batches, drives, arrive and leave, crash), Settings pages
  (§7.2–7.10), what each screen shows, Plenty Connect's sync.
- **App** (`crates/app`, `android/`): Map (the shared map with people and circles, the three-stop panel, the
  strips), People, Places, a person, a day, drives, a drive, Check in, Show only my area, Switch to, Invite, Share
  for a while, Get help (hold), Help sent, Fix Find, Who can see me for one person, first open, Not connected, the
  three steps, the place and group forms, Settings and the bin; the location service (Core's `PlentyTracking`),
  the sharing loop and the live channel's watches; widgets Family, Person and Check in; the Pause sharing tile; the
  shortcuts; proguard rules; Build (debug APKs `plenty-find-debug`) and Release (Plenty Apps, the shared F-Droid
  notify).
- **Core** `find-core` at `e0a50b0`, **Check green** (run 49834789213), from `refuel-core`: shell `tracking` (location all the time) and `presence` (screen
  signals), `plenty_sync::maptiles` (countries, map token, source order, our style), people and circles on the map.
- **Plenty Connect** `find-connect` at `d1feebe` (main merged in), draft PR #10, **Rust server green** (run 49845944455, the whole black-box suite with `test/find.test.mjs`): the `find` collection filtered per reader, watching through the
  live channel, share-for-a-while links, black-box tests `test/find.test.mjs`. **Released in Plenty Connect 0.34.0 (17 Dec, merged through Connect's PR #11).**

## Second session (17 Dec 2026, part A finished on the laptop)
- **Plenty Connect** `find-connect` (draft PR #10): **`maps-tiles`**: countries cut from Protomaps' newest daily
  build by `pmtiles extract` (go-pmtiles 1.31.2, BSD-3, built from source in `Dockerfile.rust` on GitHub, with the
  Noto Sans label fonts from Protomaps' basemaps-assets at a pinned commit), the region being the country's own 1°
  cells (a MultiPolygon from `country-boundaries`, so Fiji and the US with Alaska are tight), kept in
  `DATA_DIR/maps/countries/<CC>.pmtiles`, swapped in only once checked, updated weekly (on the admin's day), served
  with range requests under the day-long map token; any joined person asks (`POST /api/v1/maps/country`), an admin
  adds and removes on the web page (Find › Country maps, with the total, the free space and the update day); they
  don't count to anyone's storage; a new country is refused below 10 GB free. **Person photos** (`people-photos`),
  **Home Assistant** (home or away per ticked person as `device_tracker.plenty_find_<id>`, and the four events),
  the **nightly clean-up** by each person's Keep. Black-box tests in `test/find.test.mjs`; docs/api.md, README,
  SECURITY.md say the server (never a phone) reaches `build.protomaps.com`. **Released in Plenty Connect 0.34.0 (17 Dec, merged through Connect's PR #11).**
- **Core** `find-core`: Core 0.29.0 (main) merged in; the map files under `/api/v1/maps/t/<token>/` (Plenty Connect
  routes only `/api`); `tel:` opens Android's dial screen and `smsto:` its messages app (never calling or sending).
- **App**: Export my history (GPX, KML or CSV through the share sheet), the typed Keep (and the Keep riding in the
  visibility record for the server's clean-up), the check-in messages editor, medical notes, Your number; Are you
  OK? (Core's ring: the plain screen before the first unlock, Find's own countdown page after; I'm OK, Tell my
  family now, Call 000; the family is told when the wait runs out, by whichever of the app and the service gets
  there first); Add a place's map with the pin (the pin is the map's middle); Share for a while (1 h, 4 h, a day)
  with the link, its QR code and Share; the travelling panel and the `find_maps` notification (the country worked
  out on the phone, offered once a day, not again once asked); the server's countries on Settings › Maps and the
  map from the server when it has the country; Call and Message; arrive and leave carry their place. The window is
  see-through where the map shows (it wasn't: the map would have been hidden on the Pixel).
- **All three checks green (17 Dec 2026):** Find `rust` at `973a981`, **Build green** (run 49854483251: engine,
  logic and app tests, licences, Android clippy, the debug APKs; the first time the new app and Android code built:
  two Android clippy fixes, a `Country` type and `contains`). Core `find-core` at `3182e53`, **Check green** (run
  49853030477: check, native, shell-java); Find's submodule points at it. Plenty Connect `find-connect` at
  `38f68fd`, draft PR #10, **green** (run 49852923164: the Rust server and the image with go-pmtiles).

## Settings fixes (17 Dec 2026, from the Settings audit)
- **`rust` at `0acc732`, Build green (run 49863862504);** the first push (248b62a) failed only on Android clippy (an unused import, an auto-deref).
- Settings › **Plenty Connect, Other ways to sync, Backups and Permissions** open their pages (they only reopened the
  main page): `crates/app/src/more_pages.rs`, as Bookmarks and Little Joey. Plenty Connect: Core's page from the
  client, Sync every (kept in `find-app.json`, used for the sync job), Leave and Leave every device, What this app
  sends. Other ways to sync: pair by QR code (the code shows on a page, closed by Back) or by scanning, Check the
  code, Sync now, Unpair; the `find` collection goes between paired phones through Core's runner
  (`find_logic::devices`), only while this phone isn't joined to Plenty Connect; the `other_sync` background job.
  Backups (`find_logic::data`): Core's Export everything zip of every record and the settings, a backup a day in
  the background (the newest 7 in the app's `backups` folder), Back up now, a second copy in a folder the person
  picks. Permissions: location on, all the time, precise, battery, notifications, each asked for from its row.
- Help's **Plenty Software** row opens plentysoftware.org (Core's `housekeeping-core` does it without the case).
- Part B checks these on the Pixel (pairing needs two phones on one Wi-Fi).

## Bringing a backup back in (17 Dec 2026)
- **`rust` at `7d3eb7b`, Build green (run 49868449010: engine, logic and app tests, Android clippy, the debug APKs).** Settings › Backups' new **Bring a backup back in**, Your data's
  Choose what to import and Move from a file, and first open's Bring in a backup (it opens Your data, as Little Joey
  and Bookmarks) all open Android's document picker, only when the person taps.
- `find_logic::data::restore`: adds only what isn't here (records by id, keeping their share; the bin's stay in the
  bin; settings only where this phone hasn't set one); nothing here is changed. A locked backup (Plenty Core's
  `PLNTYLK` file) asks for its password on Find's dialog with the letters hidden, opened away from the screen; a
  wrong one says so and the dialog stays. It says what it did ("Brought back 12 things from the backup. 3 were
  already here and stayed as they are."); another app's file, a newer Find's and a damaged one are turned away in
  words. Your data's Choose what to export shares a backup through the share sheet. Tests: five in `data.rs`.
- Fixed on the way: a backup left out the bin's records though it said it carried them.
- Part B: bring a backup in on the Pixel, unlocked and locked (a `PLNTYLK` file made on the laptop with a made-up
  password), from Settings and from first open, by hand; the picker is never opened in automated checks.

## Next (exactly where to start)
1. Part B on the Pixel (below). Nothing of part A is left except what's held.
2. Plenty Connect: the main session merges PR #10 for the release; Refuel can use `maps-tiles` as it is (the
   same `plenty_sync::maptiles`). **Released in Plenty Connect 0.34.0 (17 Dec, merged through Connect's PR #11).**

## Part B's needs (the Pixel)
- Every screen, including the new ones: Export my history (a GPX opened in Plenty Maps), the typed Keep, check-in
  messages, medical notes, Your number, Share for a while (the link, the QR code scanned by another phone, the page
  in a browser, the link ending), the travelling panel (a made-up position for the debug build only, to add in part B), Settings › Maps with a server country, Call and Message (the dial and messages
  screens open with the number and nothing is called or sent).
- **Are you OK?** with a played crash trace (a debug-only way to start it is still to add, in part B): the ring through Do Not Disturb, the
  plain screen before the first unlock, the countdown page after, I'm OK, Tell my family now, the family told at 0.
- **The map:** the see-through window on the Map tab and the place form (the pin, drags and pinches), OpenFreeMap,
  and the server's country map with the map token (a test server with `AU` cut; check `http://` at home works with
  MapLibre or needs the network security config).
- The server's cut on a real server: Australia's size (for Pic 07, 15, 43), how long it takes, the percent shown.
- The background service and its notification, the screen signals while driving, "press power 5 times", the
  battery day (under 5% in 24 hours), screenshots, STATUS, the card and the log.

## Decisions made for Declan
- **17 Dec: released without the phone click-check at Declan's word; he checks after release.** Click-test left to do on the Pixel (uses Declan's real location: with him, not overnight), as in Part B's needs above:
  - First open and the three steps, Use Plenty Connect, joining a 0.34.0 server; location all the time, precise, battery and notifications from Settings › Permissions; a text box opens the keyboard only on a tap.
  - The Map: the see-through window (the map really shows), people and circles, the pull-up panel, Switch to; OpenFreeMap, and the server's country map with the map token (a test server with `AU` cut; whether `http://` at home works with MapLibre).
  - Places: Add a place's pin (drags and pinches), arrive and leave alerts, not here by, phone went quiet, low battery.
  - Drives and the background service with its notification, the screen signals while driving, live mode while watched.
  - Are you OK? with a played crash trace (a debug-only start still to add): the ring through Do Not Disturb, the plain screen before the first unlock, the countdown page after, I'm OK, Tell my family now, the family told at 0. Get help (hold), Check in and its messages.
  - Share for a while: the link, the QR code scanned by another phone, the page in a browser, the link ending.
  - Export my history (GPX into Plenty Maps), Keep, medical notes, Your number, Call and Message (the dial and messages screens open; nothing is called or sent).
  - Backups: Back up now, bring a backup back in (unlocked and locked) from Settings and first open; Other ways to sync with two phones.
  - The Family, Person and Check in widgets, the Pause sharing tile, the shortcuts; the battery over a day; "press power 5 times" (only if it works).
- 17 Dec: the release words say "Beta release: expect the odd rough edge" (release.yml), not "it works and is used every day", as this release hasn't been on a real phone yet. Put the old words back once the phone check has passed, if wanted.
- **Records made before joining Plenty Connect take this phone's ids (17 Dec):** on joining, before the first push, what's on the server comes down first, then every record this phone made before joining moves to its new id: records kept by person (`me.now`, `me.vis`, `me.h.…`, `me.look.…`) become the person's (`per_….now`) and the others (`me-…`) become `<device prefix><old id>`; references between records follow (anywhere in a record, whole values or keys), and the fields that named `me` (a place's owner, a group's maker and members, a check-in's and an alert's person) name the person. It runs once per server (the prefix it ran for is kept in the ledger) and only for records the server has never had (rev 0), so anything already sent keeps its id. A copy a paired phone sent across (Sync with another device) goes onto the record that phone already sent under its own prefix, this phone's fields on top, not beside it. Written in the app's logic (`crates/logic/src/rekey.rs`, the same file in every new app) rather than in Plenty Core for now: each app pins Core on its own branch, so a Core helper would have meant seven Core branches and pins moved before any app could use it; Core's STATUS says it moves into Plenty Core next. Test: `sync::tests::records_made_before_joining_*`.
- 17 Dec: the map test (handover §13.2) isn't run: Q59 and Refuel's build chose MapLibre Android in the shell.
- 17 Dec: the Kalman filter, tracking machine and crash and harsh-driving detectors start in Find's engine and move
  to Plenty Core when a second app uses them.
- 17 Dec: our own small geometry and GPX/KML code instead of `geo`, `gpx` and `kml`.
- 17 Dec: watching is `POST /api/v1/find/watch` on Plenty Connect 0.32.0's live channel; the watched phone hears it
  as a nudge and goes live (every 5 s) until 10 minutes after the last renewal.
- 17 Dec: hard braking and fast starts: GPS gives a fix every 15 s while driving, so the accelerometer's push along
  the ground leads (0.4 g / 0.35 g held 0.4 s) and the GPS speed confirms the direction. Starting values; tune on the
  Pixel with recorded drives.
- 17 Dec: the map tiles use a day-long map token in the address (`/maps/t/<token>/…`): MapLibre can't sign each
  tile request.
- 17 Dec: a place's kind is kept as `kind_of` (every record's `kind` is its record kind).
- 17 Dec: a restored backup takes in only settings this phone hasn't set (a setting already chosen here wins),
  and Find's own backups stay unlocked for now (a backup password, Plenty Core's row, isn't on Find's Backups page);
  locked backups still come in with their password.
- 17 Dec: alert words use "they" ("Mum says they're OK"), as Find doesn't know anyone's pronouns.
- 17 Dec: the Pause sharing tile opens Find at `tile:pause`, which pauses for an hour or resumes (Core's
  `PlentyTile` opens the app); a tile that toggles without opening is held.
- 17 Dec: the share-for-a-while page uses the server's own strict CSP (no inline style, no scripts); it is plain words (first name, where, updated, ends) refreshing every 15 s, with no
  scripts; a live map in the browser is held (it needs MapLibre GL JS served by the server).
- From the card: country maps on the server don't count to storage; no-server mode uses OpenFreeMap only; person
  photos on Plenty Connect; "press power 5 times" only if the Pixel test shows it works.
- 17 Dec (second session): the country from a position is worked out on the phone with `country-boundaries`
  1.2.0 (Apache-2.0; its data ODbL, © OpenStreetMap contributors, credited in About): its 360 × 180 raster is
  0.98 MB, under the outline's 2 MB, so nobody's position goes to the server to name a country.
- 17 Dec: `maps-tiles` as suggested, with these details: any joined person asks for the country they're in (the
  handover), and an admin also adds and removes countries on the web page (Find › Country maps); the files and fonts
  are under `/api/v1/maps/t/<token>/` (Plenty Connect routes only `/api`); kept in `DATA_DIR/maps/countries/`; the
  cut is the country's 1° cells, not its bounding box; the label fonts are served by the server (Core's style asks
  for them there); weekly updates on any day unless an admin picks one; one cut at a time, a failed one tried again
  after an hour; a new country refused below 10 GB free; the percent comes from the tool's own progress.
- 17 Dec: go-pmtiles is built from source in a Docker stage (`go install …@v1.31.2`, checked by Go's checksum
  database) for each platform, rather than a downloaded binary; basemaps-assets is pinned by commit.
- 17 Dec: person photos are kept in the server's database (`meta`, at most 64 KB, JPEG, PNG or WebP), so they go
  into the nightly backup and count to no one's storage; phones fetch only changed ones (`GET /api/v1/people/photos`).
- 17 Dec: Home Assistant gets only home or away (`home` when at a place whose kind is Home) as
  `device_tracker.plenty_find_<person id>` through its states API, sent on change and every 30 minutes, never a
  position; events carry the person's name and the place's name.
- 17 Dec: the nightly clean-up on the server reads the Keep setting from the person's own visibility record
  (`keep_days`, `drives_keep_days`), which reaches only its owner; without it the server clears nothing (the phone
  clears its own).
- 17 Dec: Call and Message need a number: each person adds theirs in Settings › Check-ins and help › Your number
  (a `<person>.card` record, the new kind `card`); without it the buttons say so. They open Android's dial and
  messages screens only.
- 17 Dec: Are you OK? rings through Core's `PlentyRing` (declared with `mediaPlayback` only); its Stop is I'm OK and
  its Snooze is Tell my family now.
- 17 Dec: Share for a while offers 1 hour, 4 hours or a day, showing the person's spot; the link needs the server's
  away address.
- 17 Dec: Add a place's pin is the map's middle (move the map under it); without a map it's where you are.
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin** (restoring brings back what was binned in the last 30 days). Checked on `rust`: this app's backup already does (`data::tests::the_bin_goes_in_the_backup_and_comes_back_to_the_bin`). Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

## Held (each with the suggestion being built)
- Street names (`maps-where`): place names and "Near Home" meanwhile.
- Phone copies of a country (`maps.copies`, download and resume on Wi-Fi): the setting is there; suggested for
  0.1.1 (Core's long-job download of `GET /api/v1/maps/t/<token>/<CC>.pmtiles`).
- The first person's screen (Pic 07) waiting for the server's map: suggested as is (the map from OpenFreeMap until
  ready; Settings › Maps says "Getting it…").
- Person photos on the web page and setting your own photo in Find: the server's side is built; suggested for
  part B (Core's photo picker, 256 × 256 JPEG).
- No GPS strip: needs the service to say Find wants a fix; built: the offline and health strips.

## Open questions
None new. (The two from the first session are decided above.)
