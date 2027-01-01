//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::LanguageProviders::Dispatch: map methods
//!
//! ## Contract
//!
//! - `Fn(Method, Params, Service) -> bool`: maps a `register_*_provider` method
//!   string to its `ProviderType` variant through
//!   `LanguageFeatures::Registration::Provider` (the generated snake-case table
//!   plus the snake-case derivation from the canonical `SurfaceDescriptor`
//!   Provider rows), registers it via `super::Register::Fn`, and returns
//!   `true`; no inline lookup table exists.
//! - `Fn` also handles the legacy snake_case file-system provider
//!   notifications: `register_file_system_provider` records the scheme → handle
//!   entry in `Environment::FileSystemProvider::Registry` via
//!   `Registry::Parameters::RegisterFromParams::Fn` before the language-feature
//!   registration, and `unregister_file_system_provider` removes it via
//!   `Registry::Parameters::UnregisterFromParams::Fn` and prunes the handle
//!   from `ProviderRegistration`.
//! - `HandleProviderBoundary(Method, Params, Environment) -> bool`: persists
//!   the extHost handle for decoration and text-document-content providers
//!   (`registerDecorationProvider`, `registerFileDecorationProvider`,
//!   `registerTextContentProvider`, `registerTextDocumentContentProvider` and
//!   their snake-case/qualified aliases) and removes it on the matching
//!   `unregister*` method. Positional `[handle, label|scheme]` and named
//!   `{handle, ...}` payloads are both accepted.
//! - `MUST` support every provider method name `LanguageFeatures::
//!   Registration::Provider` recognizes, plus
//!   `register_authentication_provider` and `register_task_provider`, which
//!   build their own selector/options shape (authentication keyed by provider
//!   id, task keyed by task type). `register_task_provider` uses the payload's
//!   real extHost `handle` (or the handle already stored for that type in
//!   `ApplicationState.Feature.Tasks.TaskProviders`) and stores a provided
//!   handle there; only the `ProviderRegistration` fallback uses the derived
//!   x31 handle when no extHost handle is known.
//! - Refuses an unrecognised method by returning `false` without registering
//!   (mechanism: `Registration::Provider` returns `None` and `Fn` returns
//!   `false`).
//!
//! ## Limits
//!
//! - Does not validate `Params`; `Register::Fn` defaults missing fields.
//! - Does not report registration failures: `Register::Fn` returns `()`.
//! - Non-language providers (file system, URI handler, debug adapter, ...) are
//!   tracked by handle with the wildcard language selector; their own selectors
//!   are not interpreted here.
//! - `HandleProviderBoundary` does not validate the handle or scheme; a payload
//!   with no readable handle is logged and acknowledged without storing
//!   anything.
//! - `register_task_provider` never fabricates a `TaskProviders` entry from the
//!   derived fallback handle; without a real extHost handle the reverse
//!   `$provideTasks` path cannot address that provider.
//! - `Fn` handles `unregister_file_system_provider` for the legacy snake_case
//!   notification path (the generic-notification `Dispatcher` forwards
//!   `register_*`/`unregister_*` methods here); the camelCase
//!   `registerFileSystemProvider` / `unregisterFileSystemProvider` spellings
//!   are routed by the generic-request dispatcher to
//!   `FileSystem::RegisterProvider` / `UnregisterProvider` instead.

/// Reads the extHost provider handle from a positional `[handle, ...]` array
/// or a named `handle`/`providerHandle` field.
mod HandleOf;

/// Reads the second positional string or named `label`/`extensionId` field.
mod LabelOf;

/// Reads the second positional string or named `scheme` field.
mod SchemeOf;

/// Reads the contributing extension id from named `extensionId` /
/// `extension_id` fields only, so a positional scheme argument is never
/// mistaken for an extension identifier.
mod ExtensionOf;

/// Persists or removes a decoration/text-content provider handle.
pub mod HandleProviderBoundary;

/// Derives a stable `u32` provider handle from a provider identifier using the
/// same wrapping x31 byte fold as the typed auth/task handlers.
mod HandleFor;

