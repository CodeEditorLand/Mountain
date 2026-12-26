//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::IsNavigationAllowed: fn

/// Returns whether `URL` may navigate the panel `Handle`.
pub(crate) fn Fn(Webviews:&WebviewState, Handle:&str, URL:&url::Url) -> bool {

	match URL.scheme() {
		"tauri" | "asset" | "ipc" | "data" | "blob" | "about" => true,

		"http" | "https" => {
			match URL.host_str() {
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

use serde_json::{Value, json};

use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::{
		WebviewRuntime::Struct as WebviewRuntime,
		WebviewState::Struct as WebviewState,
	},
	dev_log,
};
