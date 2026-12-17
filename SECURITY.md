# Security and privacy

Plenty Find is built on one rule: **your data is yours.** This page says exactly what that means, so you (or anyone)
can check it against the code.

## What it promises

- **No ads, no analytics, no tracking, no crash reporting, no account.** The app contains no advertising or
  analytics libraries and never talks to Plenty Software or anyone else on its own.
- **Your data stays on the phone**, in the app's private storage, which other apps can't read, until it goes
  to your own server as below.
- **No accidental cloud copies.** Android's cloud backup is switched off for the app (`allowBackup="false"`),
  so nothing ends up in Google's cloud. You move data yourself with *Your data*, or through your own Plenty
  Connect server.
- **Only to your own server.** Your location, history, drives and places go only to your household's own
  Plenty Connect server, and each person chooses who in the household sees what. Find never sends them phone to
  phone or anywhere else.
- **Maps without telling anyone who you are.** Maps come from your server at home (a country's map, which the
  server gets from Protomaps' build server, build.protomaps.com: the server reaches it, never your phone), or,
  when the server has no map there yet, from OpenFreeMap (tiles.openfreemap.org), which sees which part of the map
  you look at, not who you are; turn OpenFreeMap off in Settings › Maps. The country you're in is worked out on
  the phone.
- **Call and Message** open your phone's own dial and messages screens; Find never calls or sends by itself.
- **Encrypted when it leaves.** To your own Plenty Connect server: every request is signed with a key made in the
  phone's hardware keystore (it can't be copied out), and the content is encrypted (P-256 key agreement,
  HKDF-SHA256, AES-256-GCM) to the server's key, which the phone checks against the fingerprint in the QR code.
- **No plain http on the internet.** http:// is only used for addresses on your own network (192.168..., 10...,
  .local, Tailscale); anything going out to the internet must be https.
- **App lock**: fingerprint, PIN or pattern (Settings › Privacy and security). PINs and patterns are stored as a
  salted PBKDF2-SHA256 hash, not the PIN itself.
- **Hide from screenshots**: keeps the app out of screenshots, screen recordings and the recent-apps preview.
- **Only the permissions it needs**, each explained when it's asked for: location, also in the background (sharing where you are, as you choose), activity recognition (drives),
  notifications and a full-screen alert (crash detection and alerts), and, only for the features that use them,
  the camera, the microphone, contacts and calling; fingerprint or face for App lock.
- **Settings files never hold secrets**: saving your settings to a file leaves out PINs, keys, tokens, passwords
  and server addresses.

## What it can't protect against

- Someone who has your unlocked phone, or a phone that's rooted or has malware with full access.
- What happens to data after you send it somewhere yourself (a file you share, an account you add).
- A share-for-a-while link shows your first name and where you are to whoever has it, until it ends.
- Crash detection can miss a crash or mistake a bump for one, and never calls emergency services by itself.
- Your Plenty Connect server can read where everyone has been (that's how it passes it on). It's encrypted on
  the server's disk, so a copied disk or backup can't be read without its key. See plenty-connect's SECURITY.md.

## Reporting a problem

Found a way to get at someone's data, or anything else that weakens the promises above? Please tell us privately
first: open a [security advisory](https://github.com/plentysoftware/plenty-find/security/advisories/new) on this repo
(only the maintainers can see it). Say what you found and how to repeat it. You'll get an answer within a week,
and credit in the release notes if you'd like it.

Please don't open a public issue for security problems until they're fixed.
