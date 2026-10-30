# Principles — DATA.NTP

Ecosystem rules are cited, not copied: [Data handoff](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/DATA%20HANDOFF%20PHILOSOPHY.md).

← [Wiki home](../README.md)

| Principle | Kept by | Where it breaks |
|---|---|---|
| **Data, not a container.** One file, no `Docker/`, no crate. | `SRC/CLOCK:NTP.json` | — |
| **Describe before you build.** The clock's identity and server table are declared ahead of any engine that serves them. | `SRC/CLOCK:NTP.json` blocks `Identity`, `Servers` | No reader exists: the OS NTP tab (`POD.THIN/OS/Clock/ntp/mount-ntp-clock.js`) draws its own data and prints the retired path `APK:PODS/POD:APK/APK:data:NTP/SRC`; `POD.THIN/OS/system/pipeline.json` line 119 lists the same old path |
| **Names follow the POD.task dot rule.** | — | The file is still `CLOCK:NTP.json` (colon spelling), which a Windows checkout cannot hold |
