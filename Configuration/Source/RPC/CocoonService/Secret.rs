//! # LibraryMountain::RPC::CocoonService::Secret: secret-storage handlers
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
//! - `MUST` delegate each secret-storage RPC entry to its child module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `DeleteSecret`, `GetSecret` and
//!   `StoreSecret` own secret storage.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// DeleteSecret handler: removes a stored secret.
pub mod DeleteSecret;

/// GetSecret handler: retrieves a stored secret.
pub mod GetSecret;

/// StoreSecret handler: stores a secret securely.
pub mod StoreSecret;
