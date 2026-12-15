/// A `Result` whose error is [`AlpukatError`].
pub type AlpukatResult<T> = Result<T, AlpukatError>;

/// Why a place operation did not succeed.
#[derive(Clone, Debug, thiserror::Error)]
pub enum AlpukatError {
    /// A key was empty or longer than 150 bytes.
    #[error("invalid key `{key}`")]
    InvalidKey {
        /// The rejected key.
        key: String,
    },
    /// A name was empty or longer than 255 bytes.
    #[error("invalid name `{name}`")]
    InvalidName {
        /// The rejected name.
        name: String,
    },
    /// A kind was empty or longer than 100 bytes.
    #[error("invalid kind `{kind}`")]
    InvalidKind {
        /// The rejected kind.
        kind: String,
    },
    /// A number was outside the allowed range.
    #[error("invalid number {0}")]
    InvalidNumber(i64),
    /// The key already belongs to another place in the same parent.
    #[error("key `{key}` already exists for parent {parent:?}")]
    DuplicateKey {
        /// The duplicate key.
        key: String,
        /// The parent scope.
        parent: Option<i64>,
    },
    /// The number already belongs to another place in the same parent and kind.
    #[error("number {number} already exists for parent {parent:?} and kind `{kind}`")]
    DuplicateNumber {
        /// The parent scope.
        parent: Option<i64>,
        /// The kind scope.
        kind: String,
        /// The duplicate number.
        number: i64,
    },
    /// No place has this ID.
    #[error("place {0} does not exist")]
    PlaceNotFound(i64),
    /// The parent place does not exist.
    #[error("parent place {0} does not exist")]
    ParentNotFound(i64),
    /// The framework failed.
    #[error("the place store failed: {0}")]
    Database(laravel::Error),
}

impl From<laravel::Error> for AlpukatError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}

pub(crate) fn unpack<T>(outcome: laravel::Result<T>) -> AlpukatResult<T> {
    outcome.map_err(|error| {
        if let Some(error) = error.downcast_ref::<AlpukatError>() {
            return error.clone();
        }
        AlpukatError::Database(error)
    })
}
