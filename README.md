# Plenty Find

A family location app in the Plenty Apps family: see where your family is, get told when they arrive and leave, and look back over the day. Your location goes only to your household's own Plenty Connect server. No ads, no tracking, no account.

In development (0.1.0). Built in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core). Licence: GPL-3.0.

Ideas from Life360, OwnTracks, Traccar, Dawarich, OpenFamily, Grid and Starling (ideas only, no code). Maps © OpenStreetMap contributors, through Protomaps, OpenFreeMap and MapLibre.

## Privacy

- Your location, history, drives and places go only to your household's own Plenty Connect server, and each person
  chooses who in the household sees what. The server sends no one anything they may not see.
- Maps come from your server at home (a country's map, which the server gets from Protomaps' build server,
  `build.protomaps.com`: the server reaches it, never your phone), or, when the server has no map there yet, from
  OpenFreeMap (`tiles.openfreemap.org`), which sees which part of the map you look at, not who you are. Turn
  OpenFreeMap off in Settings › Maps.
- The country you're in is worked out on the phone (the `country-boundaries` data, © OpenStreetMap contributors).
- A share-for-a-while link shows your first name and where you are to whoever has it, until it ends.
- Crash detection can miss a crash or mistake a bump for one. It never calls emergency services by itself.
- Call and Message open your phone's own dial and messages screens; Find never calls or sends by itself.
