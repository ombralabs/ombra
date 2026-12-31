# ombra-captcha

No-I/O Rust crate compiled into Chromium by `patches/970-ombra-captcha.patch` (`//ombra/captcha:ffi`). It provides vendor signature matching, CDP detection/state events (`Ombra.captchaDetected`, `Ombra.captchaStateChanged`, `Ombra.captchaBlocked`, `Ombra.captchaGone`, etc.), policy handling, and solver planning.

The module is completely inactive unless `--fingerprint-captcha=on` is passed at launch, and makes no outbound network requests by default unless `--fingerprint-captcha-update=<url>` or `--fingerprint-captcha-echo=<url>` is explicitly configured.

Dependencies are restricted to crates Chromium vendors in `//third_party/rust` (`serde`, `serde_json`, `png`).

## Testing

```bash
cd patch/crates/ombra-captcha
cargo test --release
```

Note: Large binary screenshot fixtures (`tests/bodies/`, `tests/slide/`) are excluded from this repository to keep clone sizes small; all pure logic unit test suites are included and run standalone via `cargo test`.
