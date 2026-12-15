use crate::error::{AlpukatError, AlpukatResult};

const MAX_KEY_BYTES: usize = 150;

pub(crate) fn normalize_key(value: &str) -> AlpukatResult<String> {
    let key = value.trim();

    if key.is_empty() || key.len() > MAX_KEY_BYTES {
        return Err(AlpukatError::InvalidKey { key: value.to_owned() });
    }

    Ok(key.to_owned())
}
