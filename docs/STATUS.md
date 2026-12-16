# Plenty Find: status

## Where it's at (17 Dec 2026, part A, first session)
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
  live channel, share-for-a-while links, black-box tests `test/find.test.mjs`.

## Next (exactly where to start)
1. Plenty Connect PR #10: `maps-tiles` (below), person photos, Home
   Assistant presence, the nightly clean-up by Keep.
2. App gaps: Export my history (GPX/KML/CSV through Your data), the typed keep, check-in messages editor, medical
   notes, the Are you OK? screen with Core's ring (the round already finds the crash and notifies), Add a place's
   map with the pin, Share for a while's link (the server's `POST /api/v1/find/share`) and QR, the travelling panel
   and the country offer, Plenty Connect's countries on Settings › Maps, Call and Message.
3. Merge the newest Core `main` into `find-core` before part B.

## Decisions made for Declan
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
- 17 Dec: alert words use "they" ("Mum says they're OK"), as Find doesn't know anyone's pronouns.
- 17 Dec: the Pause sharing tile opens Find at `tile:pause`, which pauses for an hour or resumes (Core's
  `PlentyTile` opens the app); a tile that toggles without opening is held.
- 17 Dec: the share-for-a-while page uses the server's own strict CSP (no inline style, no scripts); it is plain words (first name, where, updated, ends) refreshing every 15 s, with no
  scripts; a live map in the browser is held (it needs MapLibre GL JS served by the server).
- From the card: country maps on the server don't count to storage; no-server mode uses OpenFreeMap only; person
  photos on Plenty Connect; "press power 5 times" only if the Pixel test shows it works.

## Held (each with the suggestion being built)
- Street names (`maps-where`): place names and "Near Home" meanwhile.
- `maps-tiles` on the server: suggested: the server runs Protomaps' own `pmtiles extract` (BSD-3, go-pmtiles) on the
  daily build with the country's box, keeps `<CC>.pmtiles` under `DATA_DIR/maps/find/`, and serves it with ranges
  under the map token; until then the map comes from OpenFreeMap.
- No GPS strip: needs the service to say Find wants a fix; built: the offline and health strips.
- Records written before joining stay under `me.…`; suggested: re-key them to the person's id on joining.

## Open questions
1. Country from a position: `country-boundaries` if under 2 MB, else the server answers.
2. The server reaches Protomaps' build server (a new outside address for the server) and would need go-pmtiles in
   its image.
