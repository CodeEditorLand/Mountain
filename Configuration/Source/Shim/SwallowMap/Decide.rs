//! # LibraryMountain::Shim::SwallowMap::Decide: decide an intercepted method
//!
//! ## Contract
//!
//! - `Fn(&str) -> (SwallowAction::SwallowMapSwallowAction,
//!   RedirectTarget::SwallowMapRedirectTarget)`: checks the generated
//!   `SwallowPolicy` rows of `Generated_Transport_SurfaceDescriptor` in order
//!   (Shape `Swallow`, Member = pattern, Guard = `SWALLOW:<Owner>` /
//!   `DISCARD:<Owner>`); the first prefix match wins.
//! - `MUST` default an unmatched method to `(Passthrough, None)`.
//! - `MUST` preserve Mountain's typed policy exceptions from Common
//!   `Route::Swallow`: `search:` is omitted so `SearchRouter` owns it, and
//!   `output:` routes to the dedicated `Output` sink.
//!
//! ## Limits
//!
//! - Does not evaluate rules beyond prefix matching.

/// Decide what to do with a given method name.
pub fn Fn(
	method: &str,
) -> (
	SwallowAction::SwallowMapSwallowAction,
	RedirectTarget::SwallowMapRedirectTarget,
) {
	for Row in
		crate::Generated_Transport_SurfaceDescriptor::By_Family("SwallowPolicy")
	{
		if Row.Body.Shape != "Swallow" {
			continue;
		}

		// Mountain exceptions applied to Common Route::Swallow.
		if Row.Body.Member == "search:" {
			continue;
		}

		if !method.starts_with(Row.Body.Member.as_str()) {
			continue;
		}

		let Some((Kind, Owner)) = Row.Body.Guard.split_once(':') else {
			continue;
		};

		match Kind {
			"SWALLOW" => {
				return (
					SwallowAction::SwallowMapSwallowAction::Swallow,
					if Row.Body.Member == "output:" {
						RedirectTarget::SwallowMapRedirectTarget::Output
					} else {
						match Owner {
							"Wind" => RedirectTarget::SwallowMapRedirectTarget::Wind,

							"Cocoon" => RedirectTarget::SwallowMapRedirectTarget::Cocoon,

							"Mountain" => RedirectTarget::SwallowMapRedirectTarget::Mountain,

							"Sky" => RedirectTarget::SwallowMapRedirectTarget::Sky,

							_ => RedirectTarget::SwallowMapRedirectTarget::None,
						}
					},
				);
			},

			"DISCARD" => {
				return (
					SwallowAction::SwallowMapSwallowAction::Discard,
					RedirectTarget::SwallowMapRedirectTarget::None,
				);
			},

			_ => {},
		}
	}

	(
		SwallowAction::SwallowMapSwallowAction::Passthrough,
		RedirectTarget::SwallowMapRedirectTarget::None,
	)
}

use super::{RedirectTarget, SwallowAction};
