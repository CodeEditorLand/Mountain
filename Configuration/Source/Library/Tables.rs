//! # LibraryMountain::Tables: Rest-fact tables compiled into the binary
//!
//! ## Contract
//!
//! - `AgentDirectories`, `Constants`, `TauriConfig` and `Lifecycle`: each one
//!   `include!`s its generated table from `Configuration/Generated/Rest/`.
//! - `EffectClaims` and `MainThreadOwnership`: projections over the canonical
//!   `Container<SurfaceKind>` rows; no generated table is stored.
//! - `TauriSecurity`: `include!`s the generated Tauri ACL/CSP table from
//!   `Configuration/Generated/Tauri/Security.rs`.
//! - `Walk::Fn::<Table>(Visit)` and `Find::Fn::<Table>(Key, Key_Of)`: generic
//!   wrappers over `FactTable::Contract`.
//! - `MUST NOT` edit the included files by hand: `Build.rs` regenerates them
//!   from `Knowledge.redb`.
//!
//! ## Limits
//!
//! - The tables are only as current as the last `Build.rs` run against
//!   `Knowledge.redb`; an absent store emits empty tables.
//! - Nothing at this level: declaration file; the children own each table and
//!   wrapper.

#[path = "Tables/AgentDirectories.rs"]
pub mod AgentDirectories;

#[path = "Tables/Constants.rs"]
pub mod Constants;

#[path = "Tables/EffectClaims.rs"]
pub mod EffectClaims;

#[path = "Tables/Find.rs"]
pub mod Find;

#[path = "Tables/Lifecycle.rs"]
pub mod Lifecycle;

#[path = "Tables/MainThreadOwnership.rs"]
pub mod MainThreadOwnership;

#[path = "Tables/TauriConfig.rs"]
pub mod TauriConfig;

#[path = "Tables/TauriSecurity.rs"]
pub mod TauriSecurity;

#[path = "Tables/Walk.rs"]
pub mod Walk;
