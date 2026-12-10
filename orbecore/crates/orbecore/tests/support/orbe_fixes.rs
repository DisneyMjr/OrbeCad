//! OrbeCad's fix preset (`core::fixes()` in OrbeCad's `crates/smlib/src/core.rs`): every
//! `UpstreamFixes` flag on. A fix that is broken is fixed or removed in orbecore, never held
//! off in OrbeCad.
//!
//! Other crates' tests include this file by path (`#[path]`), each using part of it.
#![allow(dead_code)] // a test helper

use orbecore::kernel::UpstreamFixes;

/// Every `UpstreamFixes` flag on, as OrbeCad runs.
pub fn orbe_fixes() -> UpstreamFixes {
    UpstreamFixes::all()
}

/// The names of the flags [`orbe_fixes`] turns on, sorted by name (as
/// `UpstreamFixes::NAMES`).
pub fn orbe_fix_names() -> Vec<&'static str> {
    orbe_fixes()
        .flags()
        .filter(|&(_, on)| on)
        .map(|(name, _)| name)
        .collect()
}
