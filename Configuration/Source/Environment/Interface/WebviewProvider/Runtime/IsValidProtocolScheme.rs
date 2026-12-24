//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::IsValidProtocolScheme: fn

use serde_json::{Value, json};
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewRuntime::Struct as WebviewRuntime,
	ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct as WebviewState,
	dev_log,
};

/// Returns whether `Scheme` is a valid, non-reserved custom protocol scheme.
pub(in crate::Environment::Interface::WebviewProvider) fn Fn(Scheme:&str) -> bool {
	if Scheme.is_empty() || Scheme.len() > 32 {
		return false;
	}

	let mut Characters = Scheme.chars();

	match Characters.next() {
		Some(First) if First.is_ascii_lowercase() => {},

		_ => return false,
	}

	if !Characters.all(|Character| {
		Character.is_ascii_lowercase()
			|| Character.is_ascii_digit()
			|| Character == '+'
			|| Character == '-'
			|| Character == '.'
	}) {
		return false;
	}

	!matches!(
		Scheme,
		"http"
			| "https"
			| "tauri"
			| "asset"
			| "ipc"
			| "data"
			| "blob"
			| "about"
			| "file"
	)
}
