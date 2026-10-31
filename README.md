# DATA.NTP

**Wiki:** [Documentation/README.md](Documentation/README.md) — principles, architecture, delivery.

The NTP clock description — one AES70-shaped frame for a bare-metal NTP clock (stratum 1/2 server and client discipline).

| | |
|---|---|
| **Recipe** | none — data, not a container: other stacks read it or copy it in |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.audio.Docker.PLUGIN.clock.NTP.git) |
| **Manifest** | `SRC/CLOCK.NTP.json` — one `OcaBin` with two blocks, `Identity` and `Servers` — one file, read by its own crate `apkaudio-data-ntp` (`SRC/Cargo.toml`, `SRC/build.rs`, `SRC/src/`) — its own workspace, so not a `DISCOVERY.Engine` member and in no image |
| **Used by** | only its reader crate (`cd SRC && cargo test` — compiles the file in, checks it is one `OcaBin` named after its file with its topic under `APK.audio/System/BareMetal/NTP/{node}`, and that every topic it declares parses as the contract's `bareMetal` family for target `NTP` through `apkaudio_contracts::topics`; `cargo run` prints `path  topic  interface`). No runtime consumer yet: the OS NTP clock tab (`POD.THIN/OS/Clock/ntp/mount-ntp-clock.js`) draws its own data and does not load this file |

Was `APK:BareMetal/PLUGINS/PLUGIN:clock:NTP`.

## Check

```bash
python3 -m json.tool SRC/CLOCK.NTP.json > /dev/null    # parses, 2026-10-30
(cd SRC && cargo test)    # the reader: read and checked, 2026-10-30
```

## Philosophy

- **Data, not a container.** One file and its reader crate, no `Docker/`.
- **Describe before you build.** The clock is declared (its identity and the server table it would show) ahead of any engine that serves it (`SRC/CLOCK.NTP.json`). The reader exists (`apkaudio-data-ntp`, above) and holds the file to its shape and to the contract's `NTP` BareMetal target; what does not exist yet is a runtime consumer, so the doctrine's "write the reader first" is only half kept.

Plans for this repo live in the house roadmap, `Documentation/🛣Roadmap/roadmap.htm` in APK.audio.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 1/1 since 2026-10-30 12:51 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->
