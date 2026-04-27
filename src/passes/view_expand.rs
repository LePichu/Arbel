//! Pass 3 — View Expand (Phase 2 stub)
//!
//! In Phase 2 this will rewrite view declarations into split record types
//! and rewrite port lists. Currently a transparent pass.

use crate::SuffixStyle;
use anyhow::Result;

pub fn process(source: &str, _suffix: SuffixStyle) -> Result<String> {
    // TODO Phase 2: rewrite view_declaration → split record pair
    Ok(source.to_string())
}
