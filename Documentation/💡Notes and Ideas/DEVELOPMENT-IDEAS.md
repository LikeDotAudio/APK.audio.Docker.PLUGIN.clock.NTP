# Design ideas and directions — DATA.NTP

← [Wiki home](../README.md)

Ideas that the code, its comments and its history show. Roadmap items live only in the root `Documentation/🛣Roadmap/roadmap.htm`.

- **The declaration leads the interface.** The OS tab first drew its own report columns. It now takes its columns from this file and keeps the report columns only as the fall-back when the file cannot be read (`OS.NTP_REPORT_HEADERS`). The reason: one place says what an NTP clock shows.
- **The table is wider than the data.** `OFFSET_MS` and `REACH` are declared although `timedatectl` gives neither to the tab. The declaration describes the clock, not the present probe.
- **A topic reserved for a publisher.** The `{node}` topic is checked against the contract grammar now, so a publisher that arrives later has one spelling to use.
- **One reader, many trees.** ESP32, NETWORK, NTP and PI once each carried a byte-identical `build.rs`. `apkaudio-ocabin` replaced the copies (its crate documentation says so).
- **Pins are release tags.** Audit history moved the pins from `rev` to tags (commits `85e50d7`, `034356e`), and ROAD-3452, ROAD-3535 and ROAD-3731 record the later re-releases.
