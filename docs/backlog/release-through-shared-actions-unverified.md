# The release is unverified and its secret is not set

2026-12-14

Two things are open.

- **No capr tag has gone through the shared actions.**
  `.github/workflows/ci.yml` publishes through kryptic-sh/actions, a move made
  after `v0.1.0`.
- **`CARGO_REGISTRY_TOKEN` is not set in the `release` environment.** Setting it
  is decided ("Publish secrets move into each repo's `release` environment", in
  the kryptic-sh/actions backlog), and the owner sets the value. Until then
  `publish-crates` reads the org secret. The environment and its `v*` tag policy
  exist (created 2026-12-14).

Closes when both are done: the secret is set in the environment, and a tag has
released through the actions with the version on crates.io.
