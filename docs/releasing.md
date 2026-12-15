# Releasing

Do not publish or tag a release without operator approval.

Before a release, update the version in `Cargo.toml`, add a `CHANGELOG.md` entry with the date, and
run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p alpukatmentega-laravel --all-targets --features sqlite
cargo test -p alpukatmentega-laravel --doc --features sqlite
cargo test -p playground
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p alpukatmentega-laravel --features sqlite
cargo publish -p alpukatmentega-laravel --dry-run --features sqlite
```

With Docker available, also run `just test-pg` and `just test-mysql`. Check that the package archive
contains `src/`, `database/migrations/`, `docs/`, `README.md`, `LICENSE.md`, `CHANGELOG.md`, and
`build.rs`, and that it excludes `target/`, `.env`, `playground/`, and `assets/` (the logo files
are repository assets, not crate contents). Update `README.md`, `docs/`, and `CHANGELOG.md` in the
same change whenever the public API or behavior changes.

A `v*` tag creates a GitHub release. crates.io publishing stays disabled until the repository
variable `PUBLISH_CRATE` is set to `true` and `CARGO_REGISTRY_TOKEN` is configured. crates.io versions
cannot be replaced, so verify the dry run before tagging.
