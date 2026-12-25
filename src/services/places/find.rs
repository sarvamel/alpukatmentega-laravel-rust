use crate::error::{AlpukatError, AlpukatResult, unpack};
use crate::integration::{PlaceId, parent_scope};
use crate::models::Place;
use crate::support::{normalize_key, normalize_kind};

use super::Places;

impl Places {
    /// Finds a place by ID.
    pub async fn find(&self, place_id: PlaceId) -> AlpukatResult<Option<Place>> {
        unpack(Place::query().filter(Place::id.eq(place_id.get())).first().await)
    }

    /// Finds a place by ID, locking its row for update.
    ///
    /// Call inside a transaction: the lock is held until that transaction
    /// ends, so a later check under the same transaction sees a stable row.
    /// Returns `None` when the ID does not exist.
    pub async fn find_for_update(&self, place_id: PlaceId) -> AlpukatResult<Option<Place>> {
        unpack(
            Place::query()
                .filter(Place::id.eq(place_id.get()))
                .lock_for_update()
                .first()
                .await,
        )
    }

    /// Locks several places by ID in ascending ID order.
    ///
    /// Duplicate IDs are locked once. Every ID must exist: the first missing
    /// ID in ascending order returns [`AlpukatError::PlaceNotFound`] and no
    /// places are returned, so callers never proceed on a partial lock set.
    /// Ascending order is the deadlock-avoidance rule for callers that lock
    /// overlapping sets inside one transaction. Returns the places in
    /// ascending ID order; an empty input returns an empty list.
    pub async fn lock_by_ids(&self, place_ids: &[PlaceId]) -> AlpukatResult<Vec<Place>> {
        let mut ids: Vec<PlaceId> = place_ids.to_vec();
        ids.sort();
        ids.dedup();

        let mut places = Vec::with_capacity(ids.len());
        for id in ids {
            let place = self
                .find_for_update(id)
                .await?
                .ok_or(AlpukatError::PlaceNotFound(id.get()))?;
            places.push(place);
        }

        Ok(places)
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
