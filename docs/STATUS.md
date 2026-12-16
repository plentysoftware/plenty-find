# Plenty Find: status

## Where it's at (17 Dec 2026, part A)
- Branch `rust`: the outline (`docs/outlines/20261217 Plenty Find Rust outline 1.0.0.md`), the handover 2.0.0 and the 47 pictures.
- Next: the engine (`crates/find`) with tests.

## Decisions made for Declan
- 17 Dec: the map test (handover §13.2) isn't run: Q59 and Refuel's build chose MapLibre Android in the shell (`android-map`).
- 17 Dec: the Kalman filter, tracking machine and crash and harsh-driving detectors start in Find's engine and move to Plenty Core when a second app uses them.
- 17 Dec: our own small geometry (haversine, circles, Douglas–Peucker) and GPX and KML code instead of `geo`, `gpx` and `kml`.
- 17 Dec: watching (live mode) is Find's own endpoint on Plenty Connect 0.32.0's live channel (`POST /api/v1/live`).
- From the card: country maps on the server don't count to storage; no-server mode uses OpenFreeMap only; person photos on Plenty Connect; "press power 5 times" only if the Pixel test shows it works.

## Held (each with the suggestion being built)
- Street names (`maps-where`): held; place names and "Near Home" meanwhile.

## Open questions
1. Country from a position: `country-boundaries` if under 2 MB, else the server answers.
2. The server reaches Protomaps' build server (a new outside address for the server).
