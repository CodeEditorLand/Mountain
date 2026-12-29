//! # LibraryMountain::Relay::Handle: passthrough relay lookup

/// Relays a generated `Passthrough` surface to Cocoon, or `None` when the
/// surface is not a `Passthrough` row.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(Surface:&str, Args:&str) -> Option<Result<String, String>> {
	if SURFACES.iter().find(|Row| Row.Surface == Surface)?.Provider
		!= "Passthrough"
	{
		return None;
	}

	use crate::Generated::Index::Surfaces::SURFACES;

	Some(super::Relay::Fn(Surface, Args))
}
