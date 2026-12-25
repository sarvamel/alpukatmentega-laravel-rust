# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Added

- Locked reads on the `Places` service: `find_for_update` locks one place row, and `lock_by_ids`
  locks a set of places once each in ascending ID order (duplicates collapsed), failing with
  `PlaceNotFound` when any named place is missing so callers never proceed on a partial lock set.
  Both are meant to run inside the caller's transaction.

## 0.1.0 - 2026-12-15

### Added

- Generic place master data in `alpukatmentega_places`: root/child nodes, normalized `kind`, stable
  `key`, display `name`, optional `number`, `sort`, and `active`.
- `Places` service with create, find by ID, find by key, children, children by kind, and set-active.
- `PlaceId`, `HasPlace`, `place_column`, `PLACE_TABLE`, and `PLACE_COLUMN` for consumer integration
  without cross-package foreign keys.
- SQLite, PostgreSQL, and MySQL test jobs, playground, docs, and publish dry-run tooling.
- Logo assets in `assets/`: wordmark with a single blue dot on the 520x200 ecosystem canvas,
  lockup and `a` mark in light and dark variants, and an app icon. Construction rules are in
  `docs/brand/alpukatmentega.md`.
- Expanded `README.md` with the logo header, status table, ownership scope, place tree examples,
  invariants, and links to the documentation in `docs/`.
- Usage skill at `.opencode/skills/alpukatmentega-laravel/SKILL.md` for agents using this package.
- Schema, service API, and error tables in `docs/usage.md`, and driver feature guidance in
  `docs/installation.md`.
