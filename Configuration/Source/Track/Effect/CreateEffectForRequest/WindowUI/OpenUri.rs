//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::OpenUri: URI routing helpers
//!
//! ## Contract
//!
//! - `OpenUriScheme::Fn(&str) -> String`: returns the lowercase scheme of a URI
//!   string (text before the first `:`).
//! - `OpenUriText::Fn(&Value) -> Option<String>`: renders a URI-shaped value
//!   (string, URI components object or `{ uri }` wrapper) as a URI string.
//! - `IsExternalOpenScheme::Fn(&str) -> bool`: returns true for schemes
//!   `env.openExternal` sends to the OS opener instead of the editor.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own the URI text and scheme
//!   helpers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// URI scheme reader.
pub mod OpenUriScheme;

/// URI-shaped value renderer.
pub mod OpenUriText;

/// External scheme predicate.
pub mod IsExternalOpenScheme;
