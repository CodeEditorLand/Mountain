//! # LibraryMountain::RPC::Cocoon::CocoonService::Auth: authentication handlers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. `GetAuthenticationSession` is retained
//!   because the generated `Cocoon/Source/Protocol/Generated/ReverseRoutes.ts`
//!   names it as the provenance source for `ExtHostAuthentication$getSession`;
//!   `RegisterAuthenticationProvider` was removed with the other unreachable
//!   typed handlers.
//!
//! ## Contract
//!
//! - Declares the authentication domain child `GetAuthenticationSession`
//!   (session lookup).
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns session lookup.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// GetAuthenticationSession handler: retrieves an authentication session for
/// the given provider.
pub mod GetAuthenticationSession;
