# Credits & Attributions

Ombra's browser patch series builds on the open-source projects below. Each upstream project retains its own copyright notices and license terms.

Ombra's own patches, scripts, and crates (`crates/ombra-humanize`, `crates/ombra-captcha`) are licensed under the **GNU Affero General Public License v3.0 only (`AGPL-3.0-only`)** (see [LICENSE](../LICENSE)) or a separate [Commercial License](../COMMERCIAL-LICENSE.md).

## Upstream Components

| Project | Role | License |
|---|---|---|
| [Chromium](https://www.chromium.org/) | Base browser engine | BSD-3-Clause |
| [ungoogled-chromium](https://github.com/ungoogled-software/ungoogled-chromium) | De-Googled base + patch/build tooling | BSD-3-Clause |
| [ungoogled-chromium-windows](https://github.com/ungoogled-software/ungoogled-chromium-windows) | Windows patch overlay | BSD-3-Clause |
| [fingerprint-chromium](https://github.com/adryfish/fingerprint-chromium) | Upstream fingerprint controls | BSD-3-Clause |
| [chromiumfish](https://github.com/arman-bd/chromiumfish) | Reference for in-browser AI-agent Actor layer | MIT |

## Runtime Third-Party Libraries

| Component | Role | License | Notes |
|---|---|---|---|
| [cursory-rs](../cursory-rs/README.md) | Human mouse trajectories loaded at runtime (`libcursory.{dylib,so,dll}`, replaceable per LGPL §4(d)(1)) | LGPL-3.0-or-later | Rust port of [Cursory](https://github.com/Vinyzu/cursory) via [cursory-js](https://github.com/JWriter20/cursory-js). Bundles Cursory's trajectory dataset credited to SapiMouse (Antal, Fejer, Buza) and Mouse-Synthesizer (MIMIC-LOGICS), with portions derived from NumPy (`BSD-3-Clause` / `MIT`) and CPython (`PSF-2.0`). Full license texts live in `cursory-rs/` and are installed into `third_party/cursory-rs/` by patch `137-cursory-rs-credits.patch` (shown on `chrome://credits`). |

## Trademarks & Independence

Chromium and Chrome are trademarks of Google LLC. Ombra is an independent Chromium-based project and is not affiliated with, sponsored by, or endorsed by Google LLC or any upstream project listed above. See [NOTICE](../NOTICE) for full trademark and attribution notices.
