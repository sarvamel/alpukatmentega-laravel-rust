<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-lockup-dark.svg">
    <img src="assets/logo-lockup.svg" alt="alpukatmentega" width="420">
  </picture>
</p>

# alpukatmentega-laravel-rust

Generic place and location master data for [Laravel for Rust](https://crates.io/crates/laravel-rust).
One `Place` tree stores the physical structure of a site: a node can be a location, building, floor,
room, table, seat, rack, slot, or any other place a consumer needs to name. The same table serves a
cafe floor plan, a room and bed layout, a warehouse rack map, and a container yard, because the
package does not fix a hierarchy. `kind` is a free string, so the consumer decides what each level
means.

A consumer keeps a nullable `place_id` in its own table, added with `place_column()`, and reads it
through the `HasPlace` trait. There is no cross-package foreign key. This crate owns place master
data only. It does not contain assignment, occupancy, guest sessions, stock movement, or
order-to-place workflows, and it does not depend on the packages that use it.

| Field | Value |
| --- | --- |
| Version | `0.1.0` |
| Runtime | Rust 1.99, edition 2024 |
| Framework | `laravel-rust` `0.3.0` with the `database` feature |
| Database | SQLite, PostgreSQL, or MySQL, selected by the application |
| Table | `alpukatmentega_places` |
| License | MIT |

## What it owns

- Place nodes in one parent-child tree, with a root at `parent_id` `0`.
- Create, find by ID, find by key within a parent, list children, list children by kind, and
  set active/inactive.
- Locked reads for transactional consumers: `find_for_update` for one place and `lock_by_ids` for a
  set, locked once each in ascending ID order.
- The consumer surface: `PlaceId`, `HasPlace`, `place_column()`, `PLACE_TABLE`, and `PLACE_COLUMN`.
- Validation of place input and of the uniqueness rules below.

## What it does not own

- Assignment of tables, seats, beds, or slots to orders, guests, or sessions.
- Occupancy or condition status such as occupied, reserved, dirty, or cleaning.
- Stock movement, inventory of goods, and asset ledgers.
- Users, authentication, and roles.
- Domain rules for a specific hierarchy, such as which kinds may sit under which parent. The
  consumer validates those rules itself.

## Place tree examples

One table, four shapes. The consumer picks the `kind` values:

| Setting | Kind chain from root |
| --- | --- |
| Cafe | `location` > `building` > `floor` > `room` > `table` > `seat` |
| Rooms and beds | `location` > `building` > `floor` > `room` > `bed` |
| Warehouse | `location` > `warehouse` > `zone` > `rack` > `slot` |
| Container yard | `location` > `yard` > `block` > `row` > `container` > `slot` |

A single `location` can hold many `building` nodes. A consumer record can point at any node, for
example at one building.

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

Run the application's migrations. The provider adds the `alpukatmentega_places` table. The crate
does not choose a database driver; the application enables `database-sqlite`, `database-postgres`,
or `database-mysql` on its own `laravel-rust` dependency.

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
let floor = places
    .create(NewPlace {
        parent_id: Some(PlaceId::new(building.id)),
        kind: "floor".into(),
        key: "1".into(),
        name: "Floor 1".into(),
        number: Some(1),
        sort: 1,
        active: true,
    })
    .await?;
```

Rules enforced on create:

- `kind`, `key`, and `name` must be non-empty after trimming.
- `kind` is stored trimmed and lowercased. `key` and `name` are trimmed and keep their case.
- `key` is unique within the same parent, by stored value.
- `number` is optional and positive. When set, it is unique within the same parent and `kind`.
- A non-root `parent_id` must name an existing place. Roots use parent scope `0`.
- `set_active` changes one node only. It does not cascade to children.
- There is no move-parent operation in v1.

## Consumer reference column

Add the indexed nullable column to a consumer migration:

```rust
use alpukatmentega_laravel::place_column;

tx.schema()
    .create("consumer_records", |table| {
        table.id();
        place_column(table);
    })
    .await?;
```

A consumer model implements `HasPlace`:

```rust
use alpukatmentega_laravel::{HasPlace, PlaceId};

pub struct ConsumerRecord {
    pub id: i64,
    pub place_id: Option<i64>,
}

impl HasPlace for ConsumerRecord {
    fn place_id(&self) -> Option<PlaceId> {
        self.place_id.map(PlaceId::new)
    }
}
```

Do not add a cross-package foreign key to `alpukatmentega_places`. This package validates place
data. The consumer decides what a referenced place means in its own domain and validates any
kind-specific rule itself.

## Documentation

- [`docs/introduction.md`](docs/introduction.md): what the package is and where it sits.
- [`docs/installation.md`](docs/installation.md): install, provider, and driver features.
- [`docs/usage.md`](docs/usage.md): schema, service API, errors, and consumer integration.
- [`docs/releasing.md`](docs/releasing.md): release and publish checks.
- [`docs/brand/alpukatmentega.md`](docs/brand/alpukatmentega.md): logo construction and usage rules.
- [`MASTER_BUILD_SPECIFICATION.md`](MASTER_BUILD_SPECIFICATION.md): the v1 contract for this crate.
- [`.opencode/skills/alpukatmentega-laravel/SKILL.md`](.opencode/skills/alpukatmentega-laravel/SKILL.md): usage skill for agents working with this package.

## Logo

The logo follows the shared ecosystem DNA: a wordmark-led design on a 520x200 canvas with a single
blue dot above the name (`#1F2A44` foreground, dot `#7FA6C9`), plus dark variants and an `a` mark.
Construction, clear space, minimum sizes, and the do/don't list are in
[`docs/brand/alpukatmentega.md`](docs/brand/alpukatmentega.md). Files live in `assets/` and are
repository assets, not crate contents.

| File | Use |
| --- | --- |
| `assets/logo-lockup.svg` / `assets/logo-lockup-dark.svg` | README header, stacked mark and wordmark |
| `assets/logo.svg` / `assets/logo-dark.svg` | Horizontal mark and wordmark |
| `assets/logo-mark.svg` / `assets/logo-mark-dark.svg` | Mark only |
| `assets/app-icon.svg` | Rounded tile with the mark |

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

## License

MIT. See [`LICENSE.md`](LICENSE.md).
