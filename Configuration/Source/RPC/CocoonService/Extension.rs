//! # LibraryMountain::RPC::CocoonService::Extension: extension handlers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - Declares `GetAllExtensions`, `GetConfiguration` and `GetExtension`, the
//!   three extension-domain `CocoonService` handler modules.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own extension lookup
//!   and configuration reads.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Lists all scanned extensions.
pub mod GetAllExtensions;

/// Reads a workspace configuration value by section and key.
pub mod GetConfiguration;

/// Retrieves a single scanned extension by identifier.
pub mod GetExtension;
