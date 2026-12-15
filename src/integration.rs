//! The consumer integration surface for places.

use laravel::db::schema::Blueprint;

/// The table that stores places.
pub const PLACE_TABLE: &str = "alpukatmentega_places";
/// The reference column a consumer adds for a place.
pub const PLACE_COLUMN: &str = "place_id";

/// A typed place identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlaceId(i64);

impl PlaceId {
    /// Wraps a stored place ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<PlaceId> for i64 {
    fn from(id: PlaceId) -> Self {
        id.get()
    }
}

impl From<i64> for PlaceId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A consumer model that refers to a place.
pub trait HasPlace {
    /// The place the model refers to, when one is set.
    fn place_id(&self) -> Option<PlaceId>;
}

/// Adds the indexed nullable place column to a consumer table.
pub fn place_column(table: &mut Blueprint) {
    table.big_integer(PLACE_COLUMN).nullable();
    table.index([PLACE_COLUMN]);
}

pub(crate) fn parent_scope(parent_id: Option<PlaceId>) -> i64 {
    parent_id.map_or(0, PlaceId::get)
}

pub(crate) fn parent_option(parent_id: i64) -> Option<PlaceId> {
    (parent_id != 0).then_some(PlaceId::new(parent_id))
}
