use laravel::model::create;

use crate::error::{AlpukatError, AlpukatResult, unpack};
use crate::integration::{parent_option, parent_scope};
use crate::models::Place;
use crate::support::{NewPlace, normalize_key, normalize_kind, normalize_name, normalize_number};

use super::Places;

impl Places {
    /// Creates a place node.
    ///
    /// The key is unique within the same parent. When a number is present, it is
    /// unique within the same parent and kind.
    pub async fn create(&self, input: NewPlace) -> AlpukatResult<Place> {
        let kind = normalize_kind(&input.kind)?;
        let key = normalize_key(&input.key)?;
        let name = normalize_name(&input.name)?;
        let number = normalize_number(input.number)?;
        let parent_id = parent_scope(input.parent_id);

        if let Some(parent) = input.parent_id {
            let exists = unpack(Place::query().filter(Place::id.eq(parent.get())).exists().await)?;
            if !exists {
                return Err(AlpukatError::ParentNotFound(parent.get()));
            }
        }

        let duplicate_key = unpack(
            Place::query()
                .filter(Place::parent_id.eq(parent_id))
                .filter(Place::key.eq(key.as_str()))
                .exists()
                .await,
        )?;
        if duplicate_key {
            return Err(AlpukatError::DuplicateKey {
                key,
                parent: parent_option(parent_id).map(|id| id.get()),
            });
        }

        if let Some(number) = number {
            let duplicate_number = unpack(
                Place::query()
                    .filter(Place::parent_id.eq(parent_id))
                    .filter(Place::kind.eq(kind.as_str()))
                    .filter(Place::number.eq(number))
                    .exists()
                    .await,
            )?;
            if duplicate_number {
                return Err(AlpukatError::DuplicateNumber {
                    parent: parent_option(parent_id).map(|id| id.get()),
                    kind,
                    number,
                });
            }
        }

        unpack(
            create!(Place {
                parent_id,
                kind,
                key,
                name,
                number,
                sort: input.sort,
                active: input.active,
                ..
            })
            .await,
        )
    }
}
