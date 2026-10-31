# 🔍 Architecture audit — DATA.NTP (2026-10-30)

Audited against the APK.audio multi-repo architecture standard: coupling, boundaries, duplication, contracts.
← [Audits](INDEX.md) · Improvements: [🛣Roadmap/IMPROVEMENTS.md](../%F0%9F%9B%A3Roadmap/IMPROVEMENTS.md)

## Bounded context
It owns the declared description of a bare-metal NTP clock: one AES70-shaped `OcaBin` manifest (`SRC/CLOCK.NTP.json`) and its reader/checker crate `apkaudio-data-ntp` (Rust 2021, about 125 lines plus `build.rs`). Data, not a container. 19 tracked files.
**What I sampled:** every tracked source file. I compared `build.rs` and `src/lib.rs` with DATA.ESP32, DATA.NETWORK and DATA.PI.

## Context map
| Talks to | How (topic / endpoint / file / import) | Relationship |
|---|---|---|
| POD.THIN/OS (Clock, NTP tab) | `OS/Clock/ntp/mount-ntp-clock.js` reads `SRC/CLOCK.NTP.json` over OsApi `/api/os/file` (WEB.OsApi bakes the file at its checkout path) | Customer/Supplier: the tab draws the declared columns |
| Bus (declared, not published) | `APK.audio/System/BareMetal/NTP/{node}` as `Identity.topic` in the manifest | Published Language (aspirational) |
| DATA.ESP32 / DATA.NETWORK / DATA.PI | same reader crate, copied | (duplication) |

## Scorecard
| Category | Score (0–3) | Finding |
|---|---|---|
| Coupling & Cohesion | 3 | Own workspace, in no image; the reader and contracts come by `rev` / SDK tag, no `../` path in `Cargo.toml` (the local patch is git-excluded). |
| Boundary Integrity | 3 | Compiled-in manifest; every topic checked against the contract's `NTP` bareMetal target. |
| Duplication Control | 3 | The reader is the shared `apkaudio-ocabin`; the topic root is built from `topics::baremetal`. |
| Testing & Contracts | 2 | `cargo test` + root `check.sh data-readers`; the OS tab's `mount-ntp-clock.test.js` loads the real file. |
| Change management | 2 | `schema_version: 1`, `phase: live` + `implemented_by` (the OS tab); standalone build needs DATA.ESP32 pushed and the next SDK tag (NTP target is in contracts 0.2.0, not sdk-v0.5). |
Score key: 3 meets the standard · 2 minor gaps · 1 significant gaps · 0 absent / violated.

## Findings
1. **Good: the reader comes first.** `apkaudio-ocabin` holds `SRC/CLOCK.NTP.json` to the OcaBin shape, `schema_version`, `phase`, the contract-built root and the contract grammar; `build.rs` compiles it in.
2. **Done — runtime consumer (DA-04).** The OS NTP clock tab (`OS/Clock/ntp/mount-ntp-clock.js`) loads this manifest and draws its declared shape; the manifest is `"phase": "live"` with `implemented_by` naming it, and README "Used by" says so.
3. **Needs owner: push DATA.ESP32 and cut the next SDK tag.** Until then a clone of this repo alone cannot fetch `apkaudio-ocabin` at its `rev`, and against `sdk-v0.5` the `NTP` target is unknown (standalone `cargo test` fails `topic_root`, verified).
4. **Waiting on root .apk.scripts — `check.sh data-readers`** builds with `--manifest-path` from the root, so the crate's local `[patch]` is not read and this crate fails against `sdk-v0.5` (handoff filed).
