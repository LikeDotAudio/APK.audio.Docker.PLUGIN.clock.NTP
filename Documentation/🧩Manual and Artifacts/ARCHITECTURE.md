# Architecture — DATA.NTP

← [Wiki home](../README.md)

One file, `SRC/CLOCK:NTP.json`: a single `OcaBin` keyed `CLOCK:NTP` ("Network Time Protocol (NTP) bare metal clock — stratum 1/2 time server and client discipline") with two `OcaBlock`s:

- **Identity** — `identity`, `purpose` (`_Label`, AES70 `OcaStringSensor`) and its binding.
- **Servers** — the server table such a clock would show.

Read it directly. Check: `python3 -m json.tool 'SRC/CLOCK:NTP.json' > /dev/null`.
