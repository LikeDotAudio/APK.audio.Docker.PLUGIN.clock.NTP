# Principles — DATA.NTP

Ecosystem rules are cited, not copied: [Data handoff](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/DATA%20HANDOFF%20PHILOSOPHY.md).

← [Wiki home](../README.md)

| Principle | Kept by | Where it breaks |
|---|---|---|
| **Data, not a container.** One file and its reader crate, no `Docker/`. | `SRC/CLOCK.NTP.json`, `SRC/src/lib.rs` | — |
| **Describe before you build.** The clock's identity and server table are declared ahead of any engine that serves them. | `SRC/CLOCK.NTP.json` blocks `Identity`, `Servers` | No reader exists: the OS NTP tab (`POD.THIN/OS/Clock/ntp/mount-ntp-clock.js`) reads the bare-metal clock report, not this file; `POD.THIN/OS/system/pipeline.json` places it at `PODS/POD.THICK/DATA/DATA.NTP/SRC` |
| **Names follow the POD.task dot rule.** | `SRC/CLOCK.NTP.json` (was `CLOCK:NTP.json`, which a Windows checkout cannot hold) | The `OcaBin` key inside is still `CLOCK:NTP`, a data name, not a path |
