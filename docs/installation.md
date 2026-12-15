# Installation

## In an application

Add the crate and register the provider:

```toml
[dependencies]
alpukatmentega-laravel = "0.1"
```

```rust
use laravel::Application;
use alpukatmentega_laravel::AlpukatmentegaServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(AlpukatmentegaServiceProvider);
    })
```

Then run the application's migrations. The provider adds `alpukatmentega_places` with its
indexes. No seed data is created: the application builds the place tree it needs through
`Places::create` (see [Usage](usage.md)).

## Database driver

The package does not select a database driver. Enable one driver feature on the application's own
`laravel-rust` dependency:

| Application driver | Feature on `laravel-rust` |
| --- | --- |
| SQLite | `database-sqlite` |
| PostgreSQL | `database-postgres` |
| MySQL | `database-mysql` |

The crate also exposes `sqlite`, `postgres`, and `mysql` features of its own. Those exist only so
the crate can build and test itself, for example in `cargo publish` verification and on docs.rs.
An application does not enable them.

## While developing the package

Use a path dependency from a playground or another application:

```toml
[dependencies]
alpukatmentega-laravel = { path = "../alpukatmentega-laravel-rust" }
```

For a checkout that overrides a registry version, use a temporary patch and remove it before commit:

```toml
[patch.crates-io]
alpukatmentega-laravel = { path = "../alpukatmentega-laravel-rust" }
```

## Requirements

- Rust 1.99 or newer, edition 2024.
- `laravel-rust` 0.3.0.
- SQLite for the default test suite; PostgreSQL and MySQL for the optional database matrix
  (`just test-pg`, `just test-mysql`).