/// Maps a `register_*_provider` method name to its `ProviderType` and
/// registers it, returning whether the method was recognised.
pub fn Fn(Method: &str, Params: Value, Service: &CocoonCocoonService) -> bool {
	if HandleProviderBoundary::Fn(Method, &Params, &Service.Environment) {
		return true;
	}

	// Legacy snake_case file-system provider notifications: record/remove the
	// scheme → handle entry in the shared provider registry. The language-
	// feature registration below only tracks the handle and does not drive
	// the file-system bridge.
	if Method == "register_file_system_provider" {
		match Registry::Parameters::RegisterFromParams::Fn(&Params) {
			Ok(Registration) => {
				dev_log!(
					"provider-register",
					"[FileSystemProvider] registered scheme='{}' handle={} \
					 from legacy notification",
					Registration.Scheme,
					Registration.Handle
				);
			},

			Err(Reason) => {
				dev_log!(
					"provider-register",
					"warn: [FileSystemProvider] legacy notification \
					 registration failed: {}",
					Reason
				);
			},
		}
	}

	if Method == "unregister_file_system_provider" {
		let Removed = Registry::Parameters::UnregisterFromParams::Fn(&Params);

		if let Some(Handle) = (match &Removed {
			Some(Registration) => Some(Registration.Handle),

			None => Registry::Parameters::NumberAt::Fn(&Params, "handle", 0),
		})
		.and_then(|Handle| u32::try_from(Handle).ok())
		{
			#[cfg(not(feature = "ReactorExtensionState"))]
			Service
				.Environment
				.ApplicationState
				.Extension
				.ProviderRegistration
				.UnregisterProvider(Handle);

			#[cfg(feature = "ReactorExtensionState")]
			Service
				.Environment
				.ApplicationState
				.Extension
				.ProviderRegistration
				.UnregisterProviderDetached(Handle);
		}

		dev_log!(
			"provider-register",
			"[FileSystemProvider] legacy notification unregister removed={}",
			Removed.is_some()
		);

		return true;
	}

	// Authentication and task providers carry their identity in dedicated
	// fields rather than `language_selector`; build the same DTO shape so
	// session lookup and task dispatch find them.
	match Method {
		"register_authentication_provider" => {
			let ID = M!(Params |> Key("id") |> Texted |> Or("") |> Genic);

			let Handle = HandleFor::Fn(&ID);

			let DTO = ProviderRegistrationDTO {
				ExtensionIdentifier: M!(Params
					|> Key("extensionId")
					|> Clone
					|> Or_Else(|| M!(Params
						|> Key("extension_id")
						|> Clone))
					|> Null),

				Handle,

				Options: Some(json!({
					"label": M!(Params |> Key("label") |> Texted |> Or("") |> Genic),
					"supportsMultipleAccounts": M!(Params
						|> Key("supportsMultipleAccounts")
						|> Clone
						|> Or_Else(|| M!(Params
							|> Key("supports_multiple_accounts")
							|> Clone))
						|> Or(json!(false))),
				})),

				ProviderType: ProviderType::DTOProviderType::Authentication,

				Selector: json!([{ "provider": ID }]),

				SideCarIdentifier: "cocoon-main".to_string(),
			};

			#[cfg(not(feature = "ReactorExtensionState"))]
			Service
				.Environment
				.ApplicationState
				.Extension
				.ProviderRegistration
				.RegisterProvider(Handle, DTO);

			#[cfg(feature = "ReactorExtensionState")]
			Service
				.Environment
				.ApplicationState
				.Extension
				.ProviderRegistration
				.RegisterProviderDetached(Handle, DTO);

			return true;
		},

		#[cfg(not(feature = "ReactorTasks"))]
		"register_task_provider" => {
			let TaskType =
				M!(Params |> Key("type") |> Texted |> Or("") |> Genic);

			let ProvidedHandle = HandleOf::Fn(&Params);

			let ExistingHandle = Service
				.Environment
				.ApplicationState
				.Feature
				.Tasks
				.ProviderHandleForType(&TaskType);

			let Handle = ProvidedHandle
				.or(ExistingHandle)
				.unwrap_or_else(|| HandleFor::Fn(&TaskType));

			if let Some(RealHandle) = ProvidedHandle {
				Service
					.Environment
					.ApplicationState
					.Feature
					.Tasks
					.RegisterProvider(RealHandle, &TaskType);
			} else if ExistingHandle.is_none() {
				dev_log!(
					"provider-register",
					"warn: [TaskProvider] '{}' has no extHost handle; using \
					 derived handle={} for ProviderRegistration only",
					TaskType,
					Handle
				);
			}

			let DTO = ProviderRegistrationDTO {
				ExtensionIdentifier: M!(Params
					|> Key("extensionId")
					|> Clone
					|> Or_Else(|| M!(Params
						|> Key("extension_id")
						|> Clone))
					|> Null),

				Handle,

				Options: Some(json!({ "type": TaskType })),

				ProviderType: ProviderType::DTOProviderType::Task,

				Selector: json!([{ "language": "*" }]),

				SideCarIdentifier: "cocoon-main".to_string(),
			};

			#[cfg(not(feature = "ReactorExtensionState"))]
			Service
				.Environment
				.ApplicationState
				.Extension
				.ProviderRegistration
				.RegisterProvider(Handle, DTO);

			#[cfg(feature = "ReactorExtensionState")]
			Service
				.Environment
				.ApplicationState
				.Extension
				.ProviderRegistration
				.RegisterProviderDetached(Handle, DTO);

			return true;
		},

		_ => {},
	}

	if let Some(Provider) =
		crate::Track::Effect::CreateEffectForRequest::LanguageFeatures::Registration::Provider(Method)

	{
		super::Register::Fn(Params, Service, Provider);

		return true;
	}

	false
}

