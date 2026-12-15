use laravel::model::model;
use laravel::time::Timestamp;

/// A place or location node in a generic physical structure tree.
#[model(table = "alpukatmentega_places")]
pub struct Place {
    /// The primary key.
    pub id: i64,
    /// The parent place ID scope, or `0` for a root node.
    #[default]
    pub parent_id: i64,
    /// The normalized place kind.
    pub kind: String,
    /// The stable key within the parent scope.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The optional number within the same parent and kind.
    pub number: Option<i64>,
    /// The display order.
    #[default]
    pub sort: i64,
    /// Whether the place can be used.
    #[default]
    pub active: bool,
    /// When the place was created.
    pub created_at: Timestamp,
    /// When the place was last updated.
    pub updated_at: Timestamp,
}
