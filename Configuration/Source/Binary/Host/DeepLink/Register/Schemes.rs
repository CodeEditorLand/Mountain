//! # LibraryMountain::Binary::Host::DeepLink::Register::Schemes: schemes to register
//!
//! ## Contract
//!
//! - `Fn() -> Vec<String>`: returns `land` plus the lowercased
//!   `ProductURLProtocol` (default: the generated `ProductURLProtocol`
//!   identity) when it is a valid scheme and not already present.
//!
//! ## Limits
//!
//! - Does not include `vscode`; no dedupe beyond `land`.

/// Returns the schemes to register: `land` plus the product URL protocol.
pub(crate) fn Fn() -> Vec<String> {

	let mut Schemes =
		vec![Common::Generated::URISchemeRegistry::Land.to_string()];

	let Product = crate::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity::Resolve("urlProtocol")
		.unwrap_or_else(|| {
			Common::Generated::ProductIdentity::ProductURLProtocol.to_string()
		});

	let Product = Product.trim().to_ascii_lowercase();

	if IsScheme::Fn(&Product) && !Schemes.contains(&Product) {
		Schemes.push(Product);
	}

	Schemes
}

use super::IsScheme;
