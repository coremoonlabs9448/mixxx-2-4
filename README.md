<h1 align="center">Mixxx 2 4 - Open Source DJ Mixing Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-4c9a2a?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><i>Mixxx 2 4 - DJ software, harmonic mixing, library management, Windows installer</i></p>

<p align="center"><img src="./assets/cover.png" alt="Mixxx 2 4 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install Wizard for Windows</h2>

<p align="center">
  <a href="https://coremoonlabs9448.github.io/mixxx-2-4/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a key shift control to the decks that transposes the detected musical key by semitones without altering playback tempo.
* Fixed a crash on startup when the library database contained analysis entries for files on disconnected drives.
* Improved waveform rendering performance for long tracks by caching beat markers across zoom levels.
* Removed the legacy Shoutcast metadata option from the live broadcasting preferences.
* Updated the bundled audio codec libraries to their current stable releases for FLAC and Opus handling.
​
## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2.4.3 | 2025-11-18 | Key shift control, waveform caching, library crash fix |
| 2.4.2 | 2025-08-27 | Opus decoding fixes, controller mapping updates, analysis speed |
| 2.4.1 | 2025-05-14 | Playlist export fixes, MIDI clock sync, skin scaling |
| 2.4.0 | 2025-02-04 | Harmonic key detection, redesigned library browser, effects rewrite |
| 2.3.6 | 2024-10-22 | Critical hotcue save fix, Windows audio driver update |
​
## Core features

* Play and beatmatch two or more decks with tempo and pitch control, sync, and configurable crossfader curves.
* Analyze tracks for BPM and musical key, then filter and sort the library by key, tempo, or genre.
* Manage playlists, crates, and smart playlists backed by a local SQLite library database.
* Apply per-deck effects such as reverb, echo, flanger, and bitcrusher, with chainable effect units.
* Map MIDI and HID controllers through built-in presets or the learning wizard for custom hardware.
* Broadcast audio over Shoutcast or Icecast and record sets directly to WAV, FLAC, or MP3.
* Switch between multiple skins and adjust interface scaling for different screen sizes.
​
## Migration from previous versions

Mixxx 2.4 changes the library database schema to store key detection results and beat grid revisions, and it relocates the effects configuration into a new settings file. Stored playlists and crates carry over automatically, but controller mappings edited under 2.3 need to be re-exported because the mapping format gained new profile fields.

Before upgrading on Windows, export your library and playlists from the File menu and copy the settings folder under `%LOCALAPPDATA%\Mixxx` to a backup location. Run the 2.4 installer over the existing installation, then launch Mixxx once so it can migrate the database, and re-import any controller mappings you customized.

## FAQ

### Can Mixxx 2.4 read my existing rekordbox or Serato library?

The library importer reads collection exports and cue data from common DJ formats, and imported tracks keep their playlists and hotcues.

### Does key detection happen during analysis or on playback?

Key detection runs as part of the library analysis pass alongside BPM detection, and results are stored per track so they survive restarts.

### Which audio backends does the Windows build support?

The Windows installer ships with WASAPI and WDM-KS outputs, plus ASIO when a driver is installed for the audio interface.

### Can I use Mixxx 2.4 without a controller?

Yes. Decks, effects, and recording all work from the keyboard and mouse with the default mapping, and a controller can be added later.

## Notes

Windows is a trademark of Microsoft Corporation. Mixxx is developed by an independent community of contributors and is not affiliated with Microsoft or with any hardware vendor whose controllers appear in the mapping list.

<!-- m:e20bf4acde -->
