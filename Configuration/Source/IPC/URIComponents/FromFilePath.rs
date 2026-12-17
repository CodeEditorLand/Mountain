//! # Mountain::IPC::URIComponents::FromFilePath
//!
//! ## What this is
//!
//! Builds a `file://` `URIComponents` from an absolute path, emitted verbatim
//! (no percent-encoding or normalisation) to mirror what VS Code's
//! `URI.file(...)` readers expect; stamped with `MID_URI`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure value construction.

use serde_json::{Value, json};

use crate::IPC::URIComponents::StampMidURI;

pub fn Fn<S:AsRef<str>>(Path:S) -> Value {
	StampMidURI::Fn(json!({
		"scheme": "file",
		"authority": "",
		"path": Path.as_ref(),
		"query": "",
		"fragment": "",
	}))
}
