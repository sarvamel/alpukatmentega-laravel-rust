# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.0 - 2026-12-15

### Added

- Generic place master data in `alpukatmentega_places`: root/child nodes, normalized `kind`, stable
  `key`, display `name`, optional `number`, `sort`, and `active`.
- `Places` service with create, find by ID, find by key, children, children by kind, and set-active.
- `PlaceId`, `HasPlace`, `place_column`, `PLACE_TABLE`, and `PLACE_COLUMN` for consumer integration
  without cross-package foreign keys.
- SQLite, PostgreSQL, and MySQL test jobs, playground, docs, and publish dry-run tooling.

[Keep a Changelog]: https://keepachangelog.com/en/1.1.0/
[Semantic Versioning]: https://semver.org/spec/v2.0.0.html
