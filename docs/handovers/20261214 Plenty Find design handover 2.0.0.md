20261214 · Plenty Find design handover · 2.0.0

# Plenty Find: design handover

**For:** Claude Code, building Plenty Find in Rust on Plenty Core. **From:** the Plenty Find design chat, 14 December 2026, after reading the Plenty Software Standard 3.2.0, the app layout sheet 2.2.0, the new-app starter 3.2.0, `20261214 Plenty Find handover 1.1.0`, Find's card (`2-New-Apps/Find/README.md`), the Plenty Find design chat starter 1.0.0, the 10 December design chat, and research on Life360, OwnTracks, Traccar, Dawarich, OpenFamily, Grid, Starling and MapLibre. **Replaces:** `20261214 Plenty Find handover 1.1.0.md` (move it to `9-Old/`).

The Plenty Calculator and Plenty Clock design handovers were not attached to this chat. This handover follows the starter's 16-section format. Where a detail of Clock's handover (ringing, the plain screen before first unlock, warning cards) applies, **Clock's handover wins on how it's built**, and this one on what Find does.

## Contents

1. Read this first
2. Decisions Declan made
3. The app: what stays the same
4. Today's app against the Standard (new app: none)
5. The screens
6. New in this release
7. Settings
8. Rules the engine must keep
9. Data
10. Inventory
11. Crates (and the shell)
12. For Plenty Core and Plenty Connect
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

**The job, in five lines**
1. Build Plenty Find, a Life360-style family location app, as a **new Rust app on Plenty Core**, `plentysoftware/plenty-find`, version 0.1.0.
2. People in a household see each other on a live map. They get told when someone arrives at or leaves a place, and they can look back over days and drives. Find also notices drives and possible crashes, and has a help button.
3. It needs the household's **Plenty Connect** server. Without one it works on the phone alone, for the person's own records (§5.8).
4. **Battery is the make-or-break part.** Every screen and setting below says how it keeps battery low. The target is in §14.
5. Plenty Core pieces first (§12.1), then one Plenty Connect update (§12.2), then the app.

**What not to change without a design chat:** the screens and words in §5, the Settings order in §7, the visibility rule (everyone sees everything by default, §2), and the no-server rules (§5.8).

**Where to ask:** write questions in `docs/STATUS.md` under Open questions and keep going on everything else (Standard §0 rule 10). Anything a person sees that isn't covered here goes back to a design chat.

**Rules that never bend:** no Claude or AI credit anywhere. No other app's code copied in: Life360, OwnTracks, Traccar, OpenFamily, Dawarich, Grid and Starling are **ideas only**, credited as "ideas from" in About and the README.

---

## 2. Decisions Declan made

| Decision | Why / when |
|---|---|
| A Life360-style family location app, in the Plenty Apps family | 10 December 2026 |
| Icon "Ping", coral bars `#C2452D`, sky accent `#5CC8FF`, navy icon tile `#16324F` | 10 December, kept 14 December |
| Location history on by default: 30 days by default, or 60, 90, 365, a typed number of days, or Until I delete it. One **Delete history** button asks how far back, and deleted history waits in the bin for 30 days | 10 December |
| Everything syncs to Plenty Connect, settings included, so a new phone picks straight up | 10 December |
| Maps are OpenStreetMap, live from Plenty Connect, with OpenFreeMap as the backup. Never `tile.openstreetmap.org` | 10 December |
| **Maps come to the server automatically, one country at a time, wherever someone is.** The first person to use Find on a server, admin or not, waits while the server downloads the country they're in. Anyone in a country the server doesn't have is offered that country (a notification and a panel). The server downloads it and keeps every country up to date by itself. **Only an admin can remove a country.** Admins don't pick countries at set-up. This replaces 1.1.0's §6 flow | 14 December |
| A phone can also keep its own copy of a country for offline use, on Wi-Fi by default, with a warning on mobile data | 14 December |
| Our own Rust on Plenty Core. Go outside Rust only where it's really needed (the map engine) | 14 December |
| **Map layout: option B.** A map with a list of people under it, two people side by side, 6 showing when Find opens. Swipe or tap up for everyone, and down for a full-screen map. Each person shows only a picture, a name and where they are ("Mum · Driving"). Tapping opens their page with the rest | 14 December |
| **Everyone in the household sees everything by default**: location, history, drives, drive reports and battery. Each person can turn any of these off for anyone. Setup step 1 tells them so, with Continue and "Change this in Settings" | 14 December ("it's a family program") |
| **Find needs a server.** Start fresh with no server shows a big notice. Find then works for the person's own records only: history, places, drives and drive reports. Family, alerts, **crash detection and help are off**, but their code stays in the app so they can come on later | 14 December |
| Live mode: a location **every 5 seconds while someone is watching** | 14 December |
| **Find isn't working properly** strip: if anything Find needs is missing (location all the time, battery optimisation, notifications, precise location, location turned on), a strip across the top of every main screen says Find isn't working, with **Fix it** | 14 December |
| **Offline and no-GPS strips** across the top, saying what the family sees meanwhile | 14 December |
| All the features recommended in the chat are in 0.1.0, done the recommended way (§6) | 14 December |
| Map engine: MapLibre, driven from Rust through its Rust bindings if a test shows it works well, otherwise MapLibre Android in the shell. Not the CoMaps engine | 14 December (recommendation taken) |
| Crash detection on by default when joined. It never calls 000 by itself, and offers a one-tap **Call 000** | 14 December (recommendation taken) |
| The help button is in. It alerts the family, and can open the phone ready to call 000 | 14 December (held SOS idea, now approved) |
| Location stays on the family's normal server encryption (encrypted in transit and at rest, server run by the household). No end-to-end locking in 0.1.0 | 14 December (recommendation taken) |
| Icons, logos and Settings use the family's newest set (Standard §5.4, layout sheet 2.2.0) | 14 December |
| Still held (not in 0.1.0): child roles, trips and heatmaps, arrivals added to Calendar, speed-limit warnings, iPhone | 10 and 14 December |

**Recommendations given in the chat, which Declan's "add all features the way you recommend" covers.** Claude Code follows these, and lists them in STATUS under Decisions made for Declan:
- The map and list split is a new Plenty Core piece (§12.1), because Plenty Core has no pull-up sheets.
- Crash and help alerts always reach everyone, even someone the person has hidden their location from.
- "Share for a while" links are in.
- Anyone can make a group for a while.
- The "phone went quiet" alert defaults to 2 hours.

---

## 3. The app: what stays the same

| | |
|---|---|
| Name | **Plenty Find** (full name on first open, About, README, website) |
| Home-screen name | **Find** |
| Short name (Settings header, labels) | Find |
| App ID | `org.plentysoftware.find` (debug: `org.plentysoftware.find.debug`) |
| Repo | `plentysoftware/plenty-find` (Declan created it, empty) |
| Signing | The family's one release key (`PLENTY_KEYSTORE_B64`, `PLENTY_KEYSTORE_PASSWORD`, `PLENTY_KEY_ALIAS`). Give Declan the exact commands |
| Version | 0.1.0 (beta), `VERSION_CODE` 1, then × 10 + ABI (Standard §15) |
| Android | 8.0 or newer. Android only |
| App colour | Coral `#C2452D`: bars and the Settings header tile. White text on it is 5.0:1. Second text on the bar uses `#FFF3EE` (4.6:1), never `#FFE1D6` (4.1:1, fails) |
| Accent | Sky `#5CC8FF`: things you press. Text on it is dark (`#00151F`) |
| Icon | **Ping**: navy tile `#16324F`, coral pin `#E4613F` with a navy centre, two cream rings `#F6EDE4` under it (the outer one at 35%). Files `Plenty Find.svg` and `Plenty Find.png` (512 × 512). The themed one-colour icon is `Plenty Find themed.svg`. The Settings header and notification icon is the white **ping mark** (`Icons/ping-mark.svg`) on coral |
| Bottom bar | **Map · People · Places** |
| Licence | GPL-3.0 |
| Collection | `find` (one collection, `kind` in the data, §9) |
| Backups | Yes |
| Theme | True black by default, plus Light and Dark |

---

## 4. Today's app against the Standard

None: Find is a new app. Nothing to take over, no Kotlin data.

---

## 5. The screens

Pictures are named `20261214 Plenty Find NN <screen>.png` in `Designs/` and referred to here as **Pic NN**. Every screen follows the layout sheet. Words in quotes are exactly what's on screen. The test data in the pictures (Mum, Sarah, Dad, Liam, Grace, Pop, Nan, Aunty Jo, Ben, places in Townsville) is for the pictures only.

### 5.1 First open and setup

**First open (Pic 02).** Plenty Core's `FirstOpen`. Ping icon, "Plenty Find", then the promise: "See where your family is, get told when they arrive and leave, and look back over the day. Your location goes only to your household's own Plenty Connect server. No ads, no tracking, no account." Then **Start fresh** (main), **Bring in a backup**, **Join Plenty Connect** (outlined, with the full-colour Plenty Connect logo), and "Read the privacy policy".
- Start fresh with no server goes to **Not connected (Pic 08)**.
- Join Plenty Connect goes to the join screen (QR or link), then the steps.
- **Use Plenty Connect? (Pic 03)** replaces first open when another Plenty app on the phone has joined. "What Find syncs:" lists "Where you are, and your history · Places and their alerts · Who sees you, and pauses · Drives and safety alerts · Settings". Buttons: **Yes, use Plenty Connect** · **No, set it up another way**.

