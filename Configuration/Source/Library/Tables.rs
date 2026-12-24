//! # LibraryMountain::Tables: Rest-fact tables compiled into the binary
//!
//! ## Contract
//!
//! - `AgentDirectories`, `Constants`, `TauriConfig`, `Lifecycle` and
//!   `EffectClaims`: each one `include!`s its generated table from
//!   `Configuration/Generated/Rest/`.
//! - `Walk::Fn::<Table>(Visit)` and `Find::Fn::<Table>(Key, Key_Of)`:
//!   generic wrappers over `FactTable::Contract`.
//! - `MUST NOT` edit the included files by hand: `Build.rs` regenerates them
//!   from `Knowledge.redb`.
//!
//! ## Limits
//!
//! - The tables are only as current as the last `Build.rs` run against
//!   `Knowledge.redb`; an absent store emits empty tables.
//! - Nothing at this level: declaration file; the children own each table and
//!   wrapper.

pub mod AgentDirectories;
pub mod Constants;
pub mod EffectClaims;
pub mod Find;
pub mod Lifecycle;
pub mod TauriConfig;
pub mod Walk;
