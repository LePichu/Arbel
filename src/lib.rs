//! arbel — VHDL 2019 → 2008 transpiler library.
//!
//! Pipeline:
//!   Pass 1 — Conditional analysis filter (pre-AST, raw line stream)
//!   Pass 2 — View Collect (future: populate ViewRegistry)
//!   Pass 3 — View Expand (future: rewrite view ports)
//!   Pass 4 — Converse Resolution (future: handle 'converse aliases)
//!   Emitter — identity / CST-preserving rewriter

pub mod highlight;
pub mod passes;

use anyhow::Result;
use std::collections::HashMap;

/// Controls the naming suffix used for split record types generated from views.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum SuffixStyle {
    /// `_fwd` / `_rev`  (default)
    #[value(name = "fwd-rev")]
    FwdRev,
    /// `_m2s` / `_s2m`  (master-to-slave / slave-to-master)
    #[value(name = "m2s-s2m")]
    M2sS2m,
}

impl SuffixStyle {
    pub fn forward(&self) -> &'static str {
        match self {
            SuffixStyle::FwdRev => "_fwd",
            SuffixStyle::M2sS2m => "_m2s",
        }
    }
    pub fn reverse(&self) -> &'static str {
        match self {
            SuffixStyle::FwdRev => "_rev",
            SuffixStyle::M2sS2m => "_s2m",
        }
    }
}

/// Options controlling the transpilation pipeline.
#[derive(Debug, Clone)]
pub struct TranspileOptions {
    /// `--define KEY=VALUE` pairs for conditional analysis.
    pub defines: HashMap<String, String>,
    /// Suffix style for split record/port names from view expansion.
    pub suffix_style: SuffixStyle,
    /// If true, validate only; return empty string on success.
    pub check_only: bool,
}

impl Default for TranspileOptions {
    fn default() -> Self {
        Self {
            defines: HashMap::new(),
            suffix_style: SuffixStyle::FwdRev,
            check_only: false,
        }
    }
}

/// Run the full transpilation pipeline on `source`.
///
/// Returns the transformed VHDL-2008 source text.
pub fn transpile(source: &str, opts: &TranspileOptions) -> Result<String> {
    let after_cond = passes::conditional::process(source, &opts.defines)?;

    let after_views = passes::view_collect::process(&after_cond)?;
    let after_expand = passes::view_expand::process(&after_views, opts.suffix_style)?;
    let after_converse = passes::converse::process(&after_expand)?;

    Ok(after_converse)
}
