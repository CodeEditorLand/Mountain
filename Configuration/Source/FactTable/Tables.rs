//! # LibraryMountain::FactTable::Tables: Rest-fact table markers
//!
//! ## Contract
//!
//! - `Rest`: `AgentDirectories`, `Constants`, `TauriConfig`, `Lifecycle` and
//!   `EffectClaims` markers for the five direct Rest-fact tables.
//! - `Generated`: `Freezes`, `Commands`, `Environment` and `Terminals` markers
//!   for the other compiled `Generated/Rest` tables that expose a row slice.
//! - `MUST` borrow every row from its generated store.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each marker.

pub mod Generated;

pub mod Rest;
