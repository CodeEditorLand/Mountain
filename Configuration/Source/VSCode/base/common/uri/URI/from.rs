//! # LibraryMountain::VSCode::base::common::uri::URI::from: wire URI parsing
//!
//! ## Contract
//!
//! - `Fn(<URIDTO>) -> Result<Url, Error_Common::Enum>`: parses a URI from a
//!   plain string, an object with `external`, or an object with `scheme` +
//!   `path` (plus optional `authority`, `query`, `fragment`), in that order.
//! - Refuses an unparseable URI or unrecognised shape with
//!   `Error_Common::Enum::InvalidArgument` (mechanism: `Result`/`map_err`).
//! - `SURFACE`: `VSCode/base/common/uri/URI/from` (upstream counterpart:
//!   `vs/base/common/uri.ts` `URI.from` for untrusted components, with
//!   `URI.parse` / `URI.revive` covering the string and `external` wire forms).
//!
//! ## Limits
//!
//! - Does not check that a `file:` path exists; any `url::Url`-parseable scheme
//!   is accepted.
//! - Reconstruction always inserts `://` between scheme and authority+path,
//!   which can misparse schemes without an authority.
//! - The first matching wire shape wins.

use url::Url;
use Common::Error::Common as Error_Common;

/// Surface id of this module in the `VSCode/<module-path>/<Symbol>/<member>`
/// grammar.
pub const SURFACE:&str = "VSCode/base/common/uri/URI/from";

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
/// All three are valid; Mountain accepts whichever arrives.
///
/// # Errors
///
/// Returns `Error_Common::Enum::InvalidArgument` when no shape matches or the
/// URI fails to parse.
pub fn Fn(URIDTO:&serde_json::Value) -> Result<Url, Error_Common::Enum> {
	// 1. Plain string: parse directly.
	match M!(URIDTO |> Str) {
		Some(URIString) => {
			return Url::parse(URIString).map_err(|Error| {
				Error_Common::Enum::InvalidArgument {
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
	match M!(URIDTO |> Key("external") |> Texted) {
		Some(URIString) => {
			return Url::parse(URIString).map_err(|Error| {
				Error_Common::Enum::InvalidArgument {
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
	let Scheme = M!(URIDTO |> Key("scheme") |> Texted);

	let Path = M!(URIDTO |> Key("path") |> Texted);

	match (Scheme, Path) {
		(Some(Scheme), Some(Path)) => {
			let Authority = M!(URIDTO |> Key("authority") |> Texted |> Or(""));

			let Query = M!(URIDTO |> Key("query") |> Texted |> Or(""));

			let Fragment = M!(URIDTO |> Key("fragment") |> Texted |> Or(""));

			let Reconstructed = Hosted::URL::Build::Fn(
				&Scheme, &Authority, &Path, &Query, &Fragment,
			);

			return Url::parse(&Reconstructed).map_err(|Error| {
				Error_Common::Enum::InvalidArgument {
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

	Err(Error_Common::Enum::InvalidArgument {
		ArgumentName:"URIDTO".to_string(),
		Reason:"Expected a URI string, an object with 'external', or an \
		        object with 'scheme' + 'path'"
			.to_string(),
	})
}
