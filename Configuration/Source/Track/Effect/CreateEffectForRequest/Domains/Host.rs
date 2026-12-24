//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Domains::Host: host domains
//!
//! ## Contract
//!
//! - Declares `Secrets`, `Clipboard`, `NativeHost`, `Grove`, `Git` and
//!   `Authentication`, each read from its thin `<Root>/<Name>.rs` router.
//!
//! ## Limits
//!
//! - This router holds no logic; the domain modules own their predicates and
//!   handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Secrets effect constructors.
#[path = "../Secrets.rs"]
pub mod Secrets;

/// Clipboard effect constructors.
#[path = "../Clipboard.rs"]
pub mod Clipboard;

/// Native host effect constructors.
#[path = "../NativeHost.rs"]
pub mod NativeHost;

/// Grove service registry effect constructors.
#[path = "../Grove.rs"]
pub mod Grove;

/// Git effect constructors.
#[path = "../Git.rs"]
pub mod Git;

/// Authentication effect constructors.
#[path = "../Authentication.rs"]
pub mod Authentication;