**Step 1 of 3 · Everyone can see you (Pic 04).**
- Title: "Everyone in Plenty Family can see you" (the household's name from the server).
- Text: "Find is a family app, so you start out sharing everything with everyone in your household. You can turn off anything, for anyone, in Settings."
- A card lists what they see: "Where you are, live · Where you've been today and before · Your drives, speed and drive reports · Your phone's battery".
- Below it, the first faces and "Sarah, Mum, Dad and 3 more".
- **Continue** (main). **Change this in Settings** (outlined) opens Settings › Sharing my location › Who can see me, and Back returns to step 2.

**Step 2 of 3 · Location (Pic 05).**
- Title: "Let Find use your location". Text: "Plenty Find needs your location all the time to share it with your family and to tell them when you arrive and leave."
- Three numbered lines: choose While using the app with Precise on; then Android's own page, **Allow all the time**; then allow notifications.
- Note: "Find uses Android's own location, never Google's. GPS stays off while you're still, so it uses little battery."
- **Allow location** · **Not now**. Not now carries on, and the strip in §5.6 then shows.

**Step 3 of 3 · Driving and safety (Pic 06).** Two switch cards, both on:
- "Notice drives · Records each drive with its speed, for you and the people you share with".
- "Crash detection · After a hard crash at speed, asks if you're OK, then tells your family where you are".
- Note: "Crash detection can miss a crash or mistake a bump for one. It doesn't call 000 for you."
- **Start using Find**.
- With no server, the crash card is shown off and greyed, with "Needs Plenty Connect".

**First person on the server (Pic 07).** Shown after the steps when the server has no map for the country the phone is in, and nobody has started one (`maps` feature, §12.2).
- Title: "You're the first in Plenty Family to use Find".
- Text: "Plenty Family is getting the map of Australia, the country you're in. It's stored on the server at home, so everyone's map comes from there, and it's kept up to date by itself." (the country is whatever the phone is in).
- A progress card: country, %, size and time left (real numbers from the server).
- Note: "You can start now. Until it's done, the map comes from OpenFreeMap. Anyone in another country gets their country the same way."
- **Start using Find**.
- If the server is already downloading that country (someone else started it), the same screen says "Plenty Family is getting the map of …" without "You're the first".

**Not connected to a server (Pic 08).**
- Title: "You're not connected to a server".
- Text: "Plenty Find is made for a household's Plenty Connect server. Without one, you're not connected to anyone else, and everything stays on this phone for your own records."
- "Still works": "Your location history and places", "Your drives and drive reports".
- "Off until you join a server": "Seeing family, and alerts to or from them", "Crash detection and the help button, because there's nobody to tell".
- **Join Plenty Connect** (main, one-colour logo) · **Use Find on this phone only**. Then steps 2 and 3 (no step 1).

### 5.2 The Map tab

**Map, as it opens (Pic 09).**
- Top bar: title is the group's name with ⏷ ("Family ⏷", opens Switch to, §5.2.5). Icons, in order: **Check in**, **Map style** (layers), ⋮, cog.
- Status line under the title: "● Live while you're watching · updated 4 sec ago". The dot is green while live; otherwise "Updated 3 min ago".
- The map fills the screen behind the bars. People are round pictures (or initials on their colour) with a white ring and a small label under them: speed while driving ("62 km/h"), or the place name ("Work"). "© OpenStreetMap" sits bottom left of the map.
- **Centre on me** is a round button on the map. **Check in** is the accent main action, above the panel on the right.

**The people panel (new Plenty Core piece `MapPanel`, §12.1).**
- It's under the map, above the bottom bar, with three stops:
  1. **Opening stop (Pic 09):** a handle ("⌃ Show all 10"), then **two people side by side, 3 rows, so 6 showing**.
  2. **Up (Pic 10):** "⌄ Show the map", the label "Family · 10 people", then everyone two by two, with **You** last.
  3. **Down (Pic 11):** no panel, a full-screen map and a small "⌃ People · 10" button over it.
- Each person is a card: picture or initials, the **name**, and **where** in one short line ("Driving", "At Work", "At School", "Walking", "Offline · 2 h"). Nothing else: no times, battery or speed.
- Someone offline is dimmed. Tap opens the person (§5.3).
- Order: people moving first, then by name. You're always last.
- The handle is a 48dp button, so tapping works the same as dragging, and TalkBack reads it as "Show all 10" / "Show the map". With Accessibility › No swiping, only taps change the stop.
- Find opens at the opening stop every time.
- With 6 or fewer people (counting You) there is no "Show all" stop: the handle only offers the full-screen map.

**Find isn't working properly (Pic 12).** See §5.6.

**Offline and no GPS (Pic 14).** See §5.6.

**Travelling to a country without maps (Pic 15).** A quick panel (at most two thirds of the screen, closed by ✕, Back or a tap outside).
- Title: "You're in Indonesia". Text: "Plenty Family doesn't have maps for Indonesia yet. The server at home downloads them, so it uses none of your data."
- A card: "Indonesia on the server · [size] GB · kept up to date by itself".
- A switch: "Also keep a copy on this phone · For when you're offline. [size] GB" (off).
- On mobile data, a note: "You're on mobile data. The copy waits for Wi-Fi unless you choose Download now."
- Buttons: **Download now** (outlined: gets the phone copy now, on data) · **Get Indonesia** (main: asks the server, and the phone copy waits for Wi-Fi if switched on).
- The same offer comes as a notification when Find isn't open (§5.9).

**Map, no server (Pic 16).**
- Title "Just you" (no ⏷), with "On this phone only" under it.
- Only your own pin. In place of the people panel:
  - a warning card, "Not connected to a server · Only you can see this. Family, alerts, crash detection and help are off." with **Join**;
  - a "Today" card ("3 places · 2 drives · 41 km") that opens your day.

**Switch to (Pic 17)**, from the title.
- A full-screen picker, ✕ to close.
- Group cards, each with its icon, name, a count line, the first faces and a radio: **Family** (the whole household, always there), then groups people made (Grandparents).
- A group for a while shows "⏱ Ends Sunday 20 December, 5:00 pm".
- **New group** · **Group for a while** (outlined).
- Note: "Groups only change who's on the map. Who can see you is set in Settings › Sharing my location."

**Group for a while (Pic 18).** A form with Save pinned at the bottom: Name, **Ends** (a date and time), "When it ends, the group closes by itself and sharing in it stops. Nothing to clean up.", and "Who's in it" as tick rows. **New group** is the same form without Ends.

**Show only my area (Pic 19)**, from ⋮ on the Map, the People tab's "You" card, or Settings.
- A quick panel: "Family sees a circle instead of your exact spot. Crash and help alerts still show where you really are."
- "How big": 1 km, 2 km (default), 5 km, 10 km. "For how long": 1 h, 3 h (default), 6 h, Until (a time).
- "Ends at 9:12 pm. Family sees "Showing an area" on your pin."
- **Show only my area**.
- The circle's centre is **not** your position: it's a random point within the circle's radius of you, fixed for the session, so the middle never gives you away.

**Check in (Pic 20).**
- A quick panel: the place you're at, or the street ("You're here · accurate to 8 m").
- Message chips: "I'm here", "On my way home", "Running late", "Pick me up" (editable in Settings › Check-ins and help).
- "Add a note (optional)", "Send to" (the current group), then **Check in**.

### 5.3 People, a person, history and drives

**People (Pic 21).**
- Title "People", icons ⋮ and cog, search bar "Search people", group chips ("Family", "Grandparents", "Weekend away").
- Label "Sharing with you": person cards with a picture, name, where, "Updated 4 sec ago" and battery (here there's room for detail; the Map panel stays short).
- "Not sharing right now": paused people, with "Paused sharing · back at 5:00 pm" and their last known place.
- "You": "Sharing with Family", **who looked** ("Sarah looked 3 min ago · Mum 1 h ago"), and **Pause**.
- Main action: **Invite** (accent, + icon).

**A person (Pic 22).**
- Top bar: back, the person's name, **History** icon, ⋮ (Show on map, Mute alerts for this person, Hide from my map). Status line "● Live · updated 4 sec ago".
- A small map, then three number cards: **Now** ("Driving", "Ross River Rd"), **Speed** ("62 km/h", "Top 81 today"), **Battery** ("41%", "Not charging").
- Tonal buttons: **Call** and **Message** hand off to Plenty Talk or the phone's default. **Directions** goes to Plenty Maps or Android's chooser.
- "Today · Monday 14 December": a timeline of places stayed and drives, with times.
- Links: "Other days" and "Drives and reports".
- Rows: "Tell me when Mum gets home" (switch) and "Tell me when Mum's battery is low" (15%).
- Opening a person's page starts **live mode** for them (§8.2).

**A day of history (Pic 23).** Title "Mum's day". Day chips (Today, Sun 13, Sat 12…) and a date picker icon. A map of the day's path and stops, then number cards: places, drives, travelled. Then the timeline. Your own day is the same screen ("Your day").

**Drives and weekly report (Pic 24).** Title "Mum's drives".
- A week card: "This week · 8 – 14 December", drives, km (and the change on last week), top km/h, then counts for Fast driving, Hard braking, Fast starts and Phone use.
- Drives are grouped by day. Each row has the times, from → to, km, minutes and top speed, with flags in the warning colour, or "Nothing flagged".
- ⋮ on your own drive: **I was a passenger** (takes the drive out of your reports), Delete drive (to the bin).

**A drive (Pic 25).** Title "Drive · 9:41 am", with a share icon (your own drives only) and ⋮.
- A map of the route, then "Mum · Home to Ross River Rd · Monday 14 December".
- Six cards: Distance, Time, Average, Top speed (warning colour when over the fast-driving setting), Hard braking, Fast starts.
- "Speed along the drive": a bar chart in the chart palette, bars above the fast-driving speed in the warning colour, with a spoken summary.
- "On this drive": each event with where and when.
- "Speeds come from the phone's GPS and can be a little off. Find doesn't know the speed limit."

**Invite (Pic 26).**
- "People on Plenty Family who don't use Find yet. Asking sends them a notice in Plenty Connect."
- Each person has **Ask**, or "Waiting".
- "Someone new": "Add someone to Plenty Family · Only an admin can. Opens Plenty Connect", and "Share for a while instead".

**Share for a while (Pic 27).** For someone outside the household.
- A form: "Who's it for (only you see this)", For how long (15 min, 1 h default, 3 h, 8 h, 24 h), Ends when I arrive at (a place, off), Show (My exact spot / My area).
- Then a card with a QR code and the link, **Stop sharing now** (red), and "Needs a public address for your server. Links show in Settings › Sharing my location until they end."
- Pinned: **Share the link** (the share sheet).
- Without a public address, the button is off and an ⓘ explains why.

### 5.4 Places

**Places (Pic 28).**
- Title "Places", ⋮ and cog, "Search places", chips All / Family's / Mine.
- At the top, a **suggestion** (worked out on the phone): "Save this place? You've spent weekdays near Lavarack Barracks. Save it as Work?" with **Not now** · **Save as Work**.
- Place cards: an icon by kind, the name, "Bohle Plains · 150 m around · Family's", who's there now, and alert chips ("Arrives · everyone", "Leaves · everyone", "Not by 8:45 am").
- Note: "Each phone watches these places itself, so arriving and leaving uses almost no battery."
- Main action: + **Add a place**.

**Add a place (Pic 29).** A form with **Save** pinned.
- A map with the pin in the middle and the circle ("Drag the map to move the pin").
- Name; kind chips Home, Work, School, Shops, Other.
- Size (50 m to 1 km, 150 m default), Whose place (Family's / one person), Address (search or drop a pin).
- "Tell me when": Anyone arrives, Anyone leaves, "Someone isn't here by" (a time and days, off).

### 5.5 Safety

**Crash · Are you OK? on their phone (Pic 30).** The styled screen once the phone has been unlocked since it started. Before the first unlock it's the shell's **plain screen** (Standard §6.8a): "Are you OK?", the seconds left, **I'm OK** and **Tell my family now**.
- Dark red ground, warning icon, "Are you OK?".
- "It looks like you've been in a crash. If you don't answer, Find tells Sarah, Mum and Dad where you are." (the names of who's told, or "your family" past three).
- A countdown ring ("52 seconds").
- **I'm OK** (big, main), **Tell my family now**, **Call 000** (opens the phone app with 000 ready; it never calls by itself).
- "The phone is ringing and vibrating so you notice."
- It rings through Do Not Disturb on the alarm stream, like Clock.

**Crash · alert on family phones (Pic 31).** Full screen over the lock screen (plain before first unlock).
- A map with the person's pin and "Stopped · 1 min ago", then "Possible crash".
- "Mum may have been in a crash".
- "At 9:58 am on Ross River Rd, Kirwan. She was going about 70 km/h and didn't answer her phone. Her location is live for the next hour."
- Battery and "Phone not moving".
- **Call Mum** (main), **Directions**, **Call 000**, **I'm on it** (tells the rest of the family you're dealing with it).
- If the person answers "I'm OK" after the alert went out, everyone gets "Mum says she's OK" and the alert closes.

**Get help (Pic 32)**, from Settings › Check-ins and help, the icon shortcut and ⋮ on the Map.
- "Hold the button for 3 seconds. Find sends your family an alert with where you are, and keeps your location live for an hour."
- A big round coral button, "Hold for help". The hold shows a filling ring and gives a buzz at the end.
- Rows: Sends to, Message ("I need help. Here's where I am."), "Also call 000 · Opens the phone app ready to call" (off).
- "For an emergency, call 000. Find tells your family. It doesn't reach emergency services for you."
- After sending: "Help sent to Sarah, Mum and Dad" with **I'm OK now** (sends "Liam is OK now").

### 5.6 Warning and status strips

These strips sit **across the top of every main screen** (Map, People, Places), under the top bar, worst first, one at a time. They use Plenty Core's `WarningCard` as a top strip (§12.1).

**Find isn't working properly (Pic 12).**
- Red border, warning icon. "Find isn't working properly", then the first missing thing and how many more ("Location all the time is off · 2 more"), then **Fix it**.
- The Map's status line becomes "● Your family can't see you right now" (in the warning colour) while location is missing.
- A notification of the same kind also goes out (§5.9).
- It checks, in this order:
  1. Location turned on
  2. Location all the time
  3. Precise location
  4. Battery optimisation off for Find
  5. Notifications allowed
  6. Find's sharing notice not blocked
- It checks again on every resume and every 15 minutes.

**Fix Find (Pic 13).**
- A red card: "Find isn't working properly · Until these are fixed, your family may not see where you are, and crash detection and alerts may not work."
- "3 things to fix": each with its icon, name and why, and **Fix** (opens the right Android page). Done ones show "✓ Done".
- "Each Fix button opens the right Android page. The warning stays on every screen until all of them are done."
- When the phone kills Find anyway (some brands), the battery guide (Plenty Core) is the last item.

**Offline (Pic 14, first strip).**
- "You're offline · Family sees where you were at 2:14 pm. Find keeps a record and sends it when you're back.", with **OK** (hides it until the state changes).
- The Map's status line: "● Offline · showing what Find knew at 2:14 pm".
- It shows after 60 seconds without the server, so a short blip doesn't trigger it.

**No GPS signal (Pic 14, second strip).**
- "No GPS signal · Your family sees your last known place. Find tries again by itself.", with **OK**.
- It shows when Find wants a fix (moving or watched) and has had none for 2 minutes.

**Not connected to a server (Pic 16)** is the same kind of card on the Map when there's no server (§5.8).

### 5.7 Notifications as they arrive (Pic 33)

Every notification uses the ping mark on coral. Titles are plain, one or two actions each:

| Kind (channel id) | Example | Actions |
|---|---|---|
| Find isn't working properly (`find_health`) | "Location all the time is off. Your family can't see you." | Fix it |
| Maps for a country (`find_maps`) | "You're in Indonesia · Get maps for Indonesia? The server at home downloads them." | Get maps · Not now |
| Sharing your location (`find_sharing`, ongoing, low importance) | "Sharing your location with Family · Live while Sarah is watching" (or "Find is quiet while you're still") | Pause sharing |
| Crash (`find_alerts`, high, full screen) | "Mum may have been in a crash · Ross River Rd, Kirwan, 9:58 am. She didn't answer." | Call Mum · Directions |
| Help (`find_alerts`) | "Liam needs help · Hold on Hervey Range Rd · location live for an hour" | Call Liam · Directions |
| Arrive / leave (`find_places`) | "Sarah got home · Arrived at Home" | — |
| Not here by (`find_places`) | "Grace isn't at School yet · Expected by 8:45 am. Last seen at Home, 8:20 am" | Call Grace · See map |
| Check-in (`find_checkins`) | "Mum checked in · "On my way home" · Woolworths Thuringowa" | Reply |
| Low battery (`find_battery`) | "Dad's phone is on 12% · Last seen at Home" | — |
| Phone went quiet (`find_quiet`) | "Nan's phone has gone quiet · No location for 2 hours. Last seen at the shops" | Call Nan |
| Weekly drives (`find_drives`) | "Your drives this week · 11 drives, 186 km. 2 times over 110 km/h" | See drives |
| Someone looked (`find_looked`, off by default) | "Sarah looked at where you are" | — |

### 5.8 No server: Find on this phone only

- Everything is recorded and kept on the phone: history, places, drives, drive reports, backups.
- Off, with their code kept and switched by one check (`has_people_to_tell`): live mode, alerts to or from others, crash detection, help, check-ins, groups, share links, who looked.
- In Settings their rows show greyed, each with an ⓘ: "Needs Plenty Connect: there's nobody to tell yet".
- Never call 000 or alert anyone in this mode.
- Maps come from OpenFreeMap, and phone copies of a country come straight from Protomaps' builds only if Declan agrees (§15). Until then the map needs a connection.
- Joining a server later sends everything already recorded, through normal sync, and switches the safety features on (crash detection on, as setup step 3 would have).

### 5.9 Widgets, tile and shortcuts (Pic 34)

- **Family widget** (resizable list): the group's people, picture, name and where. It updates on sync, never more than every 15 minutes in the background. Tap a person to open them.
- **Person widget** (small): one chosen person, with where and how long ago.
- **Check in widget** (small): opens Check in.
- **Quick Settings tile**: Pause sharing / Resume sharing.
- **Icon shortcuts**: Check in, Get help, Pause sharing.
- All follow Make it yours › Widget style.

### 5.10 Settings screens (Pic 35 to 47)

The rows and values are in §7. Every page uses Plenty Core's `SettingsPage`: back, the page's name, "Search settings", then the centred header card (the page's icon, white on coral).

---

## 6. New in this release

A new app: everything is new in 0.1.0. Approved on 14 December, all in 0.1.0:

1. Live map with people, places and the three-stop people panel (§5.2)
2. Live mode every 5 seconds while watched (§8.2)
3. Movement-based tracking with GPS off while still (§8.1)
4. Places with arrive, leave and "not here by" alerts, watched on the phone (§8.4)
5. Place suggestions worked out on the phone
6. Location history with the retention choices and Delete history (§7.6)
7. Drive detection, drives, the speed chart and drive reports (hard braking, fast starts, fast driving, phone use while moving), weekly summary, "I was a passenger" (§8.5)
8. Crash detection with Are you OK? and family alerts (§8.6)
9. Help button (§5.5)
10. Check-ins with saved messages
11. Groups, and groups for a while that end by themselves
12. Show only my area
13. Share for a while: a timed link for someone outside the household (needs §12.2)
14. Who can see me: everyone by default, changeable per person and per kind (§7.3)
15. Who looked at me (transparency, both ways)
16. Low battery and "phone went quiet" alerts
17. Find isn't working properly strip and Fix Find (§5.6)
18. Offline and no-GPS strips (§5.6)
19. Automatic country maps on the server, phone copies for offline (§8.7)
20. No-server mode (§5.8)
21. Widgets, the Quick Settings tile and shortcuts (§5.9)
22. Home Assistant presence through Plenty Connect (§12.2)

---

## 7. Settings

### 7.1 The main page (Pic 35)

Header card: the white ping mark on coral, "Find", "Who sees you, drives, safety, places and how Find syncs".

1. **Plenty Connect** (one-colour Plenty Connect logo) · **Other ways to sync** (sync)
2. **Your data** (data) · **Backups** (backup) · **Recycle bin** (bin)
3. Label **Find**:
   - Sharing my location (Find's share icon)
   - Driving and safety (car)
   - Location history (history)
   - Places and alerts (pin)
   - Maps (map)
   - Check-ins and help (check-in pin)
4. **Notifications** (bell)
5. **Permissions** (shield)
6. Label **Look and feel**: Make it yours (paintbrush) · Accessibility · Language and region (globe) · Format (ruler)
7. **Privacy and security** (lock)
8. (No Advanced)
9. Label **Help and About**: Help · Send feedback (outline speech bubble) · About · **Plenty Software** (its own logo, opens plentysoftware.org)

Keys below are under `find.` unless they're Plenty Core's shared ones. **P** = phone-only (never synced). Everything else syncs through settings copy.

### 7.2 Sharing my location (Pic 36)

Header: share icon, "Who sees you, how often and how much battery it uses".

| Row | Values · default | Key |
|---|---|---|
| Share my location | switch · on | `sharing.on` |
| Who can see me | opens §7.3 · "Everyone, everything" | — |
| Pause sharing | Off / for 1, 2, 4, 8 h / until a time · Off. Line: "For a time, or until a time" | `sharing.pause_until` |
| Show only my area | opens the panel (§5.2) · Off. Line: "A 2 km circle instead of the exact spot, for up to 6 hours". ⓘ | `sharing.area` |
| Share for a while | the list of live links, each with Stop · none | (records, §9) |
| *How often* | | |
| When someone's watching | Every 5 sec (fixed). ⓘ "Only while someone has you open. Stops 10 minutes after they close it." | — |
| When driving | Every 10, 15 or 30 sec · 15 sec | `rate.driving` |
| When walking | Every minute or 100 m / Every 2 min or 200 m / Every 5 min or 500 m · first | `rate.walking` |
| When still | "GPS off until you move" (fixed) | — |
| *Battery* | | |
| Slow down when the battery is low | Below 10, 15, 20, 30% / Never · 15% | `battery.slow_below` (P) |
| Share my battery level | switch · on | `sharing.battery` |
| Battery use this week | "3.1%", "Measured on this phone" (from Android's battery stats for the app; until a week has passed, "Shows here after a few days") | — |
| If Android keeps stopping Find | opens Plenty Core's battery guide | — |
| *Being open* | | |
| Show who looked at me | switch · on. Line: "And let others see when you look at them" | `looked.on` |

### 7.3 Who can see me (Pic 37, 38)

Header: people, "Everyone sees everything to start. Change it for anyone".

| Row | Values · default | Key |
|---|---|---|
| New people in Family see me | switch · on. Line: "Anyone who joins later starts with everything" | `visibility.new_people` |
| *Family*: one row per person | a summary ("Everything", "No drive reports", "Where I am only", "Nothing") › | — |

**One person (Pic 38):** their picture, name and "What Liam can see of you", then:

| Row | Values · default | Key (per person id) |
|---|---|---|
| Where I am | switch · on | `visibility.<id>.where` |
| Where I've been | switch · on | `visibility.<id>.history` |
| My drives and speed | switch · on | `visibility.<id>.drives` |
| My drive reports | switch · on. Line: "Hard braking, fast starts, phone use" | `visibility.<id>.reports` |
| My battery | switch · on | `visibility.<id>.battery` |
| Crash and help alerts | "Always" (fixed). ⓘ "In an emergency, anyone in your family may be the one who can help." | — |
| Stop sharing with Liam | red, behind a dialog ("Stop sharing with Liam? Liam won't see anything of yours in Find. You can share again any time." · **Stop sharing** red · Cancel) | sets all five off |

Turning off "Where I am" also turns off "Where I've been" (you can't see history without the present). The **server enforces** these (§12.2): a phone never receives what it isn't allowed to see.

### 7.4 Driving and safety (Pic 39)

Header: car, "Drives, speed, crash detection and drive reports".

| Row | Values · default | Key |
|---|---|---|
| *Drives* | | |
| Notice drives | switch · on. Line: "Starts when you're moving faster than 25 km/h" | `drives.on` |
| Show my speed on the map | switch · on | `drives.show_speed` |
| Keep drive details | Same as history / 30, 90, 365 days / Until I delete them · Same as history | `drives.keep` |
| Who sees my drives and reports | "Everyone" › opens §7.3. Line: "Change it for one person in Who can see me" | — |
| *Crash detection* | | |
| Crash detection | switch · on (off and greyed with no server). Line: "Only while driving faster than 30 km/h". ⓘ explains how it works and that it can miss or mistake | `crash.on` |
| Time to answer | 30, 60, 90 seconds · 60 | `crash.wait` |
| Who's told | Everyone who sees you / People I choose · first | `crash.tell` |
| Also offer to call 000 | switch · on | `crash.offer_000` |
| *Drive reports* | | |
| Fast driving | Over 100, 110, 120, 130 km/h / Off · 110 | `reports.fast` |
| Hard braking and fast starts | switch · on | `reports.harsh` |
| Phone in use while moving | switch · on. Line: "Only when the screen is unlocked while you're driving" | `reports.phone` |
| Weekly drive summary | switch · on | `reports.weekly` |

Note under the page: "Crash detection can miss a crash or mistake a bump for one. Everything is worked out on this phone."

### 7.5 Location history (Pic 40, 41)

Header: history, "How long Find keeps where you've been".

| Row | Values · default | Key |
|---|---|---|
| Keep location history | switch · on | `history.on` |
| Keep it for | 30, 60, 90, 365 days / a typed number (1 to 3650) / Until I delete it · 30 days. Line: "30, 60, 90 or 365 days, a number you type, or Until I delete it" | `history.keep_days` (0 = until deleted) |
| History kept | "28 days · 41 MB" | — |
| Export my history | opens Your data › Choose what to export with History ticked; "GPX, KML or CSV" | — |
| Delete history | red, opens the Delete history dialog | — |

**Delete history (Pic 41):**
- Plenty `Choice` dialog, "Delete history", with "How far back? It waits in the recycle bin for 30 days."
- Radios: Older than 6 months, 1 year (default), 2 years, 3 years, Before a date I pick (opens `DatePicker`), All of it.
- A card shows the exact date: "Everything before 14 December 2025".
- **Cancel** (outlined) · **Delete** (red text).
- Note: "Anything older than you keep is cleared by itself each night. Deleted history waits in the recycle bin for 30 days."

### 7.6 Places and alerts (Pic 42)

Header: pin, "When Find tells you someone arrived, left or needs a look".

| Row | Values · default | Key |
|---|---|---|
| *Arriving and leaving* | | |
| Arrive and leave alerts | switch · on | `alerts.places` |
| Wait before telling | 1, 2, 5 minutes · 2. Line: "Stops alerts when someone just drives past" | `alerts.dwell` |
| Quiet hours | Off / a from–to time · 10 pm – 6 am (crash and help always come through) | `alerts.quiet` (P) |
| *People* | | |
| Low battery alerts | Off / 10, 15, 20% · 15% | `alerts.low_battery` |
| Someone stopped sharing | switch · on | `alerts.stopped` |
| Someone's phone went quiet | Off / after 1, 2, 4, 8 hours · 2 hours. ⓘ | `alerts.quiet_after` |
| *Places* | | |
| Suggest places | switch · on. Line: "Find notices where you spend time and offers to save it. Worked out on this phone" | `places.suggest` |

Per-person alert choices (Tell me when Mum gets home, her battery) live on the person's page and sync as `alert` records (§9).

### 7.7 Maps (Pic 43)

Header: map, "Maps come from your server at home".

| Row | Values · default | Key |
|---|---|---|
| *On Plenty Family* | each country on the server: name, size, "updated 8 December", "you're here", "On this phone" when copied | — |
| Note | "A country is added when anyone in Plenty Family is there, and the server keeps it up to date. Only an admin can remove one, on the Plenty Connect web page." | — |
| *This phone* | | |
| Copies on this phone | tick list of the server's countries · none until the person asks | `maps.copies` (P) |
| Download copies only on Wi-Fi | switch · on | `maps.wifi_only` (P) |
| Ask before using mobile data | switch · on | `maps.ask_data` (P) |
| Map storage on this phone | "[size] GB" | — |
| *Map* | | |
| Map style | Dark with the theme / Always dark / Always light · first | `maps.style` |
| When the server can't be reached | Use OpenFreeMap / Show nothing · Use OpenFreeMap. ⓘ "OpenFreeMap is a free map service. It sees which part of the map you look at, not who you are." | `maps.fallback` |

### 7.8 Check-ins and help (Pic 44)

Header: check-in pin, "Check-ins, the help button and what family see in an emergency".

| Row | Values · default | Key |
|---|---|---|
| *Check-ins* | | |
| Check-in messages | a list editor · "I'm here", "On my way home", "Running late", "Pick me up" | `checkin.messages` |
| Ask someone to check in | switch · on. Line: "Lets family send you a request" | `checkin.requests` |
| *Get help* | | |
| Help button | switch · on (off with no server) | `help.on` |
| Hold for | 2, 3, 5 seconds · 3 | `help.hold` |
| Help goes to | Everyone who sees you / People I choose · first | `help.tell` |
| Live location after help | 30 min, 1 h, 2 h · 1 h | `help.live` |
| Press power 5 times | switch · off. Line: "Where your phone allows it". ⓘ (Android's own Emergency SOS can't be listened to by apps; this only works on phones that pass the power key to apps, and is shown only where it works) | `help.power` (P) |
| *In an emergency* | | |
| Emergency number | "000" (from the region; 112 and 911 elsewhere) | — |
| Medical notes for family | Off / a text · Off. Line: "Shown to your family with a help or crash alert". Not medical advice; plain text only | `help.notes` |

### 7.9 Plenty Connect (Pic 45)

Plenty Core's page. Header: the one-colour Plenty Connect logo.
- Status card: "Connected · Plenty Family · as Declan · This phone: Pixel 9a · Last sync: 4 sec ago · Live".
- **Sync now**.
- **Live updates** ("On" while the server has `live`; "Your Plenty Connect server needs an update" without it). ⓘ: "While Find is open or someone's watching".
- **Sync in the background** (Every 15 minutes default; Find's own location sending follows §8.1, not this).
- Local and Public addresses.
- **What this app sends** (all on): "Where I am and my history", "Places and alerts", "Who sees me and pauses", "Drives and safety alerts", "Settings".
- **Stays on this phone:** "Stays on this phone, never sent: this phone's battery settings, quiet hours, map copies, its location permissions and the battery guide's steps." (Pic 45 shows an earlier, shorter wording: use this one.) The test checks it against the P list in §7.
- **Disconnect this app**, **Leave the server** (red).
- Not joined: Plenty Core's not-joined page.

### 7.10 Notifications (Pic 46)

| Row | Values · default |
|---|---|
| Sharing your location | "Always on", ⓘ "Android needs this while Find shares your location" |
| Crash and help alerts | "Always on", ⓘ "So nobody misses an emergency" |
| Find isn't working properly | switch · on |
| Arrivals and leaving | switch · on |
| Check-ins | switch · on |
| Low battery | switch · on |
| Phone went quiet | switch · on |
| Maps for a new country | switch · on |
| Drive reports | switch · on |
| Someone looked at you | switch · off |
| Android's notification settings | › last |

### 7.11 Permissions (Pic 47)

Groups with lines:
- **"So Find works":**
  - Location all the time ("To share where you are with the screen off")
  - Precise location ("So arriving and leaving is right")
  - Notifications ("For alerts and the sharing notice")
  - Ignore battery optimisation ("So Android doesn't stop Find")
- **"For the extras":**
  - Contacts ("To call or message family from their page", optional; only if Talk isn't installed)
  - Phone: no permission is asked. Call 000 uses Android's dial screen, which needs none. Drop this row if nothing needs `CALL_PHONE`.

Each row shows **Allowed** / **Not allowed** with a tap to fix. The note: "Find never asks for your camera, microphone, photos or Google's activity recognition. Motion is read straight from the phone's sensors." Then **App permissions**.

### 7.12 The shared pages

- **Your data:**
  - Choose what to export / import, with ticks: Location history · Places and alerts · Drives · Check-ins · Who can see me · Settings · Plenty Connect details.
  - "Kind of file": Plenty Find backup (`.plentyfind`), GPX, KML, CSV (CSV and GPX for history and drives only).
  - Transfer between devices.
  - *Other apps and files:* Bring in places (GPX or KML waypoints), Bring in history (GPX, OwnTracks JSON).
  - *On this phone:* What's stored, Reset all settings.
- **Backups:** Plenty Core's page. Default daily, keep 7.
- **Recycle bin:** deleted places, history ranges, drives and groups.
- **Make it yours:**
  - *Widgets:* Add the Family widget, Add the Person widget, Add the Check in widget, Add the Quick Settings tile, Widget style, "Hold the Find icon for Check in, Get help and Pause sharing."
  - Then Theme, App colour, Accent, Same colours in every Plenty app, Style, Corners, Spacing, Names under the tabs.
- **Accessibility, Language and region, Format:** Plenty Core's. Format's units drive km or miles, and km/h or mph.
- **Privacy and security:**
  - App lock.
  - Hide from screenshots (on).
  - **Going online:** "Your Plenty Connect server" (needed, no switch) and "OpenFreeMap, for the map when your server can't be reached" (switch, on).
  - What leaves this phone: "Your location, history, drives and places go to your household's Plenty Connect server, encrypted on the way. The people you share with see them there. Nothing goes to Plenty Software or anyone else. When your server can't be reached, the map comes from OpenFreeMap, which sees the part of the map you're looking at, not who you are."
  - Our promise.
- **Help, Send feedback, About:** Plenty Core's. About credits "ideas from" Life360, OwnTracks, Traccar, Dawarich, OpenFamily, Grid and Starling, plus "© OpenStreetMap contributors", Protomaps, OpenFreeMap and MapLibre.

---

## 8. Rules the engine must keep

### 8.1 Tracking modes (battery)

| State | How it's found | What Find does |
|---|---|---|
| **Still** | No fix moved more than 50 m in 5 minutes | GPS off. Arms the **significant-motion sensor** (one-shot, wakes the CPU) and listens to the **passive** location provider (fixes other apps already asked for, free). Sends nothing new |
| **Walking** | Moving, speed under 25 km/h | Network + GPS fix every 60 s or 100 m (setting), accuracy 30 m or better kept |
| **Driving** | Speed 25 km/h or more for 30 s | GPS every 15 s (setting); drive recording on (§8.5); accelerometer on for crash detection (§8.6) |
| **Watched** | The server says someone has this person open (§8.2) | GPS every **5 s**, sent at once, until 10 minutes after the last watcher closes |
| **Low battery** | Below the setting (15%) and not charging | Walking and driving rates halved; watched every 15 s; crash detection still on above 10% |
| **Paused** | Pause sharing | Records for your own history only, sends nothing live; still answers crash and help |

- Back to still from driving: speed under 5 km/h for 4 minutes.
- Every fix is filtered: drop fixes worse than 100 m accuracy; drop jumps faster than 300 km/h; smooth with a simple Kalman filter (our own code).
- **Sending:** while moving, fixes are batched and sent every 60 s, or every 15 s while driving. Arrive, leave, help and crash are sent at once. Offline, they queue in `plenty-store` and go when back, oldest first (§5.6).
- Background tracking never loads map tiles.

### 8.2 Live mode

- Opening a person (their page, or their pin's card) sends `watch` for that person through the live channel (§12.2). The server tells that person's phone to go to Watched.
- The viewer's phone renews the watch every 60 s while the screen is open. The watched phone stops 10 minutes after the last renewal.
- The status line reads "● Live while you're watching · updated N sec ago". With no `live` feature on the server: "Updated 3 min ago", plus Plenty Connect's "Your Plenty Connect server needs an update" in Settings.
- The watched person's sharing notification says "Live while Sarah is watching" (transparency), and "Who looked" records the look (if on).

### 8.3 Visibility

- Everyone in the household sees everything by default. Per person and per kind, as §7.3.
- **The server filters.** A phone only receives records its person may see.
- Crash and help records go to everyone who would see the person by default, regardless of switches. With "People I choose", they go to those people only.
- **Show only my area:**
  - Others' phones get a circle (centre offset at random within the radius, fixed for the session) and "Showing an area" instead of positions.
  - History sent during it is stored on the server for the person themself only.
  - Crash and help still carry the real position.
  - It ends by itself at the chosen time.
- Groups never change visibility.

### 8.4 Places, alerts and suggestions

- Places are circles (50 m to 1 km).
- The phone checks each fix against its places, and uses Android's **proximity alerts** (`LocationManager.addProximityAlert`, no Google) as a wake-up near places while still.
- Arrive: inside for the wait time (2 min). Leave: outside by radius + 50 m for the wait time. No alert for a place someone was already in when Find started.
- **Not here by:** at the time on the chosen days, if the chosen person hasn't arrived since midnight, the **watchers' phones** alert, using the last known fix. If the person's phone is quiet, the alert says "Last seen …".
- **Phone went quiet:** worked out on each viewer's phone from the last update time. Not while the person has paused; that shows as paused.
- **Low battery:** sent once per dip below the threshold, reset after charging above it + 10%.
- **Suggestions:** a cluster of stays (within 150 m, 3+ days in 14, 2+ hours a day), not already a place. Kind is guessed only as Home (overnight) or Work (weekday daytime), else "Other". Shown at most once a day. "Not now" hides that spot for 30 days.

### 8.5 Drives and reports

- A drive starts at Driving and ends at Still. It's kept only if 1 km or more and 3 minutes or more.
- Points every 15 s, simplified (Douglas–Peucker, 10 m) when the drive ends.
- **Speed** comes from GPS fixes (m/s × 3.6), shown in whole km/h. Top speed is the highest 10-second average, not a single fix.
- **Fast driving:** over the setting (110 km/h) for 30 s or more. Each stretch is one event, with its time and street.
- **Hard braking:** speed drop of 15 km/h or more within 1 s, confirmed by the accelerometer (forward axis −0.4 g or more for 0.4 s).
- **Fast start:** gain of 13 km/h or more within 1 s, confirmed the same way (+0.35 g).
  - These are starting values. Tune them in tests with recorded drives (§14), and write the final ones in STATUS.
- **Phone in use while moving:** the screen unlocked (`USER_PRESENT`) and on while speed is over 15 km/h for 10 s or more, counted in minutes. Hands-free calls with the screen off don't count. Find can't tell a driver from a passenger, so **I was a passenger** on a drive removes it from reports (it's kept as a trip).
- **Weekly summary:** Sunday 6 pm local, for the week Monday to Sunday.
- Street names come from the map data on the server (reverse lookup, §12.2). Without one, the place name or "Near Home".

### 8.6 Crash detection

- Active only while **Driving** with a speed of 30 km/h or more at some point in the last 30 s, battery above 10%, joined, and `crash.on`.
- Accelerometer at 50 Hz through `ndk` sensors, only while driving.
- **All three must happen:**
  1. A jolt: the magnitude reaches **4 g or more** (starting value), with a sustained peak over 60 ms.
  2. Speed falls from 30 km/h or more to **under 5 km/h within 10 s** of the jolt (GPS).
  3. The phone then stays put (no fix moving more than 30 m) for 20 s.
- One detection per drive per 5 minutes.
- Then: the Are you OK? screen with the countdown (`crash.wait`), ringing on the alarm stream through Do Not Disturb, vibration, full-screen intent; the plain screen before first unlock.
- **I'm OK:** nothing is sent. The event is kept on the phone for the person to see ("Find thought you'd crashed at 9:58 am"), not shared.
- **Tell my family now**, or time out: send a `crash` record (§9) to everyone who should get it (§8.3). Switch to Watched for 1 hour.
- Family phones show the crash alert (Pic 31) as a full-screen notification on the alert channel.
- **Call 000:** `ACTION_DIAL` with `tel:000` (the region's number). Find never calls by itself.
- **Testing** is with recorded sensor traces (driving, potholes, speed bumps, dropping the phone in the car, a slammed door) played into the detector in unit tests. No false alarm may come from any non-crash trace. Real crashes can't be tested: say so in the README.
- The README, ⓘ and first-run words say plainly that it can miss a crash or mistake a bump for one.

### 8.7 Maps

The map engine is MapLibre (§11).
- **Sources, in order:**
  1. A country copy on this phone (`pmtiles://file://`).
  2. The household server's Protomaps file for that country (`pmtiles://https://<server>/maps/<country>.pmtiles`, signed like every call, range requests).
  3. OpenFreeMap (`https://tiles.openfreemap.org/`) if `maps.fallback` is on.
- The map style is our own dark, light and true-black styles (Plenty colours, white labels in dark).
- Fonts and sprites are bundled in the app, never fetched.
- The country comes from the phone's position (an offline boundaries crate, §11), checked once per Still → moving change, never more than every 10 minutes.
  - If the server lacks that country, offer it: the panel if Find is open, else the `find_maps` notification, at most once a day per country.
  - The server's response may be "already downloading": then show progress.
- **Phone copies:** on Wi-Fi unless the person chooses Download now. On mobile data with `maps.ask_data`, ask first. Downloads go through Plenty Core's long-job service with progress ("Getting Indonesia for this phone… 40%"), resumable.
- Keep a phone copy up to date when the server's copy changes, on Wi-Fi only.
- "© OpenStreetMap" is always shown on the map.

---

## 9. Data

### 9.1 What today's app keeps

New app: nothing to take over.

### 9.2 On the phone

`plenty-store`, one SQLite file. Records follow Standard §9.2 (unknown fields kept, `null` clears, missing leaves alone).

### 9.3 The collection `find`

Kinds:

| kind | id | Holds | Who reads it |
|---|---|---|---|
| `location` | `<personId>.now` | lat, lon, accuracy_m, speed_kmh, heading, battery_pct, charging, state (still, walking, driving, watched, paused, area), place_id, updated | People allowed `where` (server filters); `area` people get only the circle |
| `history` | `<personId>.h.<YYYY-MM-DD>.<n>` | an array of points [t, lat, lon, acc, speed] (batches under 1 MB, at most one per 15 minutes of the day), stays [place_id or lat/lon, from, to] | Allowed `history` |
| `drive` | `<personId>.d.<start ms>` | start, end, from, to, km, minutes, avg, top, points (simplified), events [{type, t, lat, lon, value}], passenger (bool) | Allowed `drives`; events only for `reports` |
| `place` | device-prefixed | name, kind, lat, lon, radius_m, owner (`household` or personId), alerts [{who, on: arrive or leave or notby, time, days}] | Household (follows the place's sharing) |
| `visibility` | `<personId>.vis` | default {where, history, drives, reports, battery}, per-person overrides, new_people | The owner; the **server** uses it to filter |
| `pause` | `<personId>.pause` | until, or null | Household |
| `area` | `<personId>.area` | radius_m, centre (offset), until | Household (instead of location) |
| `group` | device-prefixed | name, members, ends (or null), made_by | Members |
| `checkin` | device-prefixed | person, message, note, lat, lon, place_id, to (group), t | The group |
| `alertevent` | device-prefixed | type (crash, help, ok, arrived, left, notby, lowbattery, stopped), person, lat, lon, speed, t, live_until, handled_by | Everyone the type goes to (§8.3) |
| `look` | `<viewerId>.look.<personId>` | t (last look) | The looked-at person, and only when both have `looked.on` |
| `sharelink` | device-prefixed | label, expires, ends_at_place, show (spot or area), revoked | The owner (the server serves the page) |
| `maprequest` | device-prefixed | country code, asked_by, t | The server (starts a download) |

- **Never sent:** anything phone-only (P keys), raw accelerometer data, crash checks answered "I'm OK", map copies.
- **Retention:** each person's `history` and `drive` older than their Keep setting are cleared nightly on the server and the phone. Deleted ranges go to the bin (30 days), then are gone. Changing Keep to shorter asks once ("History older than 30 days will be cleared tonight.").
- **Backups** hold everything Choose what to export holds (history, drives, places, check-ins, visibility, settings).
- **Import and export:** our `.plentyfind` (a zip of JSON per kind, tag `PLENTYFIND1`), GPX (history and drives as tracks, places as waypoints), KML (same), CSV (history points, drives). Old exports always import into new versions. Imports only add what isn't there and say what they did ("Added 3 places and 41 days of history").
- **Settings file:** settings copy (`find-<personId>` in `settings`) minus P keys.

---

## 10. Inventory: the definition of done

**Screens:** Pic 02 to 47 as described in §5 and §7, plus the join screens, the plain crash screen, the Help sent screen, the Switch to and New group forms, and the shared Settings pages (§7.12).

**Settings:** every row in §7 with its key, default and P mark. Search finds every row.

**Features:** §6, items 1 to 22.

**Permissions:**
- `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION`, `ACCESS_BACKGROUND_LOCATION`
- `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_LOCATION`
- `POST_NOTIFICATIONS`
- `REQUEST_IGNORE_BATTERY_OPTIMIZATIONS`
- `USE_FULL_SCREEN_INTENT`
- `WAKE_LOCK`
- `RECEIVE_BOOT_COMPLETED`
- `INTERNET`, `ACCESS_NETWORK_STATE`
- `VIBRATE`
- `HIGH_SAMPLING_RATE_SENSORS` only if 50 Hz needs it on Android 12+ (it doesn't at 50 Hz; leave out unless testing shows otherwise)
- `READ_CONTACTS` optional

**Notification channels:** `find_sharing`, `find_alerts`, `find_health`, `find_places`, `find_checkins`, `find_battery`, `find_quiet`, `find_maps`, `find_drives`, `find_looked`.

**Widgets:** Family (list), Person, Check in. **Tile:** Pause sharing. **Shortcuts:** `checkin`, `help`, `pause`.

**Formats:** `.plentyfind`, GPX, KML, CSV in and out; OwnTracks JSON in.

**Shell services:** the location foreground service (type `location`), boot receiver (restart sharing), the alert ringing service (Clock's), the full-screen crash and help activity, proximity-alert receiver, the `USER_PRESENT` receiver (only registered while driving).

---

## 11. Crates (and the shell)

| Job | Crate or piece | Licence | Notes |
|---|---|---|---|
| Screens | Slint behind `plenty-ui` | GPL-3.0 (Slint's community licence) | as every app |
| Storage, sync, settings, backups | `plenty-store`, `plenty-sync`, `plenty-backup` | GPL-3.0 | Plenty Core |
| Dates and times, weekly summary | `jiff` | MIT/Apache-2.0 | family choice |
| Distance, point-in-circle, simplifying | `geo` (and `geo-types`) | MIT/Apache-2.0 | pure Rust |
| Kalman filter, drive and crash detectors | our own | — | in Plenty Core's location and motion pieces |
| Sensors (accelerometer, significant motion) | `ndk` | MIT/Apache-2.0 | through Android's C sensor API, no Java |
| Country from a position | `country-boundaries` (Rust port of the StreetComplete library), or our own from Natural Earth | check | **to confirm** in the outline: needs to work offline, small, accurate at borders |
| The map | **MapLibre Native** through `maplibre_native` (Rust bindings to the C++ engine) | BSD-2-Clause (engine); bindings MIT/Apache-2.0 | wraps C++. A **test first** (§13): drawing live into Slint's OpenGL view on the Pixel 9a. If it can't, MapLibre Android 11.8+ in the shell, behind the same Plenty Core `MapView` interface (needs Declan's yes, Standard §4.3, already listed "once Declan says yes") |
| PMTiles reading (phone copies, server serving and cutting extracts) | `pmtiles` | MIT/Apache-2.0 | the server cuts a country out of Protomaps' build with range requests (§12.2) |
| GPX, KML | `gpx`, `kml` (georust) | MIT/Apache-2.0 | |
| CSV, JSON, zip | `csv`, `serde_json`, `zip` | MIT/Apache-2.0 | family choices |
| HTTP, live channel | Plenty Core's network piece (`ureq` 3 + `rustls`) | MIT/Apache-2.0 | the live channel is server-sent events over it (§12.2) |
| QR codes (share links) | `rxing` | Apache-2.0 | Plenty Core |

**Shell (Java, Plenty Core's `plenty-shell`, Standard §4.3, all already on the allowed list):**
- `LocationManager` (GPS, network, passive providers; proximity alerts)
- the location foreground service
- boot receiver
- notifications and full-screen intents
- the ringing service and plain screen (from Clock)
- widgets, the tile and shortcuts
- `ACTION_DIAL`
- the battery-optimisation request
- `USER_PRESENT` and `SCREEN_ON` broadcasts (new to the list: "phone in use" needs them; Android only delivers them to registered receivers)
- MapLibre Android only if the Rust route fails

---

## 12. For Plenty Core and Plenty Connect

### 12.1 Plenty Core: pieces other apps share

1. **Location** (`plenty-location`, Rust, with the shell bridge):
   - fixes from GPS, network and passive
   - accuracy filtering and the Kalman smoother
   - the Still / Walking / Driving / Watched state machine (§8.1), with rates as parameters
   - proximity alerts
   - "open Android's location page"
   - the location foreground service with its notification text from the app
   - Users later: Maps, Weather's "My location", Plants' homes, Little Joey's walks.
2. **Motion** (`plenty-motion`, Rust through `ndk`): the significant-motion one-shot and the accelerometer at a chosen rate with a ring buffer; the crash detector and harsh-driving detector as tested functions. Health later.
3. **App health** (`AppHealth` + a top-strip form of `WarningCard`):
   - Each app declares what it needs (permissions, battery optimisation, location on, exact alarms, notification channels not blocked).
   - Plenty Core checks them on resume and every 15 minutes.
   - It shows the strip across every main screen ("<App> isn't working properly · <first> · N more · Fix it"), the Fix screen (from `NeedsYou`), and the `<app>_health` notification.
   - Clock's "alarms might not ring" card becomes this. Other apps adopt it as they're built.
4. **Connection strips:** "You're offline" and "No GPS signal" as the same top strip, with the app's own words.
5. **Map view** (`MapView` in `plenty-ui`):
   - MapLibre, with our three styles
   - the source order in §8.7, with the OpenFreeMap fallback switch
   - overlays: person pins (picture or initials, ring, label), circles, routes, a dashed route
   - Centre on me
   - the © OpenStreetMap credit
   - a spoken summary for TalkBack ("Map. Mum, driving, 62 km/h, 2 km north")
   - Weather (radar), Plants and later Little Joey use it. **Plenty Maps keeps CoMaps.**
6. **Map panel** (`MapPanel` in `plenty-ui`, new, because Plenty Core has no pull-up sheets):
   - a map above and a list below, with three stops (opening, up, down, §5.2)
   - drag or tap the handle; honours No swiping and Less motion
   - The list is a two-column card grid (`PeopleGrid`).
7. **Country maps on the phone:** download, resume, keep updated on Wi-Fi, storage size, for any app using `MapView`.
8. **Live channel client** in `plenty-sync`:
   - Holds the server-sent events stream while the app is open, or while the app's foreground service runs.
   - Receives "changed: <collection>" and "watch: <personId>, until" messages.
   - Reconnects with back-off. Little Joey uses it too.
9. **Alert screens:** Clock's ringing service and plain screen, used for crash and help, with the full-screen styled screen after first unlock.
10. **Chart:** a bar chart with a highlight colour above a line, and a spoken summary. If Weather's chart is already in Plenty Core, extend it.
11. **Icons** added to the set:
    - checkin, layers, car, crash, sos, speed, cloudoff, timer, group, eye, history, share, motion, directions, target, qr, download, pause, the ping mark
    - all 24 × 24 SVGs in `Designs/Icons/`; a few may already exist under other names: use the existing ones.

### 12.2 Plenty Connect (one update)

1. **Collection `find`** (in `server/src/store.rs`) with the kinds in §9.3. App entry `find` in `server/src/apps.rs`, app id `org.plentysoftware.find`.
   - **Filtering per reader** (new, needed for Find's visibility): the server applies each person's `visibility` record before sending `location`, `history`, `drive` (and its events) or `battery` fields to another person.
   - It sends the `area` circle in place of `location` while an area is on, and always delivers `alertevent` crash and help as §8.3.
   - Black-box tests for every combination.
2. **`live` feature** (shared with Little Joey):
   - A signed server-sent events stream `GET /v1/live` per device, sending "changed" for collections the person may read.
   - `POST /v1/live/watch {person}` from a viewer → "watch" to that person's devices, with `until` = now + 10 min. Renewed by the viewer.
   - `alertevent` crash and help pushed at once to everyone they go to.
   - Heartbeat every 60 s, under 1 KB per minute idle.
   - Feature name `live`.
3. **`maps` feature (changed from 1.1.0):**
   - Countries are added on request by **any joined person** (`maprequest`, or `POST /v1/maps/country {code}`).
   - The server cuts the country out of the newest Protomaps daily build (`pmtiles` with range requests, by the country's boundary bounding box). It stores `<code>.pmtiles` and serves it with range requests to joined phones only, signed like the API.
   - It **keeps every country up to date by itself** (weekly by default; admins can choose the day on the web page). Updates are replaced in one swap, the old file kept until the new one is checked.
   - Only admins remove a country (web page).
   - `GET /v1/maps` lists countries with size, updated date and status (downloading with %, ready).
   - The first person's screen (Pic 07) uses this list.
   - Disk space: show the total on the web page, and refuse a new country with `full` and plain words if the server's disk is too low (keep 10 GB free).
   - Feature names `maps` (countries, serving) and `maps-copy` (whole-file download for phone copies, resumable).
   - Reverse lookup for street and suburb names from the server's map data, `GET /v1/maps/where?lat&lon` (feature `maps-where`). If it's too big a job for this update, apps fall back to place names, and it goes on the held list.
4. **Share-for-a-while links (`sharelink` feature):**
   - Needs the server's public address.
   - `GET /s/<token>`: a plain public page (no login), with the person's first name, a map (OpenFreeMap tiles in the browser, or the server's own), their live position or area, "Updated N sec ago", and when the link ends.
   - Nothing else about them. No cookies, a strict CSP.
   - Expired or revoked shows "This link has ended".
   - Tokens are 128-bit random, rate-limited.
5. **Person photos** (if not already there): a small picture per person on the server, shown on the web page and synced to household phones, for every app's people (Find, Calendar, Little Joey). Without it, initials on a colour.
6. **Home Assistant:**
   - home or away per person, only for people an admin ticks;
   - events `plenty_find_arrived`, `plenty_find_left` (place name), `plenty_find_help` and `plenty_find_crash` (only if the admin ticks them).
7. **Web page:**
   - Maps (countries, size, updated, status, Remove for admins, update day).
   - Find (people's last known places for admins or as shared, live links with Stop).
   - Each person's own history download.
8. **Nightly clean-up** of `history` and `drive` per person's Keep setting, into Recently deleted for 30 days.
9. **Tests** in the black-box suite for all of the above, old apps unaffected (Standard §9.7).

### 12.3 Listings and the Standard

- **Listings:** an `apps.py` entry (website page, F-Droid listing, README row) at 0.1.0.
- **Privacy pages** (README, SECURITY.md, apps.plentysoftware.org/privacy/, plentysoftware.org/privacy/), in the same release, must say:
  - the household server receives location, history and drives;
  - OpenFreeMap is the only outside address (fallback, map tiles only);
  - Protomaps' build server is reached by **the server**, not the phone.
- **Standard changes to suggest:**
  - §3 row for Find: bars Map / People / Places (unchanged).
  - §4.3 add `USER_PRESENT`/`SCREEN_ON` receivers to the shell list.
  - §5 add the top strip (App health, offline) and `MapPanel` as family patterns.
  - §8.8 add `find_health` as the pattern for "<App> isn't working properly".

---

## 13. Order of work

1. **Outline for Declan** (Standard §19.1, new-app starter §4): the screen list, the Plenty Core pieces, the Plenty Connect update, the crates (and the one wrapping C++), the map test, time and effort, the open questions. Wait for go.
2. **Map test** before anything depends on it: `maplibre_native` drawing into Slint on the Pixel 9a (pan, zoom, 60 fps target, memory). Report the result. If it fails, ask Declan's yes for MapLibre Android in the shell.
3. **Plenty Core** (one release, each piece tested): location, motion, app health and the top strips, map view, map panel and people grid, country copies, live client, chart, icons. Apps already on Plenty Core raise their pin. Clock moves its warning card to App health.
4. **Plenty Connect** (one update): §12.2, items 1 to 9, with black-box tests, released before Find. Give Declan the exact update steps (copy the data folder first, keep the previous image tag).
5. **Plenty Find** in Rust from Plenty Core's template:
   - first open and setup
   - Map, People, Places
   - person, history, drives
   - safety
   - Settings
   - widgets and the tile
   - import and export
6. **Checks** (§14), then **release 0.1.0 (beta)**: GitHub, the F-Droid repo, README, the website, screenshots, the card, STATUS, `Inbox-log.md`. Move `2-New-Apps/Find/` to `4-Apps/Find/`.

---

## 14. Checks

- **Unit tests:**
  - the tracking state machine, with recorded fix sequences
  - the Kalman filter and the jump filter
  - drive start and end
  - fast driving, hard braking, fast starts and phone use, with recorded drives
  - **crash detector**: every non-crash trace gives no detection; synthetic crash traces do
  - places: arrive, leave, dwell, not-here-by, suggestions
  - visibility filtering (phone side)
  - area offset stays within the radius
  - retention clean-up
  - every import and export format both ways
  - settings keys and the P list against the Stays on this phone card
- **Server black-box tests:** filtering per reader, live watch and expiry, alert delivery, maps requests, updates and removal, share links ending, clean-up.
- **The screens check:** all six variants. Read every screenshot (first release).
- **Accessibility:** labels, roles, 48dp; TalkBack on the Pixel 9a for the map's spoken summary, the panel's handle, the crash screen and Fix Find.
- **Household check:** two debug phones on a test server:
  - see each other, live within 10 s of opening
  - arrive and leave alerts
  - a hidden kind stays hidden
  - crash and help reach the other phone (triggered by a test-only debug action, never in release)
  - offline queue catches up
- **Battery test:** a full day of normal use on the Pixel 9a with sharing on, measured on the phone. **Target: Find uses under 5% of the battery in 24 hours** (Life360 says to expect about 10% less battery life). Report the figure in STATUS and the release note.
- **On the Pixel 9a:** `.debug` builds only. Put back location permission and battery settings afterwards. Leave Stay awake on.
- **No-server mode:** crash detection, help, alerts and live are all off. Nothing is sent. No 000 is dialled.

---

## 15. Still open (with recommendations)

1. **The map route:** MapLibre from Rust, or MapLibre Android in the shell. Decided by the test in §13.2; the shell route needs Declan's yes.
2. **Country boundaries crate:** `country-boundaries` or our own from Natural Earth. **Recommend** the crate if it's maintained and under 2 MB.
3. **Phone copies with no server:** should Find on its own be able to download a country straight from Protomaps' build? **Recommend no** for 0.1.0 (a new outside address). No-server mode uses OpenFreeMap online only.
4. **Street names** (`maps-where`): in this Plenty Connect update, or held? **Recommend in**, if it fits. Otherwise place names only.
5. **Size of a country:** measure Australia's extract and put real sizes on Pic 07, 15 and 43 (they show [SIZE]).
6. **Person photos** on Plenty Connect: in this update, or initials only for now? **Recommend in**: Find, Calendar and Little Joey all show people.
7. **Press power 5 times:** keep only where the phone passes the key to apps; otherwise hide the row. **Recommend** hiding it unless a test on the Pixel 9a shows it works.

---

## 16. Pictures and where the files go

| Pic | Shows |
|---|---|
| 01 | Logo: Ping (approved), two other takes, on a home screen, themed icon, colours |
| 02 | First open |
| 03 | Use Plenty Connect? |
| 04 | Step 1 of 3 · everyone can see you |
| 05 | Step 2 of 3 · location |
| 06 | Step 3 of 3 · driving and safety |
| 07 | First person on the server · getting the maps |
| 08 | No server: Start fresh leads here |
| 09 | Map · opens like this (6 people) |
| 10 | Map · list pulled up |
| 11 | Map · pulled down, full screen |
| 12 | Map · Find isn't working properly |
| 13 | Fix Find (from the warning) |
| 14 | Map · offline and no GPS |
| 15 | Travelling · maps for another country |
| 16 | Map · no server |
| 17 | Switch to (from the title) |
| 18 | Group for a while |
| 19 | Show only my area |
| 20 | Check in (quick panel) |
| 21 | People |
| 22 | A person |
| 23 | A day of history |
| 24 | Drives and weekly report |
| 25 | A drive |
| 26 | Invite |
| 27 | Share for a while (link) |
| 28 | Places |
| 29 | Add a place |
| 30 | Crash · Are you OK? (their phone) |
| 31 | Crash · alert on family phones |
| 32 | Get help |
| 33 | Notifications as they arrive |
| 34 | Widgets, tile and shortcuts |
| 35 | Settings |
| 36 | Settings · Sharing my location |
| 37 | Settings · Who can see me |
| 38 | Settings · Who can see me · one person |
| 39 | Settings · Driving and safety |
| 40 | Settings · Location history |
| 41 | Settings · Delete history |
| 42 | Settings · Places and alerts |
| 43 | Settings · Maps |
| 44 | Settings · Check-ins and help |
| 45 | Settings · Plenty Connect |
| 46 | Settings · Notifications |
| 47 | Settings · Permissions |

**Where each file goes** (`/srv/plenty-inbox/`):

| File | Folder |
|---|---|
| `20261214 Plenty Find design handover 2.0.0.md` | `2-New-Apps/Find/Handovers/` (move `20261214 Plenty Find handover 1.1.0.md` to `9-Old/`) |
| `20261214 Plenty Find 01 Logo.png` … `47 Settings - Permissions.png` | `2-New-Apps/Find/Designs/` |
| `Plenty Find.svg`, `Plenty Find.png` (512 × 512), `Plenty Find themed.svg` | `2-New-Apps/Find/Designs/` |
| `Icons/*.svg` (24 × 24) | `2-New-Apps/Find/Designs/Icons/` |

The live design canvas is "Plenty Find designs 2.0" in Declan's artifacts. Claude Code can't open it: the pictures are the record.
