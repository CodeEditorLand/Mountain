//! # GenericRequest::FileSystem::Rename: move a path
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: renames the
//!   `from` path to `to` (object) or the first positional URI to the second
//!   positional URI and replies `null`.
//! - Same-scheme non-`file` URIs are forwarded to the extension-host provider
//!   through `Bridge::Rename`; an unregistered scheme returns `-32000` and
//!   `"fs.rename: No file system provider registered for scheme '<scheme>'"`,
//!   and a cross-scheme rename returns `-32000` with a typed refusal
//!   (mechanism: `Registry::SchemeOf` + `match` on the two schemes).
//! - Refuses a rename the filesystem rejects: returns `FileSystem::Err::Fn`
//!   with code `-32000` and `"fs.rename: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `from` or `to` defaults to `""` (mechanism:
//!   `Parameters::Uri_Field`).
//! - Overwrite behaviour follows the platform's `rename`; an existing
//!   destination is not refused on every platform.
//! - Does not create missing parent directories.

use serde_json::Value;
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::{Bridge, Registry};

/// Rename the `from` path to `to`.
pub async fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {
	let SourceRaw = super::super::Parameters::At(&Params, "from", 0)
		.or_else(|| super::super::Parameters::At(&Params, "source", 0))
		.cloned();

	let TargetRaw = super::super::Parameters::At(&Params, "to", 1)
		.or_else(|| super::super::Parameters::At(&Params, "target", 1))
		.cloned();

	let SourceText = super::ProviderForward::Text(&Params, false);

	let SourceText = {
		let FromField =
			super::super::Parameters::Uri_Field(&Params, "from", 0);

		match FromField.is_empty() {
			true => {
				let SourceField = super::super::Parameters::Uri_Field(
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
			super::super::Parameters::Uri_Field(&Params, "to", 1);

		match ToField.is_empty() {
			true => {
				let TargetField = super::super::Parameters::Uri_Field(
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

	let SourceScheme = Registry::SchemeOf(&SourceText);

	let TargetScheme = Registry::SchemeOf(&TargetText);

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
							"fs.rename",
							Message,
						);
					},
				};

			let Overwrite = Params
				.get("overwrite")
				.and_then(Value::as_bool)
				.unwrap_or(true);

			let Source =
				Registry::ResourceFrom(SourceRaw.as_ref(), &SourceText);

			let Target =
				Registry::ResourceFrom(TargetRaw.as_ref(), &TargetText);

			return match Bridge::Rename(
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
					"fs.rename",
					Message,
				),
			};
		},

		(Some(SourceScheme), Some(TargetScheme)) => {
			return super::ProviderForward::ForwardError(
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
			return super::ProviderForward::ForwardError(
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
			return super::ProviderForward::ForwardError(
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

	let From = crate::IPC::URIComponents::FromFilePath::ToPath(&SourceText);

	let To = crate::IPC::URIComponents::FromFilePath::ToPath(&TargetText);

	match tokio::fs::rename(&From, &To).await {
		Ok(()) => super::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::Err::Fn(RequestID, -32000, format!("fs.rename: {}", Error))
		},
	}
}
