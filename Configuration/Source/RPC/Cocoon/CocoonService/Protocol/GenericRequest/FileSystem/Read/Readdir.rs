//! # GenericRequest::FileSystem::Read::Readdir: list a directory with types
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: lists `path`
//!   (object), a bare string, or the first positional URI as `{name, type}`
//!   records where `2` is a directory and `1` is a file (VS Code `FileType`
//!   numbers).
//! - A path with a non-`file` URI scheme is forwarded to the extension-host
//!   provider through `Bridge::ReadDirectory::Fn` and mapped with
//!   `ProviderForward::DirectoryRecords::Fn`; an unregistered scheme returns
//!   `-32000` and `"fs.listDir: No file system provider registered for scheme
//!   '<scheme>'"` (mechanism: `Registry::Lookup::SchemeOf::Fn` + `match`).
//! - Refuses a directory that cannot be opened: returns `FileSystem::Err::Fn`
//!   with code `-32000` and `"fs.listDir: <Error>"` (mechanism: `match`).
//! - `MUST` skip entries whose name is not valid UTF-8 (mechanism: `match`).
//!
//! ## Limits
//!
//! - An error after `read_dir` opens ends the listing silently at the last good
//!   entry (mechanism: `while let Ok(Some(_))`).
//! - An entry whose `file_type` cannot be read is reported as type `1` (file)
//!   (mechanism: `unwrap_or(false)`).
//! - A missing `path` defaults to `""` (mechanism: `Parameters::Path::Fn`).

/// List a directory as `{name, type}` records.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let Raw = super::super::ProviderForward::Text::Fn(&Params, false);

	if let Some(Scheme) = Registry::Lookup::SchemeOf::Fn(&Raw) {
		let Registration = match Bridge::RegistrationFor::Fn(&Scheme) {
			Ok(Registration) => Registration,

			Err(Message) => {
				return super::super::ProviderForward::ForwardError::Fn(
					RequestID,

					"fs.listDir",

					Message,
				);
			},
		};

		return match Bridge::ReadDirectory::Fn(
			&Registration,

			super::super::ProviderForward::Resource::Fn(&Params, &Raw),
		)
		.await
		{
			Ok(Entries) => {
				let Records =
					super::super::ProviderForward::DirectoryRecords::Fn(
						Entries,
					);

				super::super::Ok::Fn(RequestID, &Records)
			},

			Err(Message) => {
				super::super::ProviderForward::ForwardError::Fn(
					RequestID,

					"fs.listDir",

					Message,
				)
			},
		};
	}

	let Path = crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Raw);

	match tokio::fs::read_dir(&Path).await {
		Ok(mut Entries) => {
			let mut Item:Vec<(String, u32)> = Vec::new();

			while let Ok(Some(Entry)) = Entries.next_entry().await {
				match Entry.file_name().to_str() {
					Some(Name) => {
						Item.push((
							Name.to_string(),

							match Entry
								.file_type()
								.await
								.map(|T| T.is_dir())
								.unwrap_or(false)
							{
								true => 2u32,
								false => 1u32,
							},
						));
					},

					None => {},
				}
			}

			// `read_dir` yields filesystem order; sort by name so the reply is
			// deterministic across filesystems.
			Item.sort_by(|A, B| A.0.cmp(&B.0));

			let Item:Vec<Value> = Item
				.into_iter()
				.map(
					|(Name, FileType)| json!({ "name": Name, "type": FileType }),
				)
				.collect();

			super::super::Ok::Fn(RequestID, &Item)
		},

		Err(Error) => {
			super::super::Err::Fn(
				RequestID,

				-32000,

				format!("fs.listDir: {}", Error),
			)
		},
	}
}

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};
