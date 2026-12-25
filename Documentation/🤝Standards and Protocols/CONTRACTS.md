# Contracts — DATA.NTP

← [Wiki home](../README.md)

## Manifest file format

`SRC/CLOCK.NTP.json` is one AES70-shaped frame. The shared reader `apkaudio-ocabin` keeps these rules (in [APK.plugin.modules.ESP32](https://github.com/LikeDotAudio/APK.plugin.modules.ESP32), `SRC/ocabin/src/reader.rs`).

| Rule | Kept at |
|---|---|
| One top-level key, `type: "OcaBin"` | `reader.rs:111-125` |
| The key names the file; space, `-`, `.`, `:` fold to `_`, case ignored (`CLOCK:NTP` names `CLOCK.NTP.json`) | `reader.rs:56-63`, `:119-122` |
| `schema_version: 1` | `reader.rs:10`, `:126-129` |
| `phase` is `planned` or `live`; `live` needs a non-empty `implemented_by` | `reader.rs:130-136` |
| `blocks.Identity.fields.topic.lbl` is under the tree root and in the contract grammar | `reader.rs:137-143` |
| Widget `topic` fields sit under the module topic | `reader.rs:144-156` |
| One manifest at the root, one per folder, named after the folder, no stray files | `reader.rs:171-193` |
| No two manifests share a topic | `reader.rs:197-207` |

Blocks in this manifest: `Identity` (fields `identity`, `purpose`, `interface`, `topic`) and `Servers` (`OcaTable`).

`Servers` columns: `SERVER`, `STRATUM`, `OFFSET_MS`, `JITTER_MS`, `POLL_SEC`, `REACH`, `STATUS`. The table is read only (`write_cvs: false`, no add or delete).

## MQTT

| Topic | Direction | State |
|---|---|---|
| `APK.audio/System/BareMetal/NTP/{node}` | declared by `SRC/CLOCK.NTP.json` | no publisher yet |

The root is built from the contract: `topics::baremetal("NTP", [])` plus `/{node}` (`SRC/src/lib.rs:11-22`, `reader.rs:73-80`).

## Rust library `apkaudio-data-ntp`

| Item | Meaning | Kept at |
|---|---|---|
| `TARGET` = `"NTP"`, `NODE_PLACEHOLDER` = `"{node}"` | the tree's two constants | `SRC/src/lib.rs:11-14` |
| `TREE` | the compiled-in manifests | `SRC/src/lib.rs:17` |
| `topic_root()` | the contract-built root | `SRC/src/lib.rs:20-22` |
| `read()` | every manifest, or the first error | `SRC/src/lib.rs:25-27` |
| re-exports `Module`, `Phase`, `Tree`, `SCHEMA_VERSION` | from `apkaudio-ocabin` | `SRC/src/lib.rs:9` |

## Command line

`cargo run` in `SRC/` prints `path  phase  topic  interface` per manifest, a count on standard error, and exits 1 on the first broken one (`SRC/src/main.rs`).

## Consumer

The OS NTP tab loads the path `PODS/POD.THICK/DATA/DATA.NTP/SRC/CLOCK.NTP.json` through OsApi `/api/os/file` (`PODS/POD.THIN/OS/Clock/ntp/mount-ntp-clock.js`, `OS.NTP_MANIFEST_PATH`). The WEB.OsApi Dockerfile copies the file to the same path in its portal.

## Dependencies and standards

- `apkaudio-contracts` tag `sdk-v2.5`, `apkaudio-ocabin` tag `esp32-v2.5.0` (`SRC/Cargo.toml`).
- AES70 class names on fields (`OcaBin`, `OcaBlock`, `OcaStringSensor`).
- The manifest names NTPv4 / SNTP on UDP port 123 as the interface of the described clock.

## Audit coverage

Read for this audit (comment-only and blank lines and test modules skipped): `README.md`, `SRC/CLOCK.NTP.json`, `SRC/Cargo.toml`, `SRC/build.rs`, `SRC/src/lib.rs`, `SRC/src/main.rs`.

Not read: `SRC/Cargo.lock`, `SRC/.gitignore`, test modules. The reader code is in DATA.ESP32 and was read there. The OS tab and WEB.OsApi code are in other repositories and were not read.
