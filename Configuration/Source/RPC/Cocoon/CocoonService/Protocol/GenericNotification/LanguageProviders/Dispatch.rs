//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::LanguageProviders::Dispatch: map methods
//!
//! ## Contract
//!
//! - `Fn(Method, Params, Service) -> bool`: maps a `register_*_provider` method
//!   string to its `ProviderType` variant, registers it via
//!   `super::Register::Fn`, and returns `true`.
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
//! - `MUST` support every provider method name in the `Compositional::Lookup!`
//!   table, plus `register_authentication_provider` and
//!   `register_task_provider`, which build their own selector/options shape
//!   (authentication keyed by provider id, task keyed by task type).
//!   `register_task_provider` uses the payload's real extHost `handle` (or the
//!   handle already stored for that type in
//!   `ApplicationState.Feature.Tasks.TaskProviders`) and stores a provided
//!   handle there; only the `ProviderRegistration` fallback uses the derived
//!   x31 handle when no extHost handle is known.
//! - Refuses an unrecognised method by returning `false` without registering
//!   (mechanism: `Compositional::Lookup!` `Fallback: return false`).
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
pub fn Fn(Method:&str, Params:Value, Service:&Struct) -> bool {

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

		let Handle = match &Removed {
			Some(Registration) => Some(Registration.Handle),

			None => Registry::Parameters::NumberAt::Fn(&Params, "handle", 0),
		};

		if let Some(Handle) =
			Handle.and_then(|Handle| u32::try_from(Handle).ok())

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
				ExtensionIdentifier:M!(Params
					|> Key("extensionId")
					|> Clone
					|> Or_Else(|| M!(Params
						|> Key("extension_id")
						|> Clone))
					|> Null),

				Handle,

				Options:Some(json!({
					"label": M!(Params |> Key("label") |> Texted |> Or("") |> Genic),
					"supportsMultipleAccounts": M!(Params
						|> Key("supportsMultipleAccounts")
						|> Clone
						|> Or_Else(|| M!(Params
							|> Key("supports_multiple_accounts")
							|> Clone))
						|> Or(json!(false))),
				})),

				ProviderType:ProviderType::Enum::Authentication,

				Selector:json!([{ "provider": ID }]),

				SideCarIdentifier:"cocoon-main".to_string(),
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
				ExtensionIdentifier:M!(Params
					|> Key("extensionId")
					|> Clone
					|> Or_Else(|| M!(Params
						|> Key("extension_id")
						|> Clone))
					|> Null),

				Handle,

				Options:Some(json!({ "type": TaskType })),

				ProviderType:ProviderType::Enum::Task,

				Selector:json!([{ "language": "*" }]),

				SideCarIdentifier:"cocoon-main".to_string(),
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

	super::Register::Fn(
		Params,

		Service,

		Compositional::Lookup! {
			Match: Method,

			Rows: {
				"register_hover_provider" => ProviderType::Enum::Hover,

				"register_completion_item_provider" => ProviderType::Enum::Completion,

				"register_definition_provider" => ProviderType::Enum::Definition,

				"register_reference_provider" => ProviderType::Enum::References,

				"register_code_actions_provider" => ProviderType::Enum::CodeAction,

				"register_document_highlight_provider" => ProviderType::Enum::DocumentHighlight,

				"register_document_symbol_provider" => ProviderType::Enum::DocumentSymbol,

				"register_work_space_symbol_provider" => ProviderType::Enum::WorkspaceSymbol,

				"register_rename_provider" => ProviderType::Enum::Rename,

				"register_document_formatting_provider" => ProviderType::Enum::DocumentFormatting,

				"register_document_range_formatting_provider" => ProviderType::Enum::DocumentRangeFormatting,

				"register_on_type_formatting_provider" => ProviderType::Enum::OnTypeFormatting,

				"register_signature_help_provider" => ProviderType::Enum::SignatureHelp,

				"register_code_lens_provider" => ProviderType::Enum::CodeLens,

				"register_folding_range_provider" => ProviderType::Enum::FoldingRange,

				"register_selection_range_provider" => ProviderType::Enum::SelectionRange,

				"register_semantic_tokens_provider" => ProviderType::Enum::SemanticTokens,

				"register_inlay_hints_provider" => ProviderType::Enum::InlayHint,

				"register_type_hierarchy_provider" => ProviderType::Enum::TypeHierarchy,

				"register_call_hierarchy_provider" => ProviderType::Enum::CallHierarchy,

				"register_linked_editing_range_provider" => ProviderType::Enum::LinkedEditingRange,

				"register_document_link_provider" => ProviderType::Enum::DocumentLink,

				"register_color_provider" => ProviderType::Enum::Color,

				"register_implementation_provider" => ProviderType::Enum::Implementation,

				"register_type_definition_provider" => ProviderType::Enum::TypeDefinition,

				"register_declaration_provider" => ProviderType::Enum::Declaration,

				"register_evaluatable_expression_provider" => ProviderType::Enum::EvaluatableExpression,

				"register_inline_values_provider" => ProviderType::Enum::InlineValues,

				"register_inline_completion_item_provider" => ProviderType::Enum::InlineCompletion,

				"register_inline_completion_provider" => ProviderType::Enum::InlineCompletion,

				"register_document_range_semantic_tokens_provider" => ProviderType::Enum::DocumentRangeSemanticTokens,

				"register_new_symbol_names_provider" => ProviderType::Enum::NewSymbolNames,

				"register_structural_diff_provider" => ProviderType::Enum::StructuralDiff,

				"register_debug_adapter" => ProviderType::Enum::DebugAdapter,

				"register_debug_configuration_provider" => ProviderType::Enum::DebugConfiguration,

				"register_document_drop_edit_provider" => ProviderType::Enum::DocumentDropEdit,

				"register_document_paste_edit_provider" => ProviderType::Enum::DocumentPasteEdit,

				"register_external_uri_opener" => ProviderType::Enum::ExternalURIOpener,

				"register_file_decoration_provider" => ProviderType::Enum::FileDecoration,

				"register_file_system_provider" => ProviderType::Enum::FileSystem,

				"register_inline_edit_provider" => ProviderType::Enum::InlineEdit,

				"register_mapped_edits_provider" => ProviderType::Enum::MappedEdits,

				"register_multi_document_highlight_provider" => ProviderType::Enum::MultiDocumentHighlight,

				"register_notebook_content_provider" => ProviderType::Enum::NotebookContent,

				"register_notebook_serializer" => ProviderType::Enum::NotebookSerializer,

				"register_remote_authority_resolver" => ProviderType::Enum::RemoteAuthorityResolver,

				"register_resource_label_formatter" => ProviderType::Enum::ResourceLabelFormatter,

				"register_terminal_link_provider" => ProviderType::Enum::TerminalLink,

				"register_terminal_profile_provider" => ProviderType::Enum::TerminalProfile,

				"register_text_document_content_provider" => ProviderType::Enum::TextDocumentContent,

				"register_uri_handler" => ProviderType::Enum::URIHandler,
			},

			Fallback: return false,
		},
	);

	true
}

/// `ReactorTasks` mode: stores the extHost task provider handle asynchronously
/// before the derived `ProviderRegistration` fallback is recorded.
#[cfg(feature = "ReactorTasks")]
pub(crate) async fn RegisterTaskProvider(Params:Value, Service:&Struct) {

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
		ExtensionIdentifier:M!(Params
			|> Key("extensionId")
			|> Clone
			|> Or_Else(|| M!(Params
				|> Key("extension_id")
				|> Clone))
			|> Null),

		Handle,

		Options:Some(json!({ "type": TaskType })),

		ProviderType:ProviderType::Enum::Task,

		Selector:json!([{ "language": "*" }]),

		SideCarIdentifier:"cocoon-main".to_string(),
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
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::{
		FileSystemProvider::Registry,
		MountainEnvironment::MountainEnvironment,
	},
	RPC::CocoonService::Struct,
	dev_log,
};
