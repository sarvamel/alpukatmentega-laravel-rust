use laravel::model::update;

use crate::error::AlpukatResult;
use crate::models::Place;

use super::{Places, place};

impl Places {
    /// Activates or deactivates a place.
    pub async fn set_active(&self, place_id: crate::integration::PlaceId, active: bool) -> AlpukatResult<Place> {
        let mut place = place(place_id.get()).await?;
        update!(place { active: active }).await?;
        Ok(place)
    }
}
