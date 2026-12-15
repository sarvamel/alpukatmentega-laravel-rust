# Introduction

`alpukatmentega-laravel` stores master data for physical places in Laravel for Rust applications.
It models one generic tree rather than a fixed building/floor/table hierarchy. A node is a `Place`
with a free-form `kind`, a stable `key`, a display `name`, an optional `number`, and an optional
parent. The same structure can describe a cafe floor plan, a room and bed layout, a warehouse rack
map, or a container yard and its slots.

| Setting | Kind chain from root |
| --- | --- |
| Cafe | `location` > `building` > `floor` > `room` > `table` > `seat` |
| Rooms and beds | `location` > `building` > `floor` > `room` > `bed` |
| Warehouse | `location` > `warehouse` > `zone` > `rack` > `slot` |
| Container yard | `location` > `yard` > `block` > `row` > `container` > `slot` |

One `location` can contain many `building` nodes. A second `location` can sit beside the first as
another root. The package does not enforce which kinds may appear under which parent. A consumer
that needs such a rule validates it in its own code.

## Position in an application

This is a lower-level master-data package. It does not know about orders, guests, users, prices, or
stock. A consumer stores a nullable `place_id` in its own table and interprets the referenced place
in its own domain. Place data stays in one place, and this crate never depends on the packages that
use it.

The package registers one table, `alpukatmentega_places`, through its service provider.
`Places` creates and reads nodes. `PlaceId`, `HasPlace`, `place_column`, `PLACE_TABLE`, and
`PLACE_COLUMN` form the integration surface for consumers. See [Usage](usage.md) for the schema,
the service API, and the error cases, and [Installation](installation.md) for setup.
