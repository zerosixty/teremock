# Project Guidelines

## Project Overview

teremock - A black-box testing library for teloxide Telegram bots. Workspace with two crates:
- `teremock` - Main library (actix-web mock server)
- `teremock_macros` - Procedural macros

## Testing Strategy

**During development** - fast tests only:
```bash
cargo test --lib
```

**Before committing** - full suite including doc tests:
```bash
cargo test
```

**Single test:**
```bash
cargo test --lib test_name
```

**Rationale:** Doc tests compile separately and run sequentially. Run them only before commit.

## Build Commands

```bash
cargo check          # Fast syntax/type check
cargo build          # Debug build
cargo clippy         # Lints (fix warnings before commit)
cargo fmt            # Format code
cargo fmt -- --check # Check formatting without changes
```

## Code Style

- MSRV: Rust 1.89 (`rust-version` in the workspace `Cargo.toml`). The MSRV CI job resolves the newest dependency versions that support it, because the latest ones may need a newer Rust.
- Edition: 2021
- Imports: Use `cargo fmt` (configured in rustfmt.toml)
- Follow existing patterns in codebase for new mock endpoints

## Architecture Notes

- Mock server runs on actix-web, without its default features: plain HTTP/1.1 routing, JSON and multipart only
- Fake IDs and dice values come from `next_random` in `teremock/src/server/routes/common.rs`, not from a random number crate
- Keep the dependency tree small: every bot that uses teremock builds it. Disable default features you do not use, and do not add a crate for what a few lines do
- Routes are in `teremock/src/server/routes/`
- Each Telegram API method gets its own route module. A method that only returns `True` and changes nothing on the fake server needs no module: add its name to `ACKNOWLEDGED_METHODS` in `routes/acknowledge.rs`
- State management in `teremock/src/state.rs`

## Versioning

- **Never modify `version` in Cargo.toml** - versions are incremented automatically by GitHub Actions during release
- **Never modify `teremock_macros` dependency version** - this is also managed by CI

## Before Committing

1. `cargo fmt`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo check --workspace --lib` - builds the library without dev-dependency features, which tests would enable
4. `cargo test` - full suite including doc tests

## Releasing

Releases go through GitHub Actions only. Never bump a version, create a tag or run `cargo publish` by hand.

- **teremock:** `gh workflow run release.yml -f bump=patch` (or `minor`, `major`). The workflow checks formatting, clippy, tests, a publish dry run and the MSRV, then bumps `version` in `teremock/Cargo.toml` and the version in README, commits `Release X.Y.Z` to master, pushes the tag `vX.Y.Z` and creates the GitHub release. The tag starts `publish.yml`, which publishes the crate to crates.io.
- **teremock_macros:** `gh workflow run release-macros.yml -f bump=patch` pushes the tag `teremock_macros/vX.Y.Z`, and `publish-macros.yml` publishes it. When a change touches both crates, release the macros first: teremock depends on `teremock_macros = "0.5"`, so the next teremock release builds against the new macros.
- Follow a run with `gh run watch`, and check the crate on crates.io when the publish workflow ends.
