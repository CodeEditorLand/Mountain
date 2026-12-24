//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Workspace::Uri: workspace URI helpers
//!
//! ## Contract
//!
//! - `UrlFromValue::Fn(&Value) -> Option<url::Url>`: reads a URI-shaped value
//!   (bare string or `UriComponents` object) into a parseable URL.
//!
//! ## Limits
//!
//! - Returns `None` for an unparseable or non-URI value.

/// URI-value parser.
#[path = "Uri/UrlFromValue.rs"]
pub mod UrlFromValue;
