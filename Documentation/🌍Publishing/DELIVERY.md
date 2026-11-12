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
- **Reader at `esp32-v0.3.2`, one contracts copy** (a7797a7, 3fe0b3a, 74608d1) — `apkaudio-ocabin` by tag `esp32-v0.3.2` (accepts the ESP32 heartbeat family), which builds on `sdk-v0.7`, the tag `apkaudio-contracts` pins here; esp32-v0.2.0 pinned `sdk-v0.6`, so the tree built the contracts twice. Verified 2026-10-31: `git archive HEAD`, extracted alone, `cd SRC && cargo test --locked` 2 passed; `.apk.scripts/check.sh data-readers` PASS (the `sdk-v0.5` failure above is gone). In a checkout with the local `.cargo/config.toml` patch, `cargo test --locked` refuses (the committed lock holds the git sources); run it without `--locked` there, or use the lane.
- **SDK `sdk-v0.9`** (PLAN-3432.01) — `SRC/Cargo.toml` takes the SDK at `tag = "sdk-v0.9"`; `apkaudio-ocabin` at `esp32-v0.4.0` (each released on `sdk-v0.9`); `SRC/Cargo.lock` re-resolved minimally against GitHub. Verified 2026-10-31: the tree alone (`git archive`, no `.cargo` patch) against GitHub, `cargo test --workspace --locked` in `SRC` — 2 pass; one `apkaudio-contracts` in the lock.

## Delivered 2026-11-11 – 2026-11-12

From this repository's own commits (the commit message is the record):

- pin sdk-v2.4 and the providers re-released on it (ROAD-3731: contracts 2.4.0 published) (`d13acd9`)

## Releases
- **Released `2.0.0`, tag `v2.0.0`** (2026-11-01, ROAD-3452, the owner's V2) — on `sdk-v2.0` (contracts 2.0.0); every manifest says 2.0.0; GitHub release `v2.0.0`.
