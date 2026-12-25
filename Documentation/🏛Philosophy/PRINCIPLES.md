# Principles — DATA.NTP

Ecosystem rules are cited, not copied: [Data handoff](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/DATA%20HANDOFF%20PHILOSOPHY.md).

← [Wiki home](../README.md)

| Principle | Kept by | Where it breaks |
|---|---|---|
| **Data, not a container.** One file and its reader crate, no `Docker/`. | `SRC/CLOCK.NTP.json`, `SRC/src/lib.rs` | — |
| **Describe before you build.** The clock's identity and server table are declared ahead of any engine that serves them. | `SRC/CLOCK.NTP.json` blocks `Identity`, `Servers` | The `NTP/{node}` topic has no publisher; the values the tab shows come from the host's clock report |
| **A live manifest names its consumer.** | `SRC/CLOCK.NTP.json` `implemented_by`; test `the_os_ntp_tab_is_named_as_its_consumer` (`SRC/src/lib.rs`) | — |
| **One reader for every DATA tree.** This crate names only its target and placeholder. | `SRC/src/lib.rs`, `SRC/build.rs` | A rule change needs a new `apkaudio-ocabin` tag and a bump here |
| **Names follow the POD.task dot rule.** | `SRC/CLOCK.NTP.json` (was `CLOCK:NTP.json`, which a Windows checkout cannot hold) | The `OcaBin` key inside is still `CLOCK:NTP`, a data name, not a path |
