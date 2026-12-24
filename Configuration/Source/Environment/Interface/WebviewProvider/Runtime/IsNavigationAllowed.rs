//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::IsNavigationAllowed: fn

use serde_json::{Value, json};
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime,
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct as WebviewState,
	dev_log,
};

/// Returns whether `Url` may navigate the panel `Handle`.
pub(in crate::Environment::Interface::WebviewProvider) fn Fn(
	Webviews:&WebviewState,

	Handle:&str,

	Url:&url::Url,
) -> bool {
	match Url.scheme() {
		"tauri" | "asset" | "ipc" | "data" | "blob" | "about" => true,

		"http" | "https" => {
			match Url.host_str() {
				Some("localhost") | Some("127.0.0.1") | Some("::1") => true,

				_ => false,
			}
		},

		Scheme => {
			Webviews
				.GetRuntime(Handle)
				.map(|Runtime| {
					Runtime
						.CustomProtocols
						.iter()
						.any(|Registered| Registered == Scheme)
				})
				.unwrap_or(false)
		},
	}
}
