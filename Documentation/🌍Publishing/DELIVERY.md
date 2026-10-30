# Delivery — DATA.NTP

← [Wiki home](../README.md)

Not built, not baked into any image, not served. It reaches readers only as a file in a checkout. Its reader is the crate in `SRC/` (own workspace): `cd SRC && cargo test` reads and checks it. Smoke: `python3 .apk.scripts/smoke.py PODS/POD.THICK/DATA/DATA.NTP` (root; repo pushed) — [SMOKE.md](../%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md).

**Not automated:** no CI runs the reader, no service consumes the file, no live URL.
