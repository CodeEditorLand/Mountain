//! # LibraryMountain::RPC::CocoonService::Auth: authentication handlers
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
//! - Declares the authentication domain children: `GetAuthenticationSession`
//!   (session lookup) and `RegisterAuthenticationProvider` (provider
//!   registration).
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own sessions and
//!   providers.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// GetAuthenticationSession handler: retrieves an authentication session for
/// the given provider.
pub mod GetAuthenticationSession;

/// RegisterAuthenticationProvider handler: registers an authentication
/// provider.
pub mod RegisterAuthenticationProvider;
