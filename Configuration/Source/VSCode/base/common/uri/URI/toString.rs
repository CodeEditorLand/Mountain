//! # LibraryMountain::VSCode::base::common::uri::URI::toString: render a URI payload as its external string form
//!
//! ## Contract
//!
//! - `Fn(<Components>) -> String`: renders a decoded URI payload (`{scheme,
//!   authority, path, query, fragment}`) the way VS Code's `URI.toString()`
//!   does (`uri.ts:386-388`, `_asFormatted` at `uri.ts:673-742`):
//!   - `scheme:` is emitted verbatim; `//` is emitted when the authority is
//!     non-empty or the scheme is `file`;
//!   - authority userinfo (`user[:password]@`) is encoded per component, the
//!     host is lowercased and the port (after the last `:`) is kept verbatim;
//!   - an upper-case drive letter in a leading `/X:` (or `X:`) path segment is
//!     lowercased for every scheme except `http`/`https` (case-insensitive);
//!   - path, query and fragment are percent-encoded with VS Code's
//!     `encodeURIComponentFast`: unreserved `A-Za-z0-9-._~`, `/` inside a path
//!     and `[` `]` `:` inside an authority stay literal; reserved characters
//!     use the RFC 3986 table (`:` -> `%3A`, `/` -> `%2F`, `?` -> `%3F`, ...);
//!     every other character is UTF-8 percent-encoded in upper-case hex.
//! - `Fn_With(<Components>, SkipEncoding) -> String`: `SkipEncoding = true`
//!   mirrors `URI.toString(true)`: only `?` and `#` are encoded in path,
//!   authority and query (`encodeURIComponentMinimal`), while the fragment is
//!   emitted raw. Normal encoding is unaffected by any cached form.
//! - `Surface::Const`: `VSCode/base/common/uri/URI/toString` (upstream
//!   counterpart: `vs/base/common/uri.ts` `URI.toString`, `_asFormatted`,
//!   `encodeURIComponentFast`, `encodeURIComponentMinimal`).
//!
//! ## Limits
//!
//! - Operates on the decoded payload Land stores; it does not hold the
//!   renderer's cached `external` string. Missing or non-string fields render
//!   as empty.
//! - Lone UTF-16 surrogates cannot be represented in a Rust `str` and are
//!   therefore never percent-encoded; all valid Unicode is encoded as UTF-8
//!   bytes like `encodeURIComponent`.
//! - Does not validate the payload the way `_validateUri` does.

/// Renders a decoded URI payload in VS Code's encoded external form.
pub fn Fn(Components:&Value) -> String { Fn_With(Components, false) }

/// Renders a decoded URI payload like `URI.toString(SkipEncoding)`.
pub fn Fn_With(Components:&Value, SkipEncoding:bool) -> String {

	let Scheme = Field(Components, "scheme");

	let mut Authority = Field(Components, "authority");

	let mut Path = Field(Components, "path");

	let Query = Field(Components, "query");

	let Fragment = Field(Components, "fragment");

	let mut Rendered = String::new();

	if !Scheme.is_empty() {
		Rendered.push_str(&Scheme);

		Rendered.push(':');
	}

	if !Authority.is_empty() || Scheme == "file" {
		Rendered.push_str("//");
	}

	if !Authority.is_empty() {
		if let Some(At) = Authority.find('@') {
			let UserInfo = Authority[..At].to_string();

			Authority = Authority[At + 1..].to_string();

			match UserInfo.find(':') {
				Some(Colon) => {
					Rendered.push_str(&Encode::Fn(
						&UserInfo[..Colon],

						false,

						false,

						SkipEncoding,
					));

					Rendered.push(':');

					Rendered.push_str(&Encode::Fn(
						&UserInfo[Colon + 1..],

						false,

						false,

						SkipEncoding,
					));
				},

				None => {
					Rendered.push_str(&Encode::Fn(
						&UserInfo,

						false,

						false,

						SkipEncoding,
					));
				},
			}

			Rendered.push('@');
		}

		Authority = Authority.to_lowercase();

		match Authority.rfind(':') {
			Some(Colon) => {
				Rendered.push_str(&Encode::Fn(
					&Authority[..Colon],

					false,

					true,

					SkipEncoding,
				));

				Rendered.push_str(&Authority[Colon..]);
			},

			None => {
				Rendered.push_str(&Encode::Fn(
					&Authority,

					false,

					true,

					SkipEncoding,
				));
			},
		}
	}

	if !Path.is_empty() {
		let LowerScheme = Scheme.to_lowercase();

		let IsHttp = LowerScheme == "http" || LowerScheme == "https";

		let Bytes = Path.as_bytes();

		if Bytes.len() >= 3 && Bytes[0] == b'/' && Bytes[2] == b':' {
			if Bytes[1].is_ascii_uppercase() && !IsHttp {
				Path = format!(
					"/{}:{}",

					(Bytes[1] as char).to_ascii_lowercase(),

					&Path[3..]
				);
			}
		} else if Bytes.len() >= 2 && Bytes[1] == b':' {
			if Bytes[0].is_ascii_uppercase() && !IsHttp {
				Path = format!(
					"{}:{}",

					(Bytes[0] as char).to_ascii_lowercase(),

					&Path[2..]
				);
			}
		}

		Rendered.push_str(&Encode::Fn(&Path, true, false, SkipEncoding));
	}

	if !Query.is_empty() {
		Rendered.push('?');

		Rendered.push_str(&Encode::Fn(&Query, false, false, SkipEncoding));
	}

	if !Fragment.is_empty() {
		Rendered.push('#');

		if SkipEncoding {
			Rendered.push_str(&Fragment);
		} else {
			Rendered.push_str(&Encode::Fn(
				&Fragment,

				false,

				false,

				SkipEncoding,
			));
		}
	}

	Rendered
}

/// Reads a string field from the payload, defaulting to the empty string.
fn Field(Components:&Value, Name:&str) -> String {

	Hosted::JSON::Field::Str::Fn(Components, Name).unwrap_or("").to_string()
}

/// Component encoder (`encodeURIComponentFast` / `encodeURIComponentMinimal`).
#[path = "toString/Encode.rs"]
pub mod Encode;

/// Surface id constant.
#[path = "toString/Surface.rs"]
pub mod Surface;

#[cfg(test)]
#[path = "toString/Test.rs"]
mod Test;

use serde_json::Value;
