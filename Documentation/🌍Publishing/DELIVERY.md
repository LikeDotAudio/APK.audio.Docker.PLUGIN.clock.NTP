# Delivery — DATA.NTP

← [Wiki home](../README.md)

Not built, not baked into any image, not served. It reaches readers only as a file in a checkout. Its reader is the crate in `SRC/` (own workspace): `cd SRC && cargo test` reads and checks it. Smoke: `python3 .apk.scripts/smoke.py PODS/POD.THICK/DATA/DATA.NTP` (root; repo pushed) — [SMOKE.md](../%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md).

**Not automated:** no CI runs the reader, no service consumes the file, no live URL.

## Delivered from the 2026-10-30 audit

- **One shared reader** — `build.rs` + `src/lib.rs` now call `apkaudio-ocabin` (DATA.ESP32 `SRC/ocabin`, by `rev`); this crate names only `TREE` (`NTP`, `{node}`). Verified: `cd SRC && cargo test --locked` (2 pass; local patch → local ocabin + contracts 0.2.0) and the root lane `.apk.scripts/check.sh data-readers`; standalone copy (no patch) builds and fetches the pinned rev, and its test fails only because `sdk-v0.5` lacks the NTP target (expected until the next SDK tag).
- **NTP root from the contract** — `NTP` is in `apkaudio_contracts::topics::BAREMETAL_TARGETS` (0.2.0, DA-03); the root is built by `topics::baremetal("NTP", [])` and every topic checked by `topics::parse`. Hand-typed `TOPIC_ROOT` removed.
- **Manifest versioned and marked declaration-only** — `CLOCK.NTP.json` carries `schema_version: 1` and `"phase": "planned"` (refused if missing; `live` would need `implemented_by`); README says "No runtime consumer — declaration-only" and the stale "only half kept" contradiction is gone (DA-04 README part).
- **Runtime consumer (DA-04)** — the OS NTP clock tab (`PODS/POD.THIN/OS/Clock/ntp/mount-ntp-clock.js`) loads `SRC/CLOCK.NTP.json` and draws its identity, interface, topic and Servers columns; `phase` is now `live` with `implemented_by` naming the tab; `the_os_ntp_tab_is_named_as_its_consumer` holds it here and `mount-ntp-clock.test.js` in the OS.
- **CI as one local command** — `cd SRC && cargo test --locked` (2 pass). The root lane `.apk.scripts/check.sh data-readers` runs it with `--manifest-path` from the root, which skips the crate's local `.cargo/config.toml`, so today it builds against `sdk-v0.5` (no NTP target) and fails this crate (and rewrites its Cargo.lock) — handoff filed for the lane to `cd` into the crate and pass `--locked`; also cured by the next SDK tag.
- **CC-02** — the planned/live marker is `phase`, not `status` (the liveness vocabulary); `check_state_words.py` 0 findings.
- **Standalone build from GitHub** — DATA.ESP32 pushed, contracts at sdk-v0.6 (NTP target included). Verified 2026-10-30: `git archive HEAD` of DATA.NTP, DATA.PI and DATA.NETWORK, extracted alone, `cargo test` resolves `apkaudio-ocabin` (DATA.ESP32 35cc7e5) and the contracts (sdk-v0.6) from GitHub and passes (2 / 2 / 3). `check.sh data-readers` passes.
- **DA-04 runtime consumer** — verified: `POD.THIN/OS/Clock/ntp/mount-ntp-clock.js` loads `SRC/CLOCK.NTP.json` over OsApi (peer fa11b20); `node --test OS/Clock/ntp/mount-ntp-clock.test.js` passes.
- **Reader pinned by release tag** — `apkaudio-ocabin` now comes from DATA.ESP32 `tag = "esp32-v0.2.0"` (was `rev = "35cc7e5…"`). Verified: `git archive HEAD` with the new Cargo.toml, extracted alone, no lockfile: `cargo test` resolves `apkaudio-ocabin` at `esp32-v0.2.0#06e33527` from GitHub and passes; the monorepo build passes too.
