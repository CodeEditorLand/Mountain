//! # LibraryMountain::Relay::Handle: passthrough relay lookup

/// Relays a generated `Passthrough` surface to Cocoon, or `None` when the
/// surface is not a `Passthrough` row.
#[cfg(feature = "Water_Generated")]
pub fn Fn(Surface:&str, Args:&str) -> Option<Result<String, String>> {
	use crate::Generated::Index::Surfaces::SURFACES;

	if SURFACES.iter().find(|Row| Row.Surface == Surface)?.Provider
		!= "Passthrough"
	{
		return None;
	}

	Some(super::Relay::Fn(Surface, Args))
}
