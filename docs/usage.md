# Usage

## Place tree

A place is one node in `alpukatmentega_places`. A root has parent scope `0`; a child stores the
parent place ID in `parent_id`. The package does not enforce a domain-specific hierarchy such as
building under floor or table under room. Consumers decide those rules.

`kind` is trimmed and lowercased. `key` and `name` are trimmed and keep their case. A key is unique
within its parent. When `number` is set, it is unique within the same parent and kind. `number` is
positive. `sort` orders children; `active` marks whether a place may be used, without cascading to
children.

## Schema

Table `alpukatmentega_places`, created by the provider migration:

| Column | Type | Notes |
| --- | --- | --- |
| `id` | bigint primary key | |
| `parent_id` | bigint, default `0` | `0` is the root scope, so the scope column is never null |
| `kind` | string(100) | trimmed and lowercased on write |
| `key` | string(150) | trimmed, case preserved, unique per parent |
| `name` | string | trimmed display name |
| `number` | bigint, nullable | positive when set, unique per parent and kind |
| `sort` | bigint, default `0` | display order within a parent |
| `active` | boolean, default `true` | per node, no cascade |
| `created_at`, `updated_at` | timestamp | |

Unique indexes cover `(parent_id, key)` and `(parent_id, kind, number)`. Because `parent_id` uses
the sentinel `0` instead of null, the key rule also holds for roots on SQLite, PostgreSQL, and
MySQL. Rows without a `number` keep null there, so any number of them can coexist under one
parent and kind; the service rejects a second row only when a number is actually set.

## Service

```rust
use alpukatmentega_laravel::{NewPlace, PlaceId, Places};

let places = Places::new();

let root = places
    .create(NewPlace {
        parent_id: None,
        kind: "location".into(),
        key: "main".into(),
        name: "Main".into(),
        number: None,
        sort: 0,
        active: true,
    })
    .await?;

let parent = Some(PlaceId::new(root.id));
let found = places.find_by_key(None, "main").await?;
let children = places.children(parent).await?;
let tables = places.children_of_kind(parent, "table").await?;
let disabled = places.set_active(PlaceId::new(root.id), false).await?;
```

| Method | Returns | Notes |
| --- | --- | --- |
| `create(NewPlace)` | `Place` | validates input, parent, and uniqueness |
| `find(PlaceId)` | `Option<Place>` | `None` when the ID does not exist |
| `find_for_update(PlaceId)` | `Option<Place>` | like `find`, plus a row lock held until the caller's transaction ends; `None` when the ID does not exist |
| `lock_by_ids(&[PlaceId])` | `Vec<Place>` | locks each ID once in ascending ID order and returns the places in that order; the first missing ID returns `PlaceNotFound` with no partial result; empty input returns an empty list |
| `find_by_key(parent, key)` | `Option<Place>` | key is trimmed before lookup |
| `children(parent)` | `Vec<Place>` | direct children, ordered by `sort` then ID |
| `children_of_kind(parent, kind)` | `Vec<Place>` | kind is trimmed and lowercased before lookup |
| `set_active(id, bool)` | `Place` | updates one node, no cascade |

There is no move-parent operation in v1. To restructure a tree, create the new nodes and stop
using the old ones with `set_active`.

## Errors

`create` and `set_active` return `AlpukatError`:

| Variant | Cause |
| --- | --- |
| `InvalidKind` | kind empty after trim, or longer than 100 bytes |
| `InvalidKey` | key empty after trim, or longer than 150 bytes |
| `InvalidName` | name empty after trim, or longer than 255 bytes |
| `InvalidNumber` | number is zero or negative |
| `ParentNotFound` | the named parent place does not exist |
| `DuplicateKey` | another place in the same parent already uses this key |
| `DuplicateNumber` | another place in the same parent and kind already uses this number |
| `PlaceNotFound` | `set_active` or `lock_by_ids` named a place that does not exist |
| `Database` | the framework database layer failed |

`find`, `find_by_key`, `children`, `children_of_kind`, and `find_for_update` return `Option` or a
list, so a missing place is an empty result there, not an error. `lock_by_ids` is the exception: it
fails when any named place is missing, so a caller never continues with only part of its lock set
held.

## Consumer migration

```rust
use alpukatmentega_laravel::place_column;

tx.schema()
    .create("consumer_places", |table| {
        table.id();
        place_column(table);
    })
    .await?;
```

`place_column` adds nullable `place_id` as a big integer and indexes it. The package does not create
a cross-package foreign key.

## Consumer model

```rust
use alpukatmentega_laravel::{HasPlace, PlaceId};

pub struct ConsumerPlace {
    pub id: i64,
    pub place_id: Option<i64>,
}

impl HasPlace for ConsumerPlace {
    fn place_id(&self) -> Option<PlaceId> {
        self.place_id.map(PlaceId::new)
    }
}
```

Consumers may point a place at any node. A consumer that requires a specific kind, such as a record
that must point at a building, validates that rule itself.
