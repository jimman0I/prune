# Where these images come from

| File | Source | Made with |
|---|---|---|
| dashboard-dark.webp | docs/screenshots/dashboard-dark.png: Prune 3.2.2 on the developer's own PC, captured 2026-12-08 | ffmpeg, PNG to WebP, quality 88 |
| applications-dark.webp | docs/screenshots/applications-dark.png, same PC, 2026-12-08 | ffmpeg, as above |
| disk-map-dark.webp | docs/screenshots/disk-map-dark.png, same PC, 2026-12-08 (a folder walk of C:, not the admin fast scan) | ffmpeg, as above |
| deep-clean-dark.webp | docs/screenshots/deep-clean-dark.png, same PC, 2026-12-08, after all 129 rules were measured | ffmpeg, as above |
| og.png | dashboard-dark.png, top 1440x756 cropped and scaled to 1200x630 | ffmpeg |
| logo-128.png, ../../favicon.png | frontend/public/logo.png, Prune's own logo, scaled | ffmpeg |

The drive figures on the home page (325.6 GB, 516.7 GB, 110.5 GB, 234 programs, 87 of 100) are read off these screenshots.

How they were taken: the 3.2.2 interface (frontend dev server) at 1440x900 in dark theme, talking to the 3.2.2 backend started on a spare port with a scratch settings file and run in the desktop session itself (a sandboxed shell can see stale registry entries), so the window was not elevated. docs/screenshots/dashboard-light.png and startup-dark.png are older captures and were not retaken.
