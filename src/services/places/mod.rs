//! Generic place master data.

mod create;
mod find;
mod set_active;

use crate::error::{AlpukatError, AlpukatResult};
use crate::models::Place;

/// Creates and reads place nodes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Places;

impl Places {
    /// A place service with no state.
    pub fn new() -> Self {
        Self
    }
}

pub(crate) async fn place(id: i64) -> AlpukatResult<Place> {
    Place::query()
        .filter(Place::id.eq(id))
        .first()
        .await?
        .ok_or(AlpukatError::PlaceNotFound(id))
}
