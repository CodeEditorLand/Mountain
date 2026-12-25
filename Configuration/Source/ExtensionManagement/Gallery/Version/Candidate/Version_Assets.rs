//! # LibraryMountain::ExtensionManagement::Gallery::Version::Candidate::Version_Assets: Version_Assets

/// The signature URL and core-translation `(locale, url)` assets of one raw
/// registry row's `files` map (or top-level `signature`).
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Row:&Value,
) -> (String, Vec<(String, String)>) {
	let mut Signature = String::new();

	let mut Translations:Vec<(String, String)> = Vec::new();

	let Url_Of = |Each:&Value| {
		Each.as_str().map(str::to_string).or_else(|| {
			Each.get("source").and_then(Value::as_str).map(str::to_string)
		})
	};

	if let Some(Files) = Row.get("files").and_then(Value::as_object) {
		for (Key, Each) in Files {
			let Some(Url) = Url_Of(Each) else {
				continue;
			};

			if Url.is_empty() {
				continue;
			}

			if Key == "signature"
				|| Key == "Microsoft.VisualStudio.Services.VsixSignature"
			{
				Signature = Url;
			} else if let Some(Locale) =
				Key.strip_prefix("Microsoft.VisualStudio.Code.Translation.")
			{
				Translations.push((Locale.to_uppercase(), Url));
			}
		}

		if let Some(Value::Object(Map)) = Files.get("translations") {
			for (Locale, Each) in Map {
				if let Some(Url) = Url_Of(Each) {
					if !Url.is_empty() {
						Translations.push((Locale.to_uppercase(), Url));
					}
				}
			}
		}
	}

	if Signature.is_empty() {
		if let Some(Url) = Row.get("signature").and_then(Value::as_str) {
			if !Url.is_empty() {
				Signature = Url.to_string();
			}
		}
	}

	(Signature, Translations)
}

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};
