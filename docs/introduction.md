# Introduction

`alpukatmentega-laravel` stores master data for physical places in Laravel for Rust applications.
It models one generic tree rather than a fixed building/floor/table hierarchy, so the same package
can describe cafe layouts, rooms and beds, warehouse zones and racks, or container yards and slots.

The crate is a lower-level package. It does not know about outlets, orders, guests, users, or stock.
A consumer stores a nullable `place_id` in its own table and interprets the place in its own domain.
This keeps place data shared without making this crate depend on the packages that use it.

The package registers `alpukatmentega_places` through its service provider. `Places` is the service
for creating and reading nodes. `PlaceId`, `HasPlace`, `place_column`, `PLACE_TABLE`, and
`PLACE_COLUMN` form the integration surface for consumers.
