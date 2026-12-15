# alpukatmentega-laravel-rust

Generic place and location master data for [Laravel for Rust](https://crates.io/crates/laravel-rust).

The package stores a flexible place tree in `alpukatmentega_places`. A node can represent a location,
building, floor, room, table, seat, rack, slot, or another physical place. Consumers store a nullable
`place_id` in their own tables through `place_column()` and read it through the `HasPlace` trait.
This package owns master data only: it does not own assignment, occupancy, guest sessions, stock
movement, or order-to-place workflows.

## Names

| Identity | Name | Used for |
| --- | --- | --- |
| GitHub repository | `alpukatmentega-laravel-rust` | clone URLs and repository metadata |
| Crate | `alpukatmentega-laravel` | Cargo dependency and imports (`alpukatmentega_laravel`) |
| Self-reference | `alpukatmentega` | provider and type names |

## Install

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

Run the application's migrations. The package registers the `alpukatmentega_places` table. The crate
does not choose a database driver; the application enables `database-sqlite`, `database-postgres`, or
`database-mysql` on its own `laravel-rust` dependency.

## Create and read places

```rust
use alpukatmentega_laravel::{NewPlace, PlaceId, Places};

let places = Places::new();
let location = places
    .create(NewPlace {
        parent_id: None,
        kind: "location".into(),
        key: "main".into(),
        name: "Main Location".into(),
        number: None,
        sort: 0,
        active: true,
    })
    .await?;

let building = places
    .create(NewPlace {
        parent_id: Some(PlaceId::new(location.id)),
        kind: "building".into(),
        key: "A".into(),
        name: "Gedung A".into(),
        number: None,
        sort: 0,
        active: true,
    })
    .await?;

let children = places.children(Some(PlaceId::new(location.id))).await?;
```

`kind` is trimmed and lowercased. `key` and `name` are trimmed and keep their case. A key is unique
within its parent. When `number` is set, it is unique within the same parent and kind.

## Consumer reference column

Add the indexed nullable column to a consumer migration:

```rust
use alpukatmentega_laravel::place_column;

tx.schema()
    .create("outlets", |table| {
        table.id();
        place_column(table);
    })
    .await?;
```

A consumer model implements `HasPlace`:

```rust
use alpukatmentega_laravel::{HasPlace, PlaceId};

pub struct Outlet {
    pub id: i64,
    pub place_id: Option<i64>,
}

impl HasPlace for Outlet {
    fn place_id(&self) -> Option<PlaceId> {
        self.place_id.map(PlaceId::new)
    }
}
```

Do not add a cross-package foreign key. The place owner validates place data; the consumer decides
what a place means in its own domain.

## Scope

Included: place create/find/list/set-active, typed ID, consumer integration surface, migrations,
provider, tests, and docs.

Not included: assignment to orders, occupied/reserved/dirty status, guest sessions, inventory or
stock movement, auth/user integration, and cross-package integration with other packages.

## Development

```sh
cargo test -p alpukatmentega-laravel --all-targets --features sqlite
cargo test -p alpukatmentega-laravel --doc --features sqlite
cargo test -p playground
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p alpukatmentega-laravel --features sqlite
```

`just` recipes mirror these checks and add PostgreSQL, MySQL, and publish dry-run recipes.
Do not publish or tag a release without operator approval.
