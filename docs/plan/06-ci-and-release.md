# 06 — CI and release

CI and the release moved onto the shared actions of kryptic-sh/actions, pinned
by commit in `.github/workflows/ci.yml`.

Moved: the check jobs onto `rust-setup`, `cargo-deny`, and new `machete` and
`cargo-audit` jobs; the release into `preflight` (tag against `Cargo.toml`),
`github-release` and `publish-crates` (with a crates.io check), a
`rehearse-release` job on pushes to main and manual runs, and the `ci-result`
and `tag-release-status` verdicts.

Unverified: no capr tag has gone through the actions, and the `release`
environment's `CARGO_REGISTRY_TOKEN` is not set yet (`docs/backlog.md`).

Closes when a tag releases through the actions and the version is on crates.io.
