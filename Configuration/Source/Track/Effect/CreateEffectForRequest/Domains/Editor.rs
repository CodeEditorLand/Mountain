//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Domains::Editor: editor domains
//!
//! ## Contract
//!
//! - Declares `LanguageFeatures`, `Languages`, `Search`, `Keybinding` and
//!   `Diagnostics`, each read from its thin `<Root>/<Name>.rs` router.
//!
//! ## Limits
//!
//! - This router holds no logic; the domain modules own their predicates and
//!   handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Language features effect constructors.
#[path = "../LanguageFeatures.rs"]
pub mod LanguageFeatures;

/// Languages effect constructors.
#[path = "../Languages.rs"]
pub mod Languages;

/// Search effect constructors.
#[path = "../Search.rs"]
pub mod Search;

/// Keybinding effect constructors.
#[path = "../Keybinding.rs"]
pub mod Keybinding;

/// Diagnostics effect constructors.
#[path = "../Diagnostics.rs"]
pub mod Diagnostics;
