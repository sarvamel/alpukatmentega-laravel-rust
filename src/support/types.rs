use crate::integration::PlaceId;

/// Input for creating a place.
#[derive(Clone, Debug)]
pub struct NewPlace {
    /// The parent place, or `None` for a root node.
    pub parent_id: Option<PlaceId>,
    /// The place kind, normalized to lowercase.
    pub kind: String,
    /// The stable key within the parent scope.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The optional number within the same parent and kind.
    pub number: Option<i64>,
    /// The display order.
    pub sort: i64,
    /// Whether the place can be used.
    pub active: bool,
}
