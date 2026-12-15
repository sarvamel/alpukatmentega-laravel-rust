---
name: alpukatmentega-laravel
description: Use when a Laravel for Rust application must name physical places or locations: building a generic place tree (location, building, floor, room, table, seat, rack, slot, or any kind), looking places up by key or as children of a parent, or letting another table refer to a place through a nullable place_id with HasPlace and place_column.
---

# alpukatmentega-laravel usage

Package `alpukatmentega-laravel` `0.1.0`, Rust `1.99`, edition 2024, `laravel-rust` `0.3.0`,
analyzed `2026-12-15`.

## 1. Scope

Use this skill when an application must store the physical structure of a site as master data: one
generic `Place` tree in the `alpukatmentega_places` table. The package supplies `Places`, `Place`,
`PlaceId`, `HasPlace`, `place_column`, `PLACE_TABLE`, `PLACE_COLUMN`, `NewPlace`, `AlpukatError`,
`AlpukatResult`, and `AlpukatmentegaServiceProvider`.

Do not use it for assignment to orders or guests, occupancy or condition status, guest sessions,
stock or inventory movement, users and authentication, or rules about which kinds may sit under
which parent. It depends only on `laravel-rust` with the `database` feature; the application
chooses the SQLite, PostgreSQL, or MySQL driver.

## 2. Fast path

1. Add `alpukatmentega-laravel = "0.1"` and one `database-*` driver feature on `laravel-rust`.
2. Register `AlpukatmentegaServiceProvider` and run migrations.
3. Create a root place with `parent_id: None`.
4. Create children with `parent_id: Some(PlaceId::new(parent.id))`.
5. Read with `find`, `find_by_key`, `children`, or `children_of_kind`.
6. To reference a place from your own table, add `place_column(table)` in your migration and
   implement `HasPlace` on your model.

```rust,no_run
use alpukatmentega_laravel::{NewPlace, PlaceId, Places};

async fn run() -> alpukatmentega_laravel::AlpukatResult<()> {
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

    let _floor_one = places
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

    let buildings = places
        .children_of_kind(Some(PlaceId::new(location.id)), "building")
        .await?;
    assert_eq!(buildings.len(), 1);

    Ok(())
}
```

Consumer reference, in the consumer's own code:

```rust,no_run
use alpukatmentega_laravel::{HasPlace, PlaceId, place_column};

// In a migration:
// table.id(); place_column(table);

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

## 3. Non-negotiable rules

- `kind` is trimmed and lowercased, non-empty, at most 100 bytes
  (`src/support/normalize_kind.rs:3`).
- `key` is trimmed, case preserved, non-empty, at most 150 bytes
  (`src/support/normalize_key.rs:3`). Uniqueness is by stored value within one parent.
- `name` is trimmed, non-empty, at most 255 bytes (`src/support/normalize_name.rs:3`).
- `number` is optional and positive when set (`src/support/number.rs:3`). When set, it is unique
  within the same parent and kind.
- Roots use parent scope `0`, never null, so `(parent_id, key)` also holds for roots on SQLite,
  PostgreSQL, and MySQL (`src/integration.rs:50`, migration
  `database/migrations/2026_12_15_000000_create_alpukatmentega_places_table.rs`).
- A non-root parent must exist, or `create` returns `ParentNotFound`
  (`src/services/places/create.rs`).
- No cross-package foreign key: consumers store nullable indexed `place_id` through
  `place_column` (`src/integration.rs:45`) and implement `HasPlace` (`src/integration.rs:39`).
- `set_active` changes one node only. It does not cascade to children.
- There is no move-parent operation in v1. Restructure by creating new nodes and deactivating
  the old ones.
- Kind names and hierarchy rules belong to the consumer. This package stores any kind string and
  does not check which kinds may sit under which parent.

## 4. Errors

`create` and `set_active` return `AlpukatError`: `InvalidKind`, `InvalidKey`, `InvalidName`,
`InvalidNumber`, `ParentNotFound`, `DuplicateKey`, `DuplicateNumber`, `PlaceNotFound`, and
`Database`. Reads (`find`, `find_by_key`, `children`, `children_of_kind`) return `Option` or a
list instead of an error for a missing place.

## 5. Verify

```sh
cargo test -p alpukatmentega-laravel --all-targets --features sqlite
cargo test -p alpukatmentega-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

PostgreSQL and MySQL use the same tests with `TEST_DATABASE_URL` set (`just test-pg`,
`just test-mysql`).
