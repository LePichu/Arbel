//! Pass 2 — View Collect (Phase 2 stub)
//!
//! In Phase 2 this will walk the CST and populate a ViewRegistry.
//! Currently it is a transparent pass: the source is returned unchanged.

use anyhow::Result;

pub fn process(source: &str) -> Result<String> {
    // TODO Phase 2: parse view_declaration nodes, build ViewRegistry
    Ok(source.to_string())
}
