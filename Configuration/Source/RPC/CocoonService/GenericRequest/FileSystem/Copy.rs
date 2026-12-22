//! # GenericRequest::FileSystem::Copy: copy a file or directory
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   copies `source` to `target` (object) or the first positional URI to the
//!   second positional URI (MainThread `$copy(resource, target, opts)`),
//!   overwriting an existing target, and replies `null`.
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

/// Copy the source path to the target path.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Source_Raw =
		super::super::Parameters::Uri_Field(&Params, "source", 0);

	let Source_Raw = match Source_Raw.is_empty() {
		true => super::super::Parameters::Uri_Field(&Params, "from", 0),

		false => Source_Raw,
	};

	let Target_Raw =
		super::super::Parameters::Uri_Field(&Params, "target", 1);

	let Target_Raw = match Target_Raw.is_empty() {
		true => super::super::Parameters::Uri_Field(&Params, "to", 1),

		false => Target_Raw,
	};

	let Source = crate::IPC::URIComponents::FromFilePath::ToPath(&Source_Raw);

	let Target = crate::IPC::URIComponents::FromFilePath::ToPath(&Target_Raw);

	match Environment.Copy(&Source, &Target, true).await {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("copy: {}", Error))
		},
	}
}
