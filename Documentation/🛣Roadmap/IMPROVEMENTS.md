# 🛣 Improvements — DATA.NTP (from the 2026-10-30 architecture audit)

What this repo should change to meet the standard, most valuable first. Source: [🔍Audits/ARCHITECTURE-AUDIT.md](../%F0%9F%94%8DAudits/ARCHITECTURE-AUDIT.md).
← [Roadmap](INDEX.md)

| # | Improvement | Category | Effort (S/M/L) | Evidence |
|---|---|---|---|---|
| 1 | A runtime consumer: the OS NTP clock tab loads `SRC/CLOCK.NTP.json` — Waiting on POD.THIN/OS Clock (handoff filed); or DA-04 accepts the declared reader-checked description. | Change management | S | README "Used by" |
| 2 | Standalone: push DATA.ESP32 (the pinned `rev`) and publish the next SDK tag carrying the `NTP` target — needs owner. | Change management | S | `SRC/Cargo.toml` |

Everything else from the audit is delivered — see [🌍Publishing/DELIVERY.md](../%F0%9F%8C%8DPublishing/DELIVERY.md).
