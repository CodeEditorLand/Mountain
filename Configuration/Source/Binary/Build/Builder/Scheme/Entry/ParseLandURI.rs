//! # LibraryMountain::Binary::Build::Builder::Scheme::Entry::ParseLandURI: land:// URI parser
//!
//! ## Contract
//!
//! - `Fn(<URI>) -> Result<(String, String), String>`: splits a `land://` URI
//!   into `(domain, path)`; a URI without the scheme prefix is refused with
//!   `Err(String)`.
//!
//! ## Limits
//!
//! - Path defaults to `/` when absent; the domain is not validated further.

/// Parse a land:// URI to extract domain and path
///
/// # Parameters
///
/// - `uri`: The land:// URI (e.g., "land://code.editor.land/path/to/resource")
///
/// # Returns
///
/// A tuple of (domain, path) where:
/// - domain: "code.editor.land"
/// - path: "/path/to/resource"
///
/// # Examples
///
/// ```rust
/// # use LibraryMountain::Binary::Build::Builder::Scheme::Entry::ParseLandURI::Fn;
/// let (domain, path) =
/// 	Fn("land://code.editor.land/api/status").unwrap();
/// assert_eq!(domain, "code.editor.land");
/// assert_eq!(path, "/api/status");
/// ```
///
/// # Errors
///
/// Returns `Err` when the URI lacks the `land://` prefix.
pub fn Fn(uri:&str) -> Result<(String, String), String> {

	// Remove the land:// prefix
	let without_scheme = uri
		.strip_prefix("land://")
		.ok_or_else(|| format!("Invalid land:// URI: {}", uri))?;

	// Split into domain and path
	let parts:Vec<&str> = without_scheme.splitn(2, '/').collect();

	let domain = parts
		.get(0)
		.ok_or_else(|| format!("No domain in URI: {}", uri))?
		.to_string();

	let path = if parts.len() > 1 {
		format!("/{}", parts[1])
	} else {
		"/".to_string()
	};

	dev_log!(
		"lifecycle",

		"[Scheme] Parsed URI: {} -> domain={}, path={}",

		uri,

		domain,

		path
	);

	Ok((domain, path))
}

use crate::dev_log;
