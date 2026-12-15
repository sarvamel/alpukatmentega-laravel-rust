use crate::error::{AlpukatResult, unpack};
use crate::integration::{PlaceId, parent_scope};
use crate::models::Place;
use crate::support::{normalize_key, normalize_kind};

use super::Places;

impl Places {
    /// Finds a place by ID.
    pub async fn find(&self, place_id: PlaceId) -> AlpukatResult<Option<Place>> {
        unpack(Place::query().filter(Place::id.eq(place_id.get())).first().await)
    }

    /// Finds a place by key within a parent scope.
    pub async fn find_by_key(&self, parent_id: Option<PlaceId>, key: &str) -> AlpukatResult<Option<Place>> {
        let key = normalize_key(key)?;
        unpack(
            Place::query()
                .filter(Place::parent_id.eq(parent_scope(parent_id)))
                .filter(Place::key.eq(key.as_str()))
                .first()
                .await,
        )
    }

    /// Lists direct children in display order.
    pub async fn children(&self, parent_id: Option<PlaceId>) -> AlpukatResult<Vec<Place>> {
        unpack(
            Place::query()
                .filter(Place::parent_id.eq(parent_scope(parent_id)))
                .order_by(Place::sort)
                .order_by(Place::id)
                .get()
                .await,
        )
    }

    /// Lists direct children of one kind in display order.
    pub async fn children_of_kind(&self, parent_id: Option<PlaceId>, kind: &str) -> AlpukatResult<Vec<Place>> {
        let kind = normalize_kind(kind)?;
        unpack(
            Place::query()
                .filter(Place::parent_id.eq(parent_scope(parent_id)))
                .filter(Place::kind.eq(kind.as_str()))
                .order_by(Place::sort)
                .order_by(Place::id)
                .get()
                .await,
        )
    }
}
