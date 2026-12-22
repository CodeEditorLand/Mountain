//! # LibraryMountain::RPC::CocoonService::Auth: authentication handlers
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
