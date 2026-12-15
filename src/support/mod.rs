//! Small shared functions and the package's input and value types.

mod normalize_key;
mod normalize_kind;
mod normalize_name;
mod number;
mod types;

pub(crate) use normalize_key::normalize_key;
pub(crate) use normalize_kind::normalize_kind;
pub(crate) use normalize_name::normalize_name;
pub(crate) use number::normalize_number;
pub use types::NewPlace;
