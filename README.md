# DATA.NTP

**Read:** [Manual](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/MANUAL.md) · [Contracts](Documentation/%F0%9F%A4%9DStandards%20and%20Protocols/CONTRACTS.md) · [Character](Documentation/%F0%9F%8F%9BPhilosophy/CHARACTER.md) · [Ideas](Documentation/%F0%9F%92%A1Notes%20and%20Ideas/DEVELOPMENT-IDEAS.md)

**Wiki:** [Documentation/README.md](Documentation/README.md) — principles, architecture, delivery.

The NTP clock description — one AES70-shaped frame for a bare-metal NTP clock (stratum 1/2 server and client discipline).

| | |
|---|---|
| **Recipe** | none — data, not a container: other stacks read it or copy it in |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.audio.Docker.PLUGIN.clock.NTP.git) |
| **Manifest** | `SRC/CLOCK.NTP.json` — one `OcaBin` with two blocks, `Identity` and `Servers` — one file, read by its own crate `apkaudio-data-ntp` (`SRC/Cargo.toml`, `SRC/build.rs`, `SRC/src/`) — its own workspace, so not a `DISCOVERY.Engine` member and in no image |
| **Used by** | **The OS NTP clock tab** — `PODS/POD.THIN/OS/Clock/ntp/mount-ntp-clock.js` loads `SRC/CLOCK.NTP.json` over OsApi's `/api/os/file` (root=repo; WEB.OsApi's Dockerfile bakes it at the same path under its portal) and draws its identity, interface, topic and the Servers table's declared columns, filled from the host's clock report; held by `OS/Clock/ntp/mount-ntp-clock.test.js`. The manifest says so: `"phase": "live"`, `implemented_by` naming the tab (the `NTP/{node}` bus topic itself has no publisher yet). Its reader crate (`cd SRC && cargo test`) holds it to the shared OcaBin reader `apkaudio-ocabin` (DATA.ESP32 `SRC/ocabin`, by `rev`; a git-excluded `SRC/.cargo/config.toml` patches it and the SDK contracts to the local checkout): it refuses a manifest that is not a single `OcaBin` named after its file, lacks `schema_version: 1` or a `phase` (`planned` | `live` + `implemented_by`), whose topic is not under the contract-built root or not in the contract's bareMetal grammar, repeats another's, or whose widget topics leave its own; and a folder that does not hold exactly one JSON named after it; `cargo run` prints `path  phase  topic  interface`. |

Was `APK:BareMetal/PLUGINS/PLUGIN:clock:NTP`.

## Check

```bash
python3 -m json.tool SRC/CLOCK.NTP.json > /dev/null    # parses, 2026-10-30
(cd SRC && cargo test)    # the reader (also: root `.apk.scripts/check.sh data-readers`)
```

## Philosophy

- **Data, not a container.** One file and its reader crate, no `Docker/`.
- **Describe before you build.** The clock is declared (its identity and the server table it would show) ahead of any engine that serves it (`SRC/CLOCK.NTP.json`). The reader exists (`apkaudio-data-ntp` over `apkaudio-ocabin`) and holds the file to its shape and to the contract's `NTP` BareMetal target. Its runtime consumer is the OS NTP clock tab, and the manifest names it (`"phase": "live"`, `implemented_by`).

Plans for this repo live in the house roadmap, `Documentation/🛣Roadmap/roadmap.htm` in APK.audio.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 1/1 since 2026-10-30 12:51 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->
