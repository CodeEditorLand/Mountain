//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Impl::ImplVineHost: host trait
//!
//! ## Contract
//!
//! - Implements `Vine::Host::VineHost::HostVineHost`: renderer emit, provider
//!   registration, command registry, terminal creation and language provider
//!   registration. `IPCProvider` returns the shared
//!   `Common::Workbench::IPC::Provider::IPCProviderTrait` object.
//! - `MUST` keep `RegisterLanguageProvider` selector/options shapes so
//!   authentication, task, file-system and language provider registrations
//!   survive the gRPC path.
//!
//! ## Limits
//!
//! - `EmitToRenderer` routes through `IPC::SkyEmit::LogSkyEmit` (which emits
//!   through `EmitOn::Fn` and logs/accounts the outcome) and drops the `Result`
//!   because the host trait returns `()`; `RegisterLanguageProvider` answers
//!   `false` for an unknown provider type.

impl Vine::Host::VineHost::HostVineHost
	for MountainVinegRPCServiceMountainVinegRPCService
{
	fn ApplicationState(
		&self,
	) -> &dyn Vine::Host::ApplicationStateAccess::HostApplicationStateAccess
	{
		self
	}

	fn EmitToRenderer(&self, Channel: &str, Payload: serde_json::Value) {
		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&self.ApplicationHandle,
			Channel,
			Payload,
		);
	}

	fn RendererEmitter(
		&self,
	) -> Arc<dyn Vine::Host::RendererEmitter::HostRendererEmitter> {
		Arc::new(crate::Vine::Server::VineHostImpl::TauriRendererEmitter::VineHostImplTauriRendererEmitter::New(
			self.ApplicationHandle.clone(),
		))
	}

	fn IPCProvider(
		&self,
	) -> Arc<dyn Common::Workbench::IPC::Provider::IPCProviderTrait> {
		Arc::new(VineIPCProvider::MountainVinegRPCServiceVineIPCProvider)
	}

	fn UnregisterProvider(&self, Handle: u32) {
		#[cfg(not(feature = "ReactorExtensionState"))]
		self.RunTime
			.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.LanguageProviders
			.remove(&u64::from(Handle));

		#[cfg(feature = "ReactorExtensionState")]
		self.RunTime
			.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.UnregisterProviderDetached(Handle);
	}

	fn RegisterCommandInRegistry(
		&self,

		CommandID: &str,

		SideCarIdentifier: &str,
	) {
		#[cfg(feature = "ReactorRegistry")]
		{
			// The Vine host trait method is synchronous, while the reactor
			// `RegisterCommand` writer is async. Register on the application
			// runtime so the gRPC notification path never blocks a worker on
			// the actor's reply.
			let RunTime = self.RunTime.clone();

			let CommandID = CommandID.to_string();

			let SideCarIdentifier = SideCarIdentifier.to_string();

			Hosted::Execution::Spawn::Tauri(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					use tauri::Wry;

				use crate::Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler;

					RunTime
						.Environment
						.ApplicationState
						.Extension
						.Registry
						.RegisterCommand(
							CommandID.clone(),
							CommandHandler::<Wry>::Proxied {
								CommandIdentifier: CommandID,
								SideCarIdentifier,
							},
						)
						.await;
				},
			);
		}

		#[cfg(not(feature = "ReactorRegistry"))]
		{
			self.RunTime
				.Environment
				.ApplicationState
				.Extension
				.Registry
				.RegisterCommand(
					CommandID.to_string(),
					CommandHandler::<Wry>::Proxied {
						CommandIdentifier: CommandID.to_string(),
						SideCarIdentifier: SideCarIdentifier.to_string(),
					},
				);

			use tauri::Wry;

			use crate::Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler;
		}
	}

	fn UnregisterCommandInRegistry(&self, CommandID: &str) {
		#[cfg(feature = "ReactorRegistry")]
		{
			// See `RegisterCommandInRegistry`: the host trait method is
			// synchronous, so the async reactor writer runs on the application
			// runtime.
			let RunTime = self.RunTime.clone();

			let CommandID = CommandID.to_string();

			Hosted::Execution::Spawn::Tauri(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					RunTime
						.Environment
						.ApplicationState
						.Extension
						.Registry
						.UnregisterCommand(&CommandID)
						.await;
				},
			);
		}

		#[cfg(not(feature = "ReactorRegistry"))]
		{
			self.RunTime
				.Environment
				.ApplicationState
				.Extension
				.Registry
				.CommandRegistry
				.remove(CommandID);
		}
	}

	fn SpawnSendTextToTerminal(&self, TerminalID: u64, Text: String) {
		let RunTime = self.RunTime.clone();

		Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				M!(crate::IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn(
					RunTime,

					vec![serde_json::json!(TerminalID), serde_json::json!(Text)],
				)
				.await |> Best_Effort(|Error| crate::dev_log!(
					"terminal",

					"warn: [Vine] SpawnSendTextToTerminal failed for terminal \
					 {}: {}",
					TerminalID,

					Error
				)));
			},
		);
	}

	fn SpawnDisposeTerminal(&self, TerminalID: u64) {
		let RunTime = self.RunTime.clone();

		Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				M!(crate::IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn(
					RunTime,

					vec![serde_json::json!(TerminalID)],
				)
				.await |> Best_Effort(|Error| crate::dev_log!(
					"terminal",

					"warn: [Vine] SpawnDisposeTerminal failed for terminal {}: \
					 {}",
					TerminalID,

					Error
				)));
			},
		);
	}

	fn CreateTerminal<'a>(
		&'a self,

		Options: &'a serde_json::Value,
	) -> futures::future::BoxFuture<'a, Option<serde_json::Value>> {
		let Options = Options.clone();

		let Environment = self.RunTime.Environment.clone();

		use Common::{
			Environment::Requires::EnvironmentRequires as _,
			Services::Surface::{
				Terminal,
				Terminal::Provider::TerminalProviderTrait as _,
			},
		};

		Box::pin(async move {
			let Provider: Arc<dyn Terminal::Provider::TerminalProviderTrait> =
				Environment.Require();

			Provider.CreateTerminal(Options).await.ok()
		})
	}

	fn RegisterLanguageProvider(
		&self,

		Handle: u32,

		TypeName: &str,

		Payload: &serde_json::Value,
	) -> bool {
		let ProvType = Compositional::Lookup! {
			Match: TypeName,

			Rows: {
				"hover" => ProviderType::DTOProviderType::Hover,

				"completion" | "completion_item" => ProviderType::DTOProviderType::Completion,

				"signature_help" => ProviderType::DTOProviderType::SignatureHelp,

				"definition" => ProviderType::DTOProviderType::Definition,

				"type_definition" => ProviderType::DTOProviderType::TypeDefinition,

				"implementation" => ProviderType::DTOProviderType::Implementation,

				"reference" | "references" => ProviderType::DTOProviderType::References,

				"document_symbol" | "document_symbols" => ProviderType::DTOProviderType::DocumentSymbol,

				"workspace_symbol" | "workspace_symbols" => ProviderType::DTOProviderType::WorkspaceSymbol,

				"code_action" | "code_actions" => ProviderType::DTOProviderType::CodeAction,

				"code_lens" => ProviderType::DTOProviderType::CodeLens,

				"document_highlight" => ProviderType::DTOProviderType::DocumentHighlight,

				"document_formatting" => ProviderType::DTOProviderType::DocumentFormatting,

				"document_range_formatting" => ProviderType::DTOProviderType::DocumentRangeFormatting,

				"on_type_formatting" => ProviderType::DTOProviderType::OnTypeFormatting,

				"rename" => ProviderType::DTOProviderType::Rename,

				"folding_range" => ProviderType::DTOProviderType::FoldingRange,

				"selection_range" => ProviderType::DTOProviderType::SelectionRange,

				"semantic_tokens" => ProviderType::DTOProviderType::SemanticTokens,

				"inline_completion" | "inline_completions" | "inline_completion_item" => ProviderType::DTOProviderType::InlineCompletion,

				"document_link" => ProviderType::DTOProviderType::DocumentLink,

				"color" => ProviderType::DTOProviderType::Color,

				"declaration" => ProviderType::DTOProviderType::Declaration,

				"inlay_hints" => ProviderType::DTOProviderType::InlayHint,

				"type_hierarchy" => ProviderType::DTOProviderType::TypeHierarchy,

				"call_hierarchy" => ProviderType::DTOProviderType::CallHierarchy,

				"linked_editing_range" => ProviderType::DTOProviderType::LinkedEditingRange,

				"evaluatable_expression" => ProviderType::DTOProviderType::EvaluatableExpression,

				"inline_values" => ProviderType::DTOProviderType::InlineValues,

				"inline_edit" => ProviderType::DTOProviderType::InlineEdit,

				"mapped_edits" => ProviderType::DTOProviderType::MappedEdits,

				"multi_document_highlight" => ProviderType::DTOProviderType::MultiDocumentHighlight,

				"document_drop_edit" => ProviderType::DTOProviderType::DocumentDropEdit,

				"document_paste_edit" => ProviderType::DTOProviderType::DocumentPasteEdit,

				"notebook_content" => ProviderType::DTOProviderType::NotebookContent,

				"notebook_serializer" => ProviderType::DTOProviderType::NotebookSerializer,

				"remote_authority_resolver" => ProviderType::DTOProviderType::RemoteAuthorityResolver,

				"resource_label_formatter" => ProviderType::DTOProviderType::ResourceLabelFormatter,

				"terminal_link" => ProviderType::DTOProviderType::TerminalLink,

				"terminal_profile" => ProviderType::DTOProviderType::TerminalProfile,

				"text_document_content" => ProviderType::DTOProviderType::TextDocumentContent,

				"uri_handler" => ProviderType::DTOProviderType::URIHandler,

				"external_uri_opener" => ProviderType::DTOProviderType::ExternalURIOpener,

				"file_decoration" => ProviderType::DTOProviderType::FileDecoration,

				"file_system" => ProviderType::DTOProviderType::FileSystem,

				"authentication" => ProviderType::DTOProviderType::Authentication,

				"task" => ProviderType::DTOProviderType::Task,

				"debug_adapter" => ProviderType::DTOProviderType::DebugAdapter,

				"debug_configuration" => ProviderType::DTOProviderType::DebugConfiguration,

				"document_range_semantic_tokens" => ProviderType::DTOProviderType::DocumentRangeSemanticTokens,

				"new_symbol_names" => ProviderType::DTOProviderType::NewSymbolNames,

				"structural_diff" => ProviderType::DTOProviderType::StructuralDiff,

				"tree_view" => ProviderType::DTOProviderType::TreeView,
			},

			Fallback: return false,
		};

		// Authentication and task providers carry their identity in dedicated
		// fields rather than a language selector. Build the same selector and
		// options shapes the typed handlers use so `GetAuthenticationSession`
		// (which matches `[{"provider": id}]`) and task dispatch find them.
		let (Selector, Options) = match ProvType {
			ProviderType::DTOProviderType::Authentication => {
				(
					serde_json::json!([{ "provider": M!(Alias_Valued(
					Payload,
					"id",
					"providerId",
					serde_json::json!("")
				)) }]),
					Some(serde_json::json!({
						"label": M!(Alias_Valued(
							Payload,

							"label",

							"label",

							serde_json::json!("")
						)),
						"supportsMultipleAccounts": M!(Alias_Valued(
							Payload,

							"supportsMultipleAccounts",

							"supports_multiple_accounts",

							serde_json::json!(false)
						)),
					})),
				)
			},

			ProviderType::DTOProviderType::Task => {
				(
					serde_json::json!([{ "language": "*" }]),
					Some(serde_json::json!({ "type": M!(Alias_Valued(
					Payload,
					"type",
					"type",
					serde_json::json!("")
				)) })),
				)
			},

			ProviderType::DTOProviderType::FileSystem => {
				let Scheme = M!(Alias_Valued(
					Payload,
					"scheme",
					"scheme",
					serde_json::json!("")
				));

				(
					match Scheme.as_str() {
						Some(Text) if !Text.is_empty() => {
							serde_json::json!([{ "scheme": Text }])
						},

						_ => serde_json::json!([{ "language": "*" }]),
					},
					Some(serde_json::json!({ "scheme": Scheme })),
				)
			},

			_ => {
				let Selector = M!(Alias_Valued(
					Payload,
					"languageSelector",
					"language_selector",
					serde_json::json!([{"language":"*"}])
				));

				// Persist the sender's registration options so semantic-token
				// legends, trigger characters and edit kinds survive the gRPC
				// registration path instead of being dropped.
				let Options = match Payload.get("options") {
					Some(Options) if !Options.is_null() => {
						Some(Options.clone())
					},

					_ => Some(Payload.clone()),
				};

				(Selector, Options)
			},
		};

		let DTO = ProviderRegistrationDTO {
			ExtensionIdentifier: M!(Alias_Valued(
				Payload,
				"extensionId",
				"extension_id",
				serde_json::Value::Null
			)),

			Handle,

			Options,

			ProviderType: ProvType,

			Selector,

			SideCarIdentifier: "cocoon-main".to_string(),
		};

		#[cfg(not(feature = "ReactorExtensionState"))]
		self.RunTime
			.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(Handle, DTO);

		#[cfg(feature = "ReactorExtensionState")]
		self.RunTime
			.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProviderDetached(Handle, DTO);

		use Common::LanguageFeature::DTO::ProviderType;

		use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO;

		true
	}
}

use std::sync::Arc;

use super::super::{
	super::VineIPCProvider,
	MountainVinegRPCServiceMountainVinegRPCService,
};
