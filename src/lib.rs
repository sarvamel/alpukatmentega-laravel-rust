//! Generic place and location master data for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! Places live in `alpukatmentega_places` as a generic parent-child tree. A place can represent a
//! location, building, floor, room, table, seat, rack, or any other physical node. Consumers store
//! a nullable `place_id` in their own tables through [`place_column`] and the [`HasPlace`] trait.
//!
//! This crate owns master data only. Assignment, occupancy, guest sessions, stock movement, and
//! order-to-place workflows belong to other packages.
//!
//! ```no_run
//! use laravel::Application;
//! use alpukatmentega_laravel::AlpukatmentegaServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(AlpukatmentegaServiceProvider);
//!     })
//!     .create();
//! ```

mod error;
mod integration;
mod models;
mod provider;
mod services;
mod support;

pub use error::{AlpukatError, AlpukatResult};
pub use integration::{HasPlace, PLACE_COLUMN, PLACE_TABLE, PlaceId, place_column};
pub use models::Place;
pub use provider::AlpukatmentegaServiceProvider;
pub use services::places::Places;
pub use support::NewPlace;
