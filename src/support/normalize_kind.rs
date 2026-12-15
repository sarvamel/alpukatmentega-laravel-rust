use crate::error::{AlpukatError, AlpukatResult};

const MAX_KIND_BYTES: usize = 100;

pub(crate) fn normalize_kind(value: &str) -> AlpukatResult<String> {
    let kind = value.trim().to_ascii_lowercase();

    if kind.is_empty() || kind.len() > MAX_KIND_BYTES {
        return Err(AlpukatError::InvalidKind { kind: value.to_owned() });
    }

    Ok(kind)
}
