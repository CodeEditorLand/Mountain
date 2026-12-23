//! # LibraryMountain::RPC::CocoonService::GenericNotification::LanguageProviders::Dispatch: map methods
//!
//! ## Contract
//!
//! - `Fn(Method, Params, Service) -> bool`: maps a `register_*_provider` method
//!   string to its `ProviderType` variant, registers it via
//!   `super::Register::Fn`, and returns `true`.
//! - `Fn` also handles the legacy snake_case file-system provider
//!   notifications: `register_file_system_provider` records the scheme → handle
//!   entry in `Environment::FileSystemProvider::Registry` via
//!   `Registry::RegisterFromParams` before the language-feature registration,
//!   and `unregister_file_system_provider` removes it via
//!   `Registry::UnregisterFromParams` and prunes the handle from
//!   `ProviderRegistration`.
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
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::{Value, json};

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	Environment::{
		FileSystemProvider::Registry,
		MountainEnvironment::MountainEnvironment,
	},
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

/// Reads the extHost provider handle from a positional `[handle, ...]` array
/// or a named `handle`/`providerHandle` field.
fn HandleOf(Params:&Value) -> Option<u32> {
	let Raw = match Params {
		Value::Array(Items) => Items.first(),

		Value::Object(Object) => {
			Object.get("handle").or_else(|| Object.get("providerHandle"))
		},

		_ => None,
	}?;

	match Raw {
		Value::Number(Number) => {
			Number.as_u64().and_then(|Handle| {
				match Handle <= u64::from(u32::MAX) {
					true => Some(Handle as u32),

					false => None,
				}
			})
		},

		Value::String(Text) => Text.parse::<u32>().ok(),

		_ => None,
	}
}

