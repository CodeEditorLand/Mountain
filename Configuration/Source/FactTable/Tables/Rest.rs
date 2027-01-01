//! # LibraryMountain::FactTable::Tables::Rest: Rest-fact table markers
//!
//! ## Contract
//!
//! - `AgentDirectories::RestAgentDirectories`, `Constants::RestConstants`,
//!   `TauriConfig::TauriConfiguration` and `Lifecycle::RestLifecycle`: marker
//!   types implementing `FactTable::Contract::Trait::Trait` for the four direct
//!   Rest-fact tables re-exported from `Tables`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each marker.

pub mod AgentDirectories;

pub mod Constants;

pub mod Lifecycle;

pub mod TauriConfig;