/// `ReactorTasks` mode: stores the extHost task provider handle asynchronously
/// before the derived `ProviderRegistration` fallback is recorded.
#[cfg(feature = "ReactorTasks")]
pub(crate) async fn RegisterTaskProvider(
	Params: Value,

	Service: &CocoonCocoonService,
) {
	let TaskType = M!(Params |> Key("type") |> Texted |> Or("") |> Genic);

	let ProvidedHandle = HandleOf::Fn(&Params);

	let ExistingHandle = Service
		.Environment
		.ApplicationState
		.Feature
		.Tasks
		.ProviderHandleForType(&TaskType);

	let Handle = ProvidedHandle
		.or(ExistingHandle)
		.unwrap_or_else(|| HandleFor::Fn(&TaskType));

	if let Some(RealHandle) = ProvidedHandle {
		Service
			.Environment
			.ApplicationState
			.Feature
			.Tasks
			.RegisterProvider(RealHandle, &TaskType)
			.await;
	} else if ExistingHandle.is_none() {
		dev_log!(
			"provider-register",
			"warn: [TaskProvider] '{}' has no extHost handle; using \
			 derived handle={} for ProviderRegistration only",
			TaskType,
			Handle
		);
	}

	let DTO = ProviderRegistrationDTO {
		ExtensionIdentifier: M!(Params
			|> Key("extensionId")
			|> Clone
			|> Or_Else(|| M!(Params
				|> Key("extension_id")
				|> Clone))
			|> Null),

		Handle,

		Options: Some(json!({ "type": TaskType })),

		ProviderType: ProviderType::DTOProviderType::Task,

		Selector: json!([{ "language": "*" }]),

		SideCarIdentifier: "cocoon-main".to_string(),
	};

	#[cfg(not(feature = "ReactorExtensionState"))]
	Service
		.Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(Handle, DTO);

	#[cfg(feature = "ReactorExtensionState")]
	Service
		.Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProviderDetached(Handle, DTO);
}

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::{Value, json};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::{
		FileSystemProvider::Registry,
		MountainEnvironment::MountainEnvironment,
	},
	RPC::CocoonService::CocoonCocoonService,
	dev_log,
};
