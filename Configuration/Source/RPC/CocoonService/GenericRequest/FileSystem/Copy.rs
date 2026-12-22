//! # GenericRequest::FileSystem::Copy: copy a file or directory
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   copies `source` to `target` (object) or the first positional URI to the
//!   second positional URI (MainThread `$copy(resource, target, opts)`),
//!   overwriting an existing target, and replies `null`.
//! - Same-scheme non-`file` URIs are forwarded to the extension-host provider
//!   through `Bridge::Copy`; an unregistered scheme returns `-32000` and
//!   `"copy: No file system provider registered for scheme '<scheme>'"`, a
//!   provider without `FileFolderCopy` returns `"copy: File system provider
//!   for scheme '<scheme>' does not support copy"`, and a cross-scheme copy
//!   returns `-32000` with a typed refusal (mechanism: `Registry::SchemeOf` +
//!   `match`).
//! - `MUST` decode `file://` URIs and the Windows `/C:/...` drive form before
//!   touching the filesystem (mechanism: `FromFilePath::ToPath`).
//! - Refuses a copy failure: returns `FileSystem::Err::Fn` with code `-32000`
//!   and `"copy: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Accepts `from`/`to` as aliases for `source`/`target` in the object shape.
//! - A missing source or target becomes `""` and fails in the provider.
//! - The MainThread overwrite option is ignored; the copy always overwrites.

use serde_json::Value;
use tonic::Response;
use Common::FileSystem::Writer::Trait as _;
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::Environment::FileSystemProvider::{Bridge, Registry};

/// Copy the source path to the target path.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let Source_Raw = super::super::Parameters::Uri_Field(&Params, "source", 0);

	let Source_Raw = match Source_Raw.is_empty() {
		true => super::super::Parameters::Uri_Field(&Params, "from", 0),

		false => Source_Raw,
	};

	let Target_Raw = super::super::Parameters::Uri_Field(&Params, "target", 1);

	let Target_Raw = match Target_Raw.is_empty() {
		true => super::super::Parameters::Uri_Field(&Params, "to", 1),

		false => Target_Raw,
	};

	let SourceScheme = Registry::SchemeOf(&Source_Raw);

	let TargetScheme = Registry::SchemeOf(&Target_Raw);

	match (SourceScheme, TargetScheme) {
		(Some(SourceScheme), Some(TargetScheme))
			if SourceScheme == TargetScheme =>
		{
			let Registration =
				match Bridge::RegistrationFor(&SourceScheme) {
					Ok(Registration) => Registration,

					Err(Message) => {
						return super::ProviderForward::ForwardError(
							RequestID,
							"copy",
							Message,
						);
					},
				};

			let Overwrite = Params
				.get("overwrite")
				.and_then(Value::as_bool)
				.unwrap_or(true);

			let SourceRaw = super::super::Parameters::At(
				&Params, "source", 0,
			)
			.or_else(|| super::super::Parameters::At(&Params, "from", 0));

			let TargetRaw = super::super::Parameters::At(
				&Params, "target", 1,
			)
			.or_else(|| super::super::Parameters::At(&Params, "to", 1));

			let Source =
				Registry::ResourceFrom(SourceRaw, &Source_Raw);

			let Target =
				Registry::ResourceFrom(TargetRaw, &Target_Raw);

			return match Bridge::Copy(
				&Registration,
				Source,
				Target,
				serde_json::json!({ "overwrite": Overwrite }),
			)
			.await
			{
				Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

				Err(Message) => super::ProviderForward::ForwardError(
					RequestID,
					"copy",
					Message,
				),
			};
		},

		(Some(SourceScheme), Some(TargetScheme)) => {
			return super::ProviderForward::ForwardError(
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
			return super::ProviderForward::ForwardError(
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
			return super::ProviderForward::ForwardError(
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

	let Source = crate::IPC::URIComponents::FromFilePath::ToPath(&Source_Raw);

	let Target = crate::IPC::URIComponents::FromFilePath::ToPath(&Target_Raw);

	match Environment.Copy(&Source, &Target, true).await {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("copy: {}", Error))
		},
	}
}
