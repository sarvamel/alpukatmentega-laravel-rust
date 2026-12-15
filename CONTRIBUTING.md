# Contributing

Thanks for helping improve `alpukatmentega-laravel`. The repository is a package and the environment
used to develop it, so changes should keep both healthy.

## Setup

```sh
just db-up       # PostgreSQL, MySQL, and Redis; optional for the SQLite suite
just setup       # creates playground/.env and a fresh APP_KEY
just migrate
```

If you do not use `just`, run the commands from the `justfile` directly.

## Checks

Run the pull-request checks before opening a pull request:

```sh
just lint
just test
just test-playground
just docs
just publish-dry-run
```

With Docker available, also run:

```sh
just test-pg
just test-mysql
```

## Guidelines

- Keep the package focused on place master data. Assignment, occupancy, and integration belong in
  other packages.
- Add or update an integration test for behavior changes. Tests run against SQLite by default and
  must also pass with `--features postgres` and `--features mysql`.
- Keep `missing_docs` and the workspace lints clean. Public items need documentation.
- Update `README.md`, `docs/`, and `CHANGELOG.md` when behavior, commands, or the public API change.
- Do not commit `playground/.env`, database volumes, or `target/`.
- Do not add a `rust-toolchain.toml` that pins an older toolchain. The MSRV is declared in
  `Cargo.toml` and checked by CI.

## Pull requests

Describe the problem, the change, and how you verified it. Include the database engines you tested.
Small, focused pull requests are easiest to review.

By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
