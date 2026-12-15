use crate::error::{AlpukatError, AlpukatResult};

pub(crate) fn normalize_number(value: Option<i64>) -> AlpukatResult<Option<i64>> {
    let Some(number) = value else {
        return Ok(None);
    };

    if number <= 0 {
        return Err(AlpukatError::InvalidNumber(number));
    }

    Ok(Some(number))
}
