# Character — DATA.NTP

← [Wiki home](../README.md)

This is the smallest kind of module in APK.audio: one JSON file, one reader, and a strong wish not to overstate itself.

## What it cares about

**It says what is not true yet.** The manifest is `live`, and the same string says what is still missing:

> "The APK.audio/System/BareMetal/NTP/{node} topic itself has no publisher yet." (`SRC/CLOCK.NTP.json`, `implemented_by`)

**A value that nobody measured is not drawn.** The consumer of this file is equally strict:

> "Nothing here is invented: a property the report does not carry is null and is drawn as \"not reported\", and no server is listed that the daemon did not name." (`PODS/POD.THIN/OS/Clock/ntp/mount-ntp-clock.js`)

So the manifest declares seven columns, and the tab fills only the ones the host reports.

## Its voice

Plain and exact, with a clock emoji on the front: `⏰ CLOCK:NTP`. The reader's comment is a single rule in capitals of habit: "write the reader first" (`SRC/src/lib.rs:1-2`).

## Odd choices, and why

- **The key is `CLOCK:NTP`, the file is `CLOCK.NTP.json`.** A colon cannot live in a Windows checkout, so the file name changed. The data name stayed, and the reader folds `:` and `.` to the same character.
- **Its own Cargo workspace.** `SRC/Cargo.toml` says why: it is "not a DISCOVERY.Engine member, so no image builds it".
- **A live module that only a browser reads.** The one runtime consumer is a tab, and a unit test holds its name (`SRC/src/lib.rs:53-62`).
