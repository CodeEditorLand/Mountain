//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::OpenURI::OpenURIScheme: URI scheme reader
//!
//! ## Contract
//!
//! - `Fn(&str) -> String`: returns the lowercase scheme of a URI string (text
//!   before the first `:`).

/// Returns the lowercase scheme of a URI string (text before the first `:`).
pub fn Fn(URI:&str) -> String {

	URI.splitn(2, ':').next().unwrap_or("").trim().to_lowercase()
}
