//! # LibraryMountain::Tile::Layer::Dispatch: runtime tile call boundary

/// The runtime call boundary used by the IPC/RPC handlers.
///
/// Under `Surface_Generated` this is
/// `ProviderLookup::Native::Handle::Fn(Surface, Args)` (the full registry
/// precedence: manual tile -> `RPC::Family` -> Override -> Generated `Native`
/// replay -> `Relay` `Passthrough` fallback). Without the generated tree it
/// falls back to `Handle` (manual tiles) and `Relay::Relay`.
pub fn Fn(Surface:&str, Args:&str) -> Result<String, String> {

	#[cfg(feature = "Telemetry")]
	let DispatchStart = crate::Diagnostics::NowNano::Fn();

	let Outcome = {
		#[cfg(feature = "Surface_Generated")]
		{
			crate::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
				Surface, Args,
			)
		}

		#[cfg(not(feature = "Surface_Generated"))]
		{
			if let Some(Result) = super::Handle::Fn(Surface, Args) {
				Result
			} else {
				crate::Relay::Relay::Fn(Surface, Args)
			}
		}
	};

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::MountainTileDispatch.ID(),

		DispatchStart,

		&[
			(
				Common::Generated::TelemetrySchema::OTelAttributes::TileSurface,

				Surface
			),

			(
				Common::Generated::TelemetrySchema::OTelAttributes::TileOutcome,

				if Outcome.is_ok() { "ok" } else { "err" }
			),
		]
	);

	Outcome
}
