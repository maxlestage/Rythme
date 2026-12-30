//! In a page, no package comes or goes: nothing to sign, nothing to check.

use std::path::Path;

pub fn is_key(_: &str) -> bool {
    true
}

pub fn signed_by(_: &Path) -> Result<Option<String>, String> {
    Ok(None)
}
