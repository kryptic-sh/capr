# CI never checks `rust-version`

2026-12-23

`Cargo.toml` sets `rust-version`, but every job in `.github/workflows/ci.yml`
runs on stable, so a change that needs a newer compiler passes. It needs a build
on that toolchain.
