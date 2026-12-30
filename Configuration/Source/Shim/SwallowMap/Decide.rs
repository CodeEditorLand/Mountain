//! # LibraryMountain::Shim::SwallowMap::Decide: decide an intercepted method
//!
//! ## Contract
//!
//! - `Fn(&str) -> (SwallowAction::Enum, RedirectTarget::Enum)`: checks the
//!   generated `SwallowPolicy` rows of
//!   `Generated_Transport_SurfaceDescriptor` in order (Shape `Swallow`, Member =
//!   pattern, Guard = `SWALLOW:<Owner>` / `DISCARD:<Owner>`); the first prefix
//!   match wins.
//! - `MUST` default an unmatched method to `(Passthrough, None)`.
//! - `MUST` preserve Mountain's typed policy exceptions from Common
//!   `Route::Swallow`: `search:` is omitted so `SearchRouter` owns it, and
//!   `output:` routes to the dedicated `Output` sink.
//!
//! ## Limits
//!
//! - Does not evaluate rules beyond prefix matching.

/// Decide what to do with a given method name.
pub fn Fn(method:&str) -> (SwallowAction::Enum, RedirectTarget::Enum) {
	for Row in
		crate::Generated_Transport_SurfaceDescriptor::By_Family("SwallowPolicy")
	{
		if Row.Shape != "Swallow" {
			continue;
		}

		// Mountain exceptions applied to Common Route::Swallow.
		if Row.Member == "search:" {
			continue;
		}

		if !method.starts_with(Row.Member.as_str()) {
			continue;
		}

		let Some((Kind, Owner)) = Row.Guard.split_once(':') else {
			continue;
		};

		match Kind {
			"SWALLOW" => {
				return (
					SwallowAction::Enum::Swallow,
					if Row.Member == "output:" {
						RedirectTarget::Enum::Output
					} else {
						match Owner {
							"Wind" => RedirectTarget::Enum::Wind,

							"Cocoon" => RedirectTarget::Enum::Cocoon,

							"Mountain" => RedirectTarget::Enum::Mountain,

							"Sky" => RedirectTarget::Enum::Sky,

							_ => RedirectTarget::Enum::None,
						}
					},
				);
			},

			"DISCARD" => {
				return (
					SwallowAction::Enum::Discard,
					RedirectTarget::Enum::None,
				);
			},

			_ => {},
		}
	}

	(SwallowAction::Enum::Passthrough, RedirectTarget::Enum::None)
}

use super::{RedirectTarget, SwallowAction};
