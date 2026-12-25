//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Workspace::URI: workspace URI helpers
//!
//! ## Contract
//!
//! - `URLFromValue::Fn(&Value) -> Option<url::Url>`: reads a URI-shaped value
//!   (bare string or `URIComponents` object) into a parseable URL.
//!
//! ## Limits
//!
//! - Returns `None` for an unparseable or non-URI value.

/// URI-value parser.
#[path = "URI/URLFromValue.rs"]
pub mod URLFromValue;
