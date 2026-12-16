//! # URI Parsing Utilities
//!
//! Functions for parsing and converting URI/URL representations.

use url::Url;
use CommonLibrary::Error::Common;

/// Parses a `serde_json::Value` into a `Url`, accepting three wire formats:
/// - A plain URI string (e.g., `"file:///path/to/file"`)
/// - A VS Code `URIComponents` object with an `"external"` convenience field
/// - A legacy `{ scheme, authority, path, query, fragment }` object without the
///   `external` convenience field.
///
/// Cocoon's wire shapes vary by call site:
///   - `Diagnostic.Set` and a few others send the URI as a plain string (the
///     canonical form returned by `URI.toString()`).
///   - `MainThread*` boundaries send the `{scheme, authority, path, query,
///     fragment, external}` object that vs/base/common/uri.ts emits via
///     `URI.toJSON()`.
///   - Some legacy paths send `{scheme, path}` with no `external`.
///
/// All three are valid; Mountain accepts whichever arrives. Without this the
/// Diagnostic.Set call from `vscode.languages.createDiagnosticCollection().set`
/// trips the breaker after 5 publishes and silences every linter / compiler
/// across all language extensions.
pub fn Fn(URIDTO:&serde_json::Value) -> Result<Url, Common::Enum> {
	// 1. Plain string: parse directly.
	match URIDTO.as_str() {
		Some(URIString) => {
			return Url::parse(URIString).map_err(|Error| {
				Common::Enum::InvalidArgument {
					ArgumentName:"URIDTO".to_string(),
					Reason:format!(
						"Failed to parse URI string '{}': {}",
						URIString, Error
					),
				}
			});
		},

		None => {},
	}

	// 2. Object with `external` field (VS Code's URIComponents).
	match URIDTO.get("external").and_then(serde_json::Value::as_str) {
		Some(URIString) => {
			return Url::parse(URIString).map_err(|Error| {
				Common::Enum::InvalidArgument {
					ArgumentName:"URIDTO.external".to_string(),
					Reason:format!(
						"Failed to parse URI string '{}': {}",
						URIString, Error
					),
				}
			});
		},

		None => {},
	}

	// 3. Object with scheme/authority/path - reconstruct the URI string.
	let Scheme = URIDTO.get("scheme").and_then(serde_json::Value::as_str);

	let Path = URIDTO.get("path").and_then(serde_json::Value::as_str);

	match (Scheme, Path) {
		(Some(Scheme), Some(Path)) => {
			let Authority = URIDTO
				.get("authority")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("");

			let Query = URIDTO
				.get("query")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("");

			let Fragment = URIDTO
				.get("fragment")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("");

			let mut Reconstructed =
				format!("{}://{}{}", Scheme, Authority, Path);

			if !Query.is_empty() {
				Reconstructed.push('?');

				Reconstructed.push_str(Query);
			}

			if !Fragment.is_empty() {
				Reconstructed.push('#');

				Reconstructed.push_str(Fragment);
			}

			return Url::parse(&Reconstructed).map_err(|Error| {
				Common::Enum::InvalidArgument {
					ArgumentName:"URIDTO".to_string(),
					Reason:format!(
						"Failed to parse reconstructed URI '{}': {}",
						Reconstructed, Error
					),
				}
			});
		},

		_ => {},
	}

	Err(Common::Enum::InvalidArgument {
		ArgumentName:"URIDTO".to_string(),
		Reason:"Expected a URI string, an object with 'external', or an \
		        object with 'scheme' + 'path'"
			.to_string(),
	})
}
