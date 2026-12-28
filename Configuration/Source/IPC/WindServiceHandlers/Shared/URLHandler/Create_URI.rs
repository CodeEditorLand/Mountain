//! # LibraryMountain::IPC::WindServiceHandlers::Shared::URLHandler::Create_URI::Fn: Create_URI

/// Builds a URI string from a URI string or `{ scheme, authority, path,
/// query, fragment }` options.
pub fn Fn(Options:&Value) -> Option<String> {

	match Options {
		Value::String(URI) if !URI.is_empty() => Some(URI.clone()),

		Value::Object(Object) => {
			let Scheme = M!(Object |> Key("scheme") |> Texted)?;

			if Scheme.is_empty() {
				return None;
			}

			let Path = M!(Texted(Object, "path", ""));

			let Query = M!(Texted(Object, "query", ""));

			let Fragment = M!(Texted(Object, "fragment", ""));

			let Authority = M!(Texted(Object, "authority", ""));

			Some(Hosted::URL::Build::Fn(
				Scheme, Authority, Path, Query, Fragment,
			))
		},

		_ => None,
	}
}

use serde_json::{Value, json};

use crate::dev_log;
