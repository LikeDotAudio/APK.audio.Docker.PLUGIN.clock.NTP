# DATA.NTP — manual

← [Wiki home](../README.md)

## Purpose

This repository describes a bare metal NTP (Network Time Protocol) clock. It holds one manifest file and a small reader. It is data. No program or container runs from it.

The OS NTP clock tab reads the manifest. The tab takes its title, its interface text, its topic text and its table columns from the file.

## Before you start

- You need a copy of this repository.
- You need `jq` to view the file as shown below.
- You need Rust to run the reader. Run the reader in the APK.audio monorepo or with access to GitHub.

## Check the manifest

1. Go to the repository folder.
2. Parse the file:

```bash
python3 -m json.tool SRC/CLOCK.NTP.json > /dev/null
```

3. Run the reader tests:

```bash
(cd SRC && cargo test)
```

4. Print the catalogue:

```bash
(cd SRC && cargo run -q)
```

The reader prints one line for each manifest. The line gives the path, the phase, the topic and the interface.

## What the file contains

The picture shows the output of a `jq` command on the manifest.

![Path, key, phase, schema version and topic of CLOCK.NTP.json](../📸Shots/ntp-manifest.png)

The `Servers` block declares the table that the OS tab draws.

![The declared topic, column names and notes of the Servers table](../📸Shots/ntp-servers-table.png)

## How the OS tab uses the file

1. Open the Clock window in APK OS.
2. Select the NTP tab.
3. Read the status lamp and the title. They come from the clock report of the host.
4. Read the server table. The column names come from this manifest.
5. Push `Re-read` to read the report again.

The values come from `timedatectl` on the host. A column with no value shows a dash. A property with no value shows `not reported`.

## Troubleshooting

| Problem | Cause | Action |
|---|---|---|
| The tab shows `not read` next to the manifest path | OsApi did not serve the file, or the `Servers` headers are absent | Check `SRC/CLOCK.NTP.json`. Rebuild the OsApi image after an edit |
| `OFFSET_MS` and `REACH` show a dash | The clock report has no value for these columns | This is correct behaviour |
| `cargo test` reports `phase live but no implemented_by` | The manifest says `live` and names no consumer | Name the consumer in `implemented_by` |
| `cargo test` reports `not a manifest` | A folder holds a file that is not its manifest | Remove the file from the folder |

## Limits

- No program publishes the topic `APK.audio/System/BareMetal/NTP/{node}` at this time.
- The manifest does not set or change the time.
- The reader checks the shape of the file. It does not check the clock.
