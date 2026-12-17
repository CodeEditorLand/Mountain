//! # Mountain::RPC::CocoonService::Auth: authentication handlers
//!
//! ## What this is
//!
//! Authentication domain handlers for `CocoonService`:
//! `GetAuthenticationSession::Fn` and `RegisterAuthenticationProvider::Fn`;
//! it declares both children and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   sessions.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// GetAuthenticationSession handler: retrieves an authentication session for
/// the given provider.
pub mod GetAuthenticationSession;

/// RegisterAuthenticationProvider handler: registers an authentication
/// provider.
pub mod RegisterAuthenticationProvider;