/// Reads the second positional string or named `label`/`extensionId` field.
fn LabelOf(Params:&Value) -> String {
	match Params {
		Value::Array(Items) => {
			Items.get(1).and_then(Value::as_str).unwrap_or("").to_string()
		},

		Value::Object(Object) => {
			Object
				.get("label")
				.or_else(|| Object.get("extensionId"))
				.or_else(|| Object.get("extension_id"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Reads the second positional string or named `scheme` field.
fn SchemeOf(Params:&Value) -> String {
	match Params {
		Value::Array(Items) => {
			Items.get(1).and_then(Value::as_str).unwrap_or("").to_string()
		},

		Value::Object(Object) => {
			Object
				.get("scheme")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Reads the contributing extension id from named `extensionId` /
/// `extension_id` fields only, so a positional scheme argument is never
/// mistaken for an extension identifier.
fn ExtensionOf(Params:&Value) -> String {
	match Params {
		Value::Object(Object) => {
			Object
				.get("extensionId")
				.or_else(|| Object.get("extension_id"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Persists or removes a decoration/text-content provider handle.
///
/// Returns `true` when `Method` is one of the decoration or text-content
/// provider boundary methods.
pub fn HandleProviderBoundary(
	Method:&str,

	Params:&Value,

	Environment:&MountainEnvironment,
) -> bool {
	let IsDecorationRegister = matches!(
		Method,
		"registerDecorationProvider"
			| "registerFileDecorationProvider"
			| "register_file_decoration_provider"
			| "register_decoration_provider"
			| "MainThreadDecorationsShape.registerDecorationProvider"
	);

	let IsDecorationUnregister = matches!(
		Method,
		"unregisterDecorationProvider"
			| "unregisterFileDecorationProvider"
			| "unregister_file_decoration_provider"
			| "unregister_decoration_provider"
			| "MainThreadDecorationsShape.unregisterDecorationProvider"
	);

	let IsTextRegister = matches!(
		Method,
		"registerTextContentProvider"
			| "registerTextDocumentContentProvider"
			| "register_text_document_content_provider"
			| "register_text_content_provider"
			| "MainThreadDocumentContentProvidersShape.registerTextContentProvider"
	);

	let IsTextUnregister = matches!(
		Method,
		"unregisterTextContentProvider"
			| "unregisterTextDocumentContentProvider"
			| "unregister_text_document_content_provider"
			| "unregister_text_content_provider"
			| "MainThreadDocumentContentProvidersShape.unregisterTextContentProvider"
	);

	if !(IsDecorationRegister
		|| IsDecorationUnregister
		|| IsTextRegister
		|| IsTextUnregister)
	{
		return false;
	}

	let Some(Handle) = HandleOf(Params) else {
		dev_log!(
			"extensions",
			"[LanguageFeatures] provider boundary '{}' carried no readable \
			 handle; ignoring",
			Method
		);

		return true;
	};

	if IsDecorationUnregister || IsTextUnregister {
		Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.UnregisterProvider(Handle);

		return true;
	}

	let ProviderKind = match IsDecorationRegister {
		true => ProviderType::Enum::FileDecoration,

		false => ProviderType::Enum::TextDocumentContent,
	};

	let Dto = match IsDecorationRegister {
		true => {
			ProviderRegistrationDTO {
				ExtensionIdentifier:json!(LabelOf(Params)),

				Handle,

				Options:Some(Params.clone()),

				ProviderType:ProviderKind,

				Selector:json!([{ "language": "*" }]),

				SideCarIdentifier:"cocoon-main".to_string(),
			}
		},

		false => {
			let Scheme = SchemeOf(Params);

			let Selector = match Scheme.is_empty() {
				true => json!([{ "language": "*" }]),

				false => {
					json!([{ "language": "*", "scheme": Scheme.clone() }])
				},
			};

			ProviderRegistrationDTO {
				ExtensionIdentifier:json!(ExtensionOf(Params)),

				Handle,

				Options:Some(json!({ "scheme": Scheme })),

				ProviderType:ProviderKind,

				Selector,

				SideCarIdentifier:"cocoon-main".to_string(),
			}
		},
	};

	Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(Handle, Dto);

	dev_log!(
		"extensions",
		"[LanguageFeatures] stored {:?} provider handle={}",
		ProviderKind,
		Handle
	);

	true
}

/// Derives a stable `u32` provider handle from a provider identifier using the
/// same wrapping x31 byte fold as the typed auth/task handlers.
fn HandleFor(Identifier:&str) -> u32 {
	Identifier
		.as_bytes()
		.iter()
		.fold(0u32, |Acc, Byte| Acc.wrapping_mul(31).wrapping_add(*Byte as u32))
}

/// Maps a `register_*_provider` method name to its `ProviderType` and
/// registers it, returning whether the method was recognised.
pub fn Fn(Method:&str, Params:Value, Service:&CocoonServiceImpl) -> bool {
	if HandleProviderBoundary(Method, &Params, &Service.Environment) {
		return true;
	}

	// Legacy snake_case file-system provider notifications: record/remove the
	// scheme → handle entry in the shared provider registry. The language-
	// feature registration below only tracks the handle and does not drive
	// the file-system bridge.
	if Method == "register_file_system_provider" {
		match Registry::RegisterFromParams(&Params) {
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
		let Removed = Registry::UnregisterFromParams(&Params);

		let Handle = match &Removed {
			Some(Registration) => Some(Registration.Handle),

			None => Registry::NumberAt(&Params, "handle", 0),
		};

		if let Some(Handle) =
			Handle.and_then(|Handle| u32::try_from(Handle).ok())
		{
			Service
				.Environment
				.ApplicationState
				.Extension
				.ProviderRegistration
				.UnregisterProvider(Handle);
		}

		dev_log!(
			"provider-register",
			"[FileSystemProvider] legacy notification unregister removed={}",
			Removed.is_some()
		);

		return true;
	}

	// Authentication and task providers carry their identity in dedicated
	// fields rather than `language_selector`; build the DTO the same way the
	// typed `Auth::RegisterAuthenticationProvider` and
	// `Task::RegisterTaskProvider` handlers do so session lookup and task
	// dispatch find them.
	match Method {
		"register_authentication_provider" => {
			let ID = M!(Params |> Key("id") |> Texted |> Or("") |> Genic);

			let Handle = HandleFor(&ID);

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

			Service
				.Environment
				.ApplicationState
				.Extension
				.ProviderRegistration
				.RegisterProvider(Handle, DTO);

			return true;
		},

		"register_task_provider" => {
			let TaskType =
				M!(Params |> Key("type") |> Texted |> Or("") |> Genic);

			let ProvidedHandle = HandleOf(&Params);

			let ExistingHandle = Service
				.Environment
				.ApplicationState
				.Feature
				.Tasks
				.ProviderHandleForType(&TaskType);

			let Handle = ProvidedHandle
				.or(ExistingHandle)
				.unwrap_or_else(|| HandleFor(&TaskType));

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

			Service
				.Environment
				.ApplicationState
				.Extension
				.ProviderRegistration
				.RegisterProvider(Handle, DTO);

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
