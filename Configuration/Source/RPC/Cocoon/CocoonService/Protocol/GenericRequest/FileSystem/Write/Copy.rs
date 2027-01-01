//! # GenericRequest::FileSystem::Write::Copy: copy a file or directory
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   copies `source` to `target` (object) or the first positional URI to the
//!   second positional URI (MainThread `$copy(resource, target, opts)`),
//!   honouring the `overwrite` option (default `true`), and replies `null`.
//! - Same-scheme non-`file` URIs are forwarded to the extension-host provider
//!   through `Bridge::Copy::Fn`; an unregistered scheme returns `-32000` and
//!   `"copy: No file system provider registered for scheme '<scheme>'"`, a
//!   provider without `FileFolderCopy` returns `"copy: File system provider for
//!   scheme '<scheme>' does not support copy"`, and a cross-scheme copy returns
//!   `-32000` with a typed refusal (mechanism: `Registry::Lookup::SchemeOf::Fn`
//!   + `match`).
//! - `MUST` decode `file://` URIs and the Windows `/C:/...` drive form before
//!   touching the filesystem (mechanism: `file::ToPath::Fn`).
//! - Refuses a copy failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"copy: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Accepts `from`/`to` as aliases for `source`/`target` in the object shape.
//! - A missing source or target becomes `""` and fails in the provider.
//! - Local copies go through `Environment::Copy`, so `overwrite: false` refuses
//!   an existing target instead of replacing it.

/// Copy the source path to the target path.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Source_Raw =
		super::super::super::Parameters::URI_Field::Fn(&Params, "source", 0);

	let Source_Raw = match Source_Raw.is_empty() {
		true => {
			super::super::super::Parameters::URI_Field::Fn(&Params, "from", 0)
		},

		false => Source_Raw,
	};

	let Target_Raw =
		super::super::super::Parameters::URI_Field::Fn(&Params, "target", 1);

	let Target_Raw = match Target_Raw.is_empty() {
		true => {
			super::super::super::Parameters::URI_Field::Fn(&Params, "to", 1)
		},

		false => Target_Raw,
	};

	let Overwrite =
		super::super::ProviderForward::Flag::Fn(&Params, "overwrite", true);

	let SourceScheme = Registry::Lookup::SchemeOf::Fn(&Source_Raw);

	let TargetScheme = Registry::Lookup::SchemeOf::Fn(&Target_Raw);

	match (SourceScheme, TargetScheme) {
		(Some(SourceScheme), Some(TargetScheme))

			if SourceScheme == TargetScheme =>
		{
			let Registration = match Bridge::RegistrationFor::Fn(&SourceScheme)

			{
				Ok(Registration) => Registration,

				Err(Message) => {
					return super::super::ProviderForward::ForwardError::Fn(
						RequestID, "copy", Message,
					);
				},
			};

			let SourceRaw =
				super::super::super::Parameters::At::Fn(&Params, "source", 0)
					.or_else(|| {
						super::super::super::Parameters::At::Fn(
							&Params, "from", 0,
						)
					});

			let TargetRaw =
				super::super::super::Parameters::At::Fn(&Params, "target", 1)
					.or_else(|| {
						super::super::super::Parameters::At::Fn(
							&Params, "to", 1,
						)
					});

			return match Bridge::Copy::Fn(
				&Registration,

				Registry::Components::ResourceFrom::Fn(SourceRaw, &Source_Raw),

				Registry::Components::ResourceFrom::Fn(TargetRaw, &Target_Raw),

				serde_json::json!({ "overwrite": Overwrite }),
			)
			.await
			{
				Ok(()) => super::super::Ok::Fn(RequestID, &Value::Null),

				Err(Message) => {
					super::super::ProviderForward::ForwardError::Fn(
						RequestID, "copy", Message,
					)
				},
			};
		},

		(Some(SourceScheme), Some(TargetScheme)) => {
			return super::super::ProviderForward::ForwardError::Fn(
				RequestID,

				"copy",

				format!(
					"Cannot copy from scheme '{}' to scheme '{}': only \
					 same-scheme provider operations are bridged",
					SourceScheme, TargetScheme
				),
			);
		},

		(Some(SourceScheme), None) => {
			return super::super::ProviderForward::ForwardError::Fn(
				RequestID,

				"copy",

				format!(
					"Cannot copy from scheme '{}' to a local file path: \
					 only same-scheme provider operations are bridged",
					SourceScheme
				),
			);
		},

		(None, Some(TargetScheme)) => {
			return super::super::ProviderForward::ForwardError::Fn(
				RequestID,

				"copy",

				format!(
					"Cannot copy from a local file path to scheme '{}': \
					 only same-scheme provider operations are bridged",
					TargetScheme
				),
			);
		},

		(None, None) => {},
	}

	let Source =
		crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Source_Raw);

	let Target =
		crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Target_Raw);

	match Environment.Copy(&Source, &Target, Overwrite).await {
		Ok(()) => super::super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::super::Err::Fn(RequestID, -32000, format!("copy: {}", Error))
		},
	}
}

use serde_json::Value;

use tonic::Response;

use Common::FileSystem::Writer::ContractWriter as _;

use Vine::Generated::GenericResponse;

use crate::Environment::{
	FileSystemProvider::{Bridge, Registry},
	MountainEnvironment::MountainEnvironment,
};
