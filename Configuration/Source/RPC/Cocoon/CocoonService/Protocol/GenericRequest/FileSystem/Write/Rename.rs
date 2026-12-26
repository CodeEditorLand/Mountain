//! # GenericRequest::FileSystem::Write::Rename: move a path
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: renames the
//!   `from` path to `to` (object) or the first positional URI to the second
//!   positional URI and replies `null`.
//! - Same-scheme non-`file` URIs are forwarded to the extension-host provider
//!   through `Bridge::Rename::Fn`; an unregistered scheme returns `-32000` and
//!   `"fs.rename: No file system provider registered for scheme '<scheme>'"`,
//!   and a cross-scheme rename returns `-32000` with a typed refusal
//!   (mechanism: `Registry::Lookup::SchemeOf::Fn` + `match` on the two
//!   schemes).
//! - Refuses a rename the filesystem rejects: returns `FileSystem::Err::Fn`
//!   with code `-32000` and `"fs.rename: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `from` or `to` defaults to `""` (mechanism:
//!   `Parameters::URI_Field::Fn`).
//! - Overwrite behaviour follows the platform's `rename`; an existing
//!   destination is not refused on every platform.
//! - Does not create missing parent directories.

/// Rename the `from` path to `to`.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let SourceRaw = super::super::super::Parameters::At::Fn(&Params, "from", 0)
		.or_else(|| {
			super::super::super::Parameters::At::Fn(&Params, "source", 0)
		})
		.cloned();

	let TargetRaw = super::super::super::Parameters::At::Fn(&Params, "to", 1)
		.or_else(|| {
			super::super::super::Parameters::At::Fn(&Params, "target", 1)
		})
		.cloned();

	let SourceText = super::super::ProviderForward::Text::Fn(&Params, false);

	let SourceText = {
		let FromField =
			super::super::super::Parameters::URI_Field::Fn(&Params, "from", 0);

		match FromField.is_empty() {
			true => {
				let SourceField =
					super::super::super::Parameters::URI_Field::Fn(
						&Params, "source", 0,
					);

				match SourceField.is_empty() {
					true => SourceText,

					false => SourceField,
				}
			},

			false => FromField,
		}
	};

	let TargetText = {
		let ToField =
			super::super::super::Parameters::URI_Field::Fn(&Params, "to", 1);

		match ToField.is_empty() {
			true => {
				let TargetField =
					super::super::super::Parameters::URI_Field::Fn(
						&Params, "target", 1,
					);

				match TargetField.is_empty() {
					true => String::new(),

					false => TargetField,
				}
			},

			false => ToField,
		}
	};

	let SourceScheme = Registry::Lookup::SchemeOf::Fn(&SourceText);

	let TargetScheme = Registry::Lookup::SchemeOf::Fn(&TargetText);

	match (SourceScheme, TargetScheme) {
		(Some(SourceScheme), Some(TargetScheme))

			if SourceScheme == TargetScheme =>
		{
			let Registration = match Bridge::RegistrationFor::Fn(&SourceScheme)

			{
				Ok(Registration) => Registration,

				Err(Message) => {
					return super::super::ProviderForward::ForwardError::Fn(
						RequestID,

						"fs.rename",

						Message,
					);
				},
			};

			let Overwrite = super::super::ProviderForward::Flag::Fn(
				&Params,

				"overwrite",

				true,
			);

			return match Bridge::Rename::Fn(
				&Registration,

				Registry::Components::ResourceFrom::Fn(
					SourceRaw.as_ref(),

					&SourceText,
				),

				Registry::Components::ResourceFrom::Fn(
					TargetRaw.as_ref(),

					&TargetText,
				),

				serde_json::json!({ "overwrite": Overwrite }),
			)
			.await
			{
				Ok(()) => super::super::Ok::Fn(RequestID, &Value::Null),

				Err(Message) => {
					super::super::ProviderForward::ForwardError::Fn(
						RequestID,

						"fs.rename",

						Message,
					)
				},
			};
		},

		(Some(SourceScheme), Some(TargetScheme)) => {
			return super::super::ProviderForward::ForwardError::Fn(
				RequestID,

				"fs.rename",

				format!(
					"Cannot rename from scheme '{}' to scheme '{}': only \
					 same-scheme provider operations are bridged",
					SourceScheme, TargetScheme
				),
			);
		},

		(Some(SourceScheme), None) => {
			return super::super::ProviderForward::ForwardError::Fn(
				RequestID,

				"fs.rename",

				format!(
					"Cannot rename from scheme '{}' to a local file path: \
					 only same-scheme provider operations are bridged",
					SourceScheme
				),
			);
		},

		(None, Some(TargetScheme)) => {
			return super::super::ProviderForward::ForwardError::Fn(
				RequestID,

				"fs.rename",

				format!(
					"Cannot rename from a local file path to scheme '{}': \
					 only same-scheme provider operations are bridged",
					TargetScheme
				),
			);
		},

		(None, None) => {},
	}

	let From =
		crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&SourceText);

	let To =
		crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&TargetText);

	match tokio::fs::rename(&From, &To).await {
		Ok(()) => super::super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::super::Err::Fn(
				RequestID,

				-32000,

				format!("fs.rename: {}", Error),
			)
		},
	}
}

use serde_json::Value;

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};
