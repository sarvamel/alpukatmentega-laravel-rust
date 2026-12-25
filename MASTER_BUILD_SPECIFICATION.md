# MASTER BUILD SPECIFICATION

## Nama proyek
- `alpukatmentega-laravel-rust` (crate `alpukatmentega-laravel`, lib `alpukatmentega_laravel`, stem `alpukatmentega`)

## Domain & tujuan
Package Laravel for Rust untuk master data struktur fisik tempat/lokasi (place/location tree). Menyediakan node tempat generik yang bisa dipakai lintas domain (cafe, kamar/bed, gudang/rak, container/slot) tanpa memodelkan assignment/status pemakaian.

## Stack
- Rust edition 2024, MSRV 1.99
- `laravel-rust` 0.3.0 (`database` feature; app memilih driver)
- Turunan template `sarvamel/everything-laravel-rust` (struktur package, provider, playground, test matrix)
- DB target: SQLite / PostgreSQL / MySQL (behavior diuji sesuai gate package)

## Daftar fitur v1
- Buat place node (`kind`, `key`, `name`, optional `number`, `sort`, `active`, optional `parent_id`).
- Ambil place by id.
- Ambil place by key dalam scope parent yang sama.
- List children by parent (urut stabil).
- List children by parent + kind.
- Set active/non-active.
- Locked reads: `find_for_update` (one node) dan `lock_by_ids` (satu set, urutan id menaik, dedup, semua id wajib ada) untuk konsumen yang memeriksa tempat di dalam satu transaksi.
- Permukaan integrasi consumer: `PlaceId`, `HasPlace`, konstanta table/column, helper `place_column()`.

## Non-goal v1
- Assignment order/meja/kursi/guest-session.
- Status occupied/reserved/dirty/cleaning.
- Pergerakan stok/inventaris barang.
- Integrasi `jeruknipis`/`matchalatte` (fase terpisah).
- Auth/user.
- Pindah parent/move subtree.

## Database design
Tabel: `alpukatmentega_places`
- `id` bigint PK
- `parent_id` bigint not null default 0 (0 = root; sentinel menghindari NULL-safe unique lintas DB; tanpa FK lintas package)
- `kind` string not null (trim + lowercase)
- `key` string not null (trim, case preserved)
- `name` string not null (trim)
- `number` bigint nullable
- `sort` bigint not null default 0
- `active` bool not null default true
- `created_at`, `updated_at` timestamps

Constraint/invarian (diputuskan saat implementasi):
- `kind/key/name` non-kosong setelah trim.
- `kind` = trim + lowercase. `key`/`name` = trim, case dipertahankan.
- `parent_id = 0` menandai root, sehingga kolom scope unik tidak pernah NULL. `parent_id` bukan 0 harus menunjuk place existing.
- Unik `(parent_id, key)` berdasarkan nilai tersimpan.
- Unik `(parent_id, kind, number)` lewat unique index. Saat `number` NULL, setiap baris NULL dianggap berbeda di SQLite/Postgres/MySQL sehingga banyak place tanpa nomor diperbolehkan; cek aplikasi menolak duplikat saat `number` terisi.
- `number` harus positif.
- Tidak ada move-parent v1.

## Model/entitas kunci
- `Place` (model tabel)
- `PlaceId` (newtype)
- `HasPlace` trait
- `NewPlace` input
- `Places` service
- `AlpukatError`/`AlpukatResult`

## Alur bisnis utama
- Consumer membuat node root/child untuk merepresentasikan struktur fisik.
- Consumer lain menyimpan `place_id` nullable pada tabelnya sendiri lewat `place_column()`; tanpa FK lintas package.
- Consumer memvalidasi semantik kind/parent sesuai domainnya (mis. outlet menunjuk building).

## Dependensi
- `laravel-rust = 0.3.0` (default-features false, features database)
- `thiserror`

## Konvensi project-specific
- Ikut konvensi ekosistem `*-laravel-rust` (module `services/`, `models/`, `support/`, `integration.rs`, `provider.rs`, `events.rs` bila ada).
- Nama tabel/kolom diawali `alpukatmentega_` / `place_`.
- Tidak ada FK lintas package.
- Error/value object mengikuti pola jeruknipis/matchalatte.

## Batasan
- Master data saja; state assignment dimiliki package lain.
- Validasi semantik hierarki spesifik domain bukan tanggung jawab package ini.
- Tidak publish/tag/release tanpa konfirmasi operator.
