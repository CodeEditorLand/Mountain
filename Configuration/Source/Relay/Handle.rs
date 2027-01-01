//! # LibraryMountain::Relay::Handle: passthrough relay lookup

/// Relays a generated `Passthrough` surface to Cocoon, or `None` when the
/// surface is not a `Passthrough` row.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(Surface: &str, Args: &str) -> Option<Result<String, String>> {
	if crate::Surface::Projection::Surfaces::Rows()
		.iter()
		.find(|Row| Row.Body.Member == Surface)?
		.Body
		.Provider
		!= "Passthrough"
	{
		return None;
	}

	Some(super::Relay::Fn(Surface, Args))
}
