//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Components::Components: builds URI components from a URI string; a string without a parseable scheme yields an empty-scheme object

/// Builds URI components from a URI string; a string without a parseable
/// scheme yields an empty-scheme object.
pub fn Fn(Text: &str) -> Value {
	let Trimmed = Text.trim();

	match url::Url::parse(Trimmed) {
		Ok(Parsed) => {
			let mut Authority = String::new();

			if !Parsed.username().is_empty() {
				Authority.push_str(Parsed.username());

				if let Some(Password) = Parsed.password() {
					Authority.push(':');

					Authority.push_str(Password);
				}

				Authority.push('@');
			}

			Authority.push_str(Parsed.host_str().unwrap_or(""));

			if let Some(Port) = Parsed.port() {
				Authority.push(':');

				Authority.push_str(&Port.to_string());
			}

			json!({
				"authority": Authority,
				"fragment": crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					Parsed.fragment().unwrap_or("")
				),
				"path": crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					Parsed.path()
				),
				"query": crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					Parsed.query().unwrap_or("")
				),
				"scheme": Parsed.scheme(),
			})
		},

		Err(_) => {
			// Fallback: split scheme:rest manually so an unusual scheme that
			// url refuses still reaches the ext host with its components.
			// Must preserve query and fragment from non-standard URIs like
			// git:/path/file.ts?ref=HEAD (single slash after scheme).
			match Trimmed.split_once(':') {
				Some((Scheme, Rest)) => {
					// Extract fragment and query before splitting
					// authority/path
					let (RestNoFrag, Fragment) = match Rest.split_once('#') {
						Some((Before, After)) => (Before, After.to_string()),

						None => (Rest, String::new()),
					};

					let (RestNoQuery, Query) = match RestNoFrag.split_once('?')
					{
						Some((Before, After)) => (Before, After.to_string()),

						None => (RestNoFrag, String::new()),
					};

					let (Authority, Path) = match RestNoQuery.strip_prefix("//")
					{
						Some(AfterAuthority) => {
							match AfterAuthority.split_once('/') {
								Some((Host, Tail)) => {
									(Host.to_string(), format!("/{Tail}"))
								},

								None => {
									(AfterAuthority.to_string(), String::new())
								},
							}
						},

						None => (String::new(), RestNoQuery.to_string()),
					};

					json!({
						"authority": Authority,
						"fragment": Fragment,
						"path": Path,
						"query": Query,
						"scheme": Scheme.to_ascii_lowercase(),
					})
				},

				None => {
					json!({
						"authority": "",
						"fragment": "",
						"path": Trimmed,
						"query": "",
						"scheme": "",
					})
				},
			}
		},
	}
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
