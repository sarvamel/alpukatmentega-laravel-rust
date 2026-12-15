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

Then run the application's migrations. The provider adds `alpukatmentega_places`.

The package does not select a database driver. Enable `database-sqlite`, `database-postgres`, or
`database-mysql` on the application's own `laravel-rust` dependency.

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

- Rust 1.99 or newer.
- SQLite for default tests; PostgreSQL and MySQL for the optional database matrix.
