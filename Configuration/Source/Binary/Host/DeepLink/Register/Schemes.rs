//! # LibraryMountain::Binary::Host::DeepLink::Register::Schemes: schemes to register
//!
//! ## Contract
//!
//! - `Fn() -> Vec<String>`: returns `land` plus the lowercased
//!   `ProductURLProtocol` (default `fiddee`) when it is a valid scheme and not
//!   already present.
//!
//! ## Limits
//!
//! - Does not include `vscode`; no dedupe beyond `land`.

/// Returns the schemes to register: `land` plus the product URL protocol.
pub(super) fn Fn() -> Vec<String> {

	let mut Schemes = vec!["land".to_string()];

	let Product = crate::LandFixTier::Resolve("ProductUrlProtocol")
		.unwrap_or_else(|| "fiddee".to_string());

	let Product = Product.trim().to_ascii_lowercase();

	if IsScheme::Fn(&Product) && !Schemes.contains(&Product) {
		Schemes.push(Product);
	}

	Schemes
}

use super::IsScheme;
