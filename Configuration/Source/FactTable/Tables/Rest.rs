//! # LibraryMountain::FactTable::Tables::Rest: Rest-fact table markers
//!
//! ## Contract
//!
//! - `AgentDirectories::Struct`, `Constants::Struct`, `TauriConfig::Struct`,
//!   `Lifecycle::Struct` and `EffectClaims::Struct`: marker types implementing
//!   `FactTable::Contract::Trait::Trait` for the five direct Rest-fact tables
//!   re-exported from `Tables`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each marker.

pub mod AgentDirectories;

pub mod Constants;

pub mod EffectClaims;

pub mod Lifecycle;

pub mod TauriConfig;
