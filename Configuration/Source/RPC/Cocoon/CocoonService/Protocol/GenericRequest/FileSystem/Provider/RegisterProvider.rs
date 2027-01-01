//! # GenericRequest::FileSystem::Provider::RegisterProvider: record an extension file-system provider
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>) -> Response<GenericResponse>`: reads the
//!   ext-host provider `handle` (object field or positional `0`), `scheme`
//!   (object field or positional `1`), `capabilities` (object field or
//!   positional `2`, default `FileReadWrite`) and optional `readOnlyMessage`
//!   (object field or positional `3`), then records scheme → handle in
//!   `Environment::FileSystemProvider::Registry` and replies `{ "handle",
//!   "scheme", "success": true }`.
//! - `MUST` also record `extensionId` / `extension_id` (object field or
//!   positional `5`) when the payload carries it (mechanism:
//!   `Registry::Lookup::RegisterWithExtension::Fn`).
//! - `MUST` accept the ext host's positional argument array `[handle, scheme,
//!   capabilities, readOnlyMessage]` and the named object shape (mechanism:
//!   `Registry::Parameters::NumberAt::Fn` + `Parameters::Text::Fn`).
//! - Refuses a missing/invalid handle, a missing scheme, or a registration the
//!   registry rejects (invalid scheme, reserved `file` scheme) with
//!   `FileSystem::Err::Fn` code `-32000` (mechanism: `match` on `Option` /
//!   `Result`).
//! - `MUST` record the registration before replying so a following
//!   `fs.*`/`FileSystem.*` call on the scheme can resolve the provider.
//!
//! ## Limits
//!
//! - A missing `capabilities` defaults to `FileReadWrite`; a provider that
//!   omits it is assumed to support whole-file reads and writes.
//! - A sidecar other than `cocoon-main` is only honoured when the payload
//!   carries a `sidecar`/`sidecarId` field; the ext host's positional
//!   `$registerFileSystemProvider` payload has no such field.
//! - A duplicate scheme silently replaces the previous registration (the ext
//!   host is expected to reject duplicates before calling here).

/// Records the provider registration and acknowledges it.
pub fn Fn(RequestID:u64, Params:Value) -> Response<GenericResponse> {

	let Handle = Registry::Parameters::NumberAt::Fn(&Params, "handle", 0);

	let Scheme =
		super::super::super::Parameters::Text::Fn(&Params, "scheme", 1);

	let Capabilities =
		Registry::Parameters::NumberAt::Fn(&Params, "capabilities", 2)
			.unwrap_or(Registry::Constants::CapabilityFileReadWrite::Const);

	let ReadOnlyMessage =
		super::super::super::Parameters::At::Fn(&Params, "readOnlyMessage", 3)
			.or_else(|| {
				super::super::super::Parameters::At::Fn(
					&Params,

					"readonlyMessage",

					3,
				)
			})
			.cloned();

	let ExtensionIdentifier =
		super::super::super::Parameters::At::Fn(&Params, "extensionId", 5)
			.or_else(|| {
				super::super::super::Parameters::At::Fn(
					&Params,

					"extension_id",

					5,
				)
			})
			.cloned();

	let SideCar = {
		let Primary =
			super::super::super::Parameters::Text::Fn(&Params, "sidecar", 4);

		match Primary.is_empty() {
			true => {
				let Alternative = super::super::super::Parameters::Text::Fn(
					&Params,

					"sidecarId",

					4,
				);

				match Alternative.is_empty() {
					true => {
						Registry::Constants::DefaultSideCarIdentifier::Const
							.to_string()
					},

					false => Alternative,
				}
			},

			false => Primary,
		}
	};

	let Some(Handle) = Handle else {
		return super::super::Err::Fn(
			RequestID,

			-32000,

			"registerFileSystemProvider: missing or invalid 'handle'"
				.to_string(),
		);
	};

	if Scheme.trim().is_empty() {
		return super::super::Err::Fn(
			RequestID,

			-32000,

			"registerFileSystemProvider: missing 'scheme'".to_string(),
		);
	}

	match Registry::Lookup::RegisterWithExtension::Fn(
		&Scheme,

		Handle,

		Capabilities,

		ReadOnlyMessage,

		&SideCar,

		ExtensionIdentifier,
	) {
		Ok(Registration) => {
			super::super::Ok::Fn(
				RequestID,

				&json!({
					"handle": Registration.Handle,
					"scheme": Registration.Scheme,
					"success": true,
				}),
			)
		},

		Err(Message) => super::super::Err::Fn(RequestID, -32000, Message),
	}
}

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use crate::Environment::FileSystemProvider::Registry;
