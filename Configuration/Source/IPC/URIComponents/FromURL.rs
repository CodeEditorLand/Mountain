//! # Mountain::IPC::URIComponents::FromURL
//!
//! ## What this is
//!
//! Builds a tagged `URIComponents` from a URL string: `file://` with optional
//! authority, or any `scheme:path` with optional `//authority`, split into
//! `{scheme, authority, path, query: "", fragment: ""}` so `URI.revive()`
//! reconstructs the same URL.
//!
//! ## What it refuses
//!
//! - Unparseable strings: fall back to `{scheme: "file", path: <input>}`.

use serde_json::{Value, json};

use crate::IPC::URIComponents::StampMidURI;

pub fn Fn(URL:&str) -> Value {
	match URL.strip_prefix("file://") {
		Some(Rest) => {
			let (Authority, Path) = match Rest.find('/') {
				Some(0) => ("", Rest),

				Some(Index) => (&Rest[..Index], &Rest[Index..]),

				None => ("", ""),
			};

			return StampMidURI::Fn(json!({
				"scheme": "file",
				"authority": Authority,
				"path": Path,
				"query": "",
				"fragment": "",
			}));
		},

		None => {},
	}

	match URL.split_once(':') {
		Some((Scheme, PathPart)) => {
			let Trimmed = PathPart.trim_start_matches("//");

			let (Authority, Path) = match Trimmed.find('/') {
				Some(0) => ("", Trimmed),

				Some(Index) => (&Trimmed[..Index], &Trimmed[Index..]),

				None => ("", Trimmed),
			};

			return StampMidURI::Fn(json!({
				"scheme": Scheme,
				"authority": Authority,
				"path": Path,
				"query": "",
				"fragment": "",
			}));
		},

		_ => {},
	}

	StampMidURI::Fn(json!({
		"scheme": "file",
		"authority": "",
		"path": URL,
		"query": "",
		"fragment": "",
	}))
}
