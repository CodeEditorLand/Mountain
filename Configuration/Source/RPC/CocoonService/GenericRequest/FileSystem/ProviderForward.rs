//! # GenericRequest::FileSystem::ProviderForward: bridge helpers for non-`file` schemes
//!
//! ## Contract
//!
//! - `Text(<Params>, <PreferUri>) -> String`: reads the request's URI or path
//!   text from the generic parameters, falling back to the other extractor when
//!   the preferred one is empty.
//! - `Resource(<Params>, <Raw>) -> Value`: URI components for the first URI
//!   argument, preferring a raw URI object in `Params` over parsing `Raw`.
//! - `Flag(<Params>, <Key>, <Default>) -> bool`: reads a boolean from the
//!   object field `Key` or from `options`/`opts`'s `Key`, falling back to
//!   `Default`.
//! - `ForwardError(<RequestID>, <Operation>, <Message>) ->
//!   Response<GenericResponse>`: `FileSystem::Err::Fn` with code `-32000` and
//!   `"<Operation>: <Message>"`.
//! - `StatJson(<Reply>) -> Result<Value, String>`: converts an ext-host `IStat`
//!   reply to `{is_directory, is_file, mtime, size, type}`.
//! - `DirectoryRecords(<Entries>) -> Vec<Value>`: sorts by name and maps
//!   `(Name, FileTypeBits)` to `{name, type}` where `type` is `2` for a
//!   directory and `1` otherwise.
//! - Refuses a non-object stat reply and a non-array/non-pair directory reply
//!   with `Err(String)` (mechanism: `Bridge` conversion functions).
//!
//! ## Limits
//!
//! - The helpers only shape replies; the caller owns the operation label used
//!   in `ForwardError` and the choice of read versus write timeout.
//! - `DirectoryRecords` collapses a symlink-to-directory bitmask to `1` or `2`;
//!   the detailed bitmask is only available through `Bridge::ReadDirectory`.

use serde_json::{Value, json};
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};

/// Reads the URI/path text, preferring the requested extractor.
pub fn Text(Params:&Value, PreferUri:bool) -> String {
	let (Preferred, Fallback) = match PreferUri {
		true => {
			(
				super::super::Parameters::Uri(Params),
				super::super::Parameters::Path(Params),
			)
		},

		false => {
			(
				super::super::Parameters::Path(Params),
				super::super::Parameters::Uri(Params),
			)
		},
	};

	match Preferred.is_empty() {
		true => Fallback,

		false => Preferred,
	}
}

/// Builds URI components for the first URI argument in `Params`.
pub fn Resource(Params:&Value, Raw:&str) -> Value {
	Registry::ResourceFrom(Some(Params), Raw)
}

/// Reads a boolean flag from the top-level object or from `options`/`opts`.
pub fn Flag(Params:&Value, Key:&str, Default:bool) -> bool {
	let Direct = Params.get(Key).and_then(Value::as_bool);

	let Nested = Params
		.get("options")
		.or_else(|| Params.get("opts"))
		.and_then(|Options| Options.get(Key))
		.and_then(Value::as_bool);

	Direct.or(Nested).unwrap_or(Default)
}

/// Builds a `-32000` error response labelled with `Operation`.
pub fn ForwardError(
	RequestID:u64,

	Operation:&str,

	Message:String,
) -> Response<GenericResponse> {
	super::Err::Fn(RequestID, -32000, format!("{}: {}", Operation, Message))
}

/// Converts a `fs.stat` reply into the generic `{is_directory, ...}` shape.
///
/// # Errors
///
/// Returns `Err` when the provider reply is not a stat object.
pub fn StatJson(Reply:&Value) -> Result<Value, String> {
	let Info = Bridge::StatFromIStat(Reply)?;

	Ok(Bridge::StatJson(&Info))
}

/// Maps directory entries to sorted `{name, type}` records.
pub fn DirectoryRecords(mut Entries:Vec<(String, u8)>) -> Vec<Value> {
	Entries.sort_by(|A, B| A.0.cmp(&B.0));

	Entries
		.into_iter()
		.map(|(Name, Bits)| {
			json!({
				"name": Name,
				"type": match Bits & 2 != 0 { true => 2u32, false => 1u32 },
			})
		})
		.collect()
}
