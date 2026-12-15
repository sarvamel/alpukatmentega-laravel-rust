use crate::error::{AlpukatError, AlpukatResult};

const MAX_NAME_BYTES: usize = 255;

pub(crate) fn normalize_name(value: &str) -> AlpukatResult<String> {
    let name = value.trim();

    if name.is_empty() || name.len() > MAX_NAME_BYTES {
        return Err(AlpukatError::InvalidName { name: value.to_owned() });
    }

    Ok(name.to_owned())
}
