# Usage

## Place tree

A place is one node in `alpukatmentega_places`. A root has parent scope `0`; a child stores the
parent place ID in `parent_id`. The package does not enforce a domain-specific hierarchy such as
building under floor or table under room. Consumers decide those rules.

`kind` is trimmed and lowercased. `key` and `name` are trimmed and keep their case. A key is unique
within its parent. When `number` is set, it is unique within the same parent and kind. `number` is
positive. `sort` orders children; `active` marks whether a place may be used, without cascading to
children.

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

`create` returns `AlpukatError::InvalidKind`, `InvalidKey`, `InvalidName`, or `InvalidNumber` for bad
input, `ParentNotFound` for a missing parent, and `DuplicateKey` or `DuplicateNumber` for conflicts.
`find` returns `Option<Place>`.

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

Consumers may point a place at any node. A consumer that requires a specific kind, such as an outlet
pointing at a building, validates that rule itself.
