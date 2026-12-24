//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Domains::Runtime: runtime domains
//!
//! ## Contract
//!
//! - Declares `Shim` and `Debug`, each read from its thin `<Root>/<Name>.rs`
//!   router. `MainThread` stays a direct child of `CreateEffectForRequest`
//!   because it owns its own `MainThread/` child modules.
//!
//! ## Limits
//!
//! - This router holds no logic; the domain modules own their predicates and
//!   handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Shim interception layer - gets first crack at every gRPC method.
#[path = "../Shim.rs"]
pub mod Shim;

/// Debug effect constructors.
#[path = "../Debug.rs"]
pub mod Debug;
