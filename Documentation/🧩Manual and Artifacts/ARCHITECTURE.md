# Architecture — DATA.NTP

← [Wiki home](../README.md)

One file, `SRC/CLOCK.NTP.json`: a single `OcaBin` keyed `CLOCK:NTP` ("Network Time Protocol (NTP) bare metal clock — stratum 1/2 time server and client discipline") with two `OcaBlock`s:

- **Identity** — `identity`, `purpose` (`_Label`, AES70 `OcaStringSensor`) and its binding.
- **Servers** — the server table such a clock would show.

Read it directly. Check: `python3 -m json.tool SRC/CLOCK.NTP.json > /dev/null`.

## The reader (since the 2026-10-30 audit)

`build.rs` is one call, `apkaudio_ocabin::build::compile_manifests()`; `src/lib.rs` names only the tree
(`TREE`: target `NTP`, placeholder `{node}`) and calls the shared reader `apkaudio-ocabin`, which lives in
DATA.ESP32 (`SRC/ocabin`) — see DATA.ESP32's ARCHITECTURE.md "The shared reader". This crate takes it by
`git = "https://github.com/LikeDotAudio/APK.plugin.modules.ESP32", tag = "esp32-v2.5.0"` (DATA.ESP32's release
tag); the contracts come from APK.plugin.SDK `tag = "sdk-v2.5"`, the tag that ocabin builds on. In the monorepo a
locally generated, git-excluded `SRC/.cargo/config.toml` patches both to the local checkout, so `cargo test`
here builds the reader and contracts being edited. The root is built from the contract
(`topics::baremetal("NTP", [])` + `/{node}`) and every topic is checked with `topics::parse`. Each manifest
carries `schema_version: 1` and `phase` (`live` here, `implemented_by` the OS NTP clock tab
`POD.THIN/OS/Clock/ntp/mount-ntp-clock.js`, which loads this file over OsApi `/api/os/file`; the
`NTP/{node}` topic itself has no publisher yet). The layout check
(one JSON per folder, named after it; no stray files) replaced the hand-kept count.
