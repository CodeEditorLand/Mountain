//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Impl::ImplVineHost: host trait
//!
//! ## Contract
//!
//! - Implements `Vine::Host::VineHost::Trait`: renderer emit, provider
//!   registration, command registry, terminal creation, SCM registration and
//!   language provider registration.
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

impl Vine::Host::VineHost::Trait for Struct {
	fn ApplicationState(
		&self,
	) -> &dyn Vine::Host::ApplicationStateAccess::Trait {
		self
	}

	fn EmitToRenderer(&self, Channel:&str, Payload:serde_json::Value) {
		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&self.ApplicationHandle,
			Channel,
			Payload,
		);
	}

	fn RendererEmitter(&self) -> Arc<dyn Vine::Host::RendererEmitter::Trait> {
		Arc::new(crate::Vine::Server::VineHostImpl::TauriRendererEmitter::Struct::New(
			self.ApplicationHandle.clone(),
		))
	}

	fn IPCProvider(&self) -> Arc<dyn Vine::Host::IPCProvider::Trait> {
		Arc::new(VineIPCProvider::Struct)
	}

	fn UnregisterProvider(&self, Handle:u32) {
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

		CommandID:&str,

		SideCarIdentifier:&str,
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

			tauri::async_runtime::spawn(async move {
				use tauri::Wry;

				use crate::Environment::CommandProvider::Types::CommandHandler::Enum as CommandHandler;

				RunTime
					.Environment
					.ApplicationState
					.Extension
					.Registry
					.RegisterCommand(
						CommandID.clone(),
						CommandHandler::<Wry>::Proxied {
							CommandIdentifier:CommandID,
							SideCarIdentifier,
						},
					)
					.await;
			});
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
						CommandIdentifier:CommandID.to_string(),
						SideCarIdentifier:SideCarIdentifier.to_string(),
					},
				);

			use tauri::Wry;

			use crate::Environment::CommandProvider::Types::CommandHandler::Enum as CommandHandler;
		}
	}

	fn UnregisterCommandInRegistry(&self, CommandID:&str) {
		#[cfg(feature = "ReactorRegistry")]
		{
			// See `RegisterCommandInRegistry`: the host trait method is
			// synchronous, so the async reactor writer runs on the application
			// runtime.
			let RunTime = self.RunTime.clone();

			let CommandID = CommandID.to_string();

			tauri::async_runtime::spawn(async move {
				RunTime
					.Environment
					.ApplicationState
					.Extension
					.Registry
					.UnregisterCommand(&CommandID)
					.await;
			});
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

	fn SpawnSendTextToTerminal(&self, TerminalID:u64, Text:String) {
		let RunTime = self.RunTime.clone();

		tauri::async_runtime::spawn(async move {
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
		});
	}

	fn SpawnDisposeTerminal(&self, TerminalID:u64) {
		let RunTime = self.RunTime.clone();

		tauri::async_runtime::spawn(async move {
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
		});
	}

	fn CreateTerminal<'a>(
		&'a self,

		Options:&'a serde_json::Value,
	) -> futures::future::BoxFuture<'a, Option<serde_json::Value>> {
		let Options = Options.clone();

		let Environment = self.RunTime.Environment.clone();

		use Common::{
			Environment::Requires::Trait as _,
			Terminal,
			Terminal::Provider::Trait as _,
		};

		Box::pin(async move {
			let Provider:Arc<dyn Terminal::Provider::Trait> =
				Environment.Require();

			Provider.CreateTerminal(Options).await.ok()
		})
	}

	fn RegisterSCMInRegistry(
		&self,

		Handle:u32,

		SCMID:&str,

		Label:&str,

		_ExtID:&str,
	) {
		let DTO = Provider::Struct {
			AcceptInputCommand:None,

			CommitTemplate:None,

			Count:None,

			Handle,

			IconPath:None,

			Identifier:SCMID.to_string(),

			InputBox:None,

			InputBoxDocumentURI:None,

			Label:Label.to_string(),

			ParentHandle:None,

			RootURI:None,
		};

		#[cfg(not(feature = "ReactorDiagnostics"))]
		let _ = self
			.RunTime
			.Environment
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.insert(u64::from(Handle), DTO);

		#[cfg(feature = "ReactorDiagnostics")]
		{
			// The Vine host trait method is synchronous, while the reactor
			// `InsertProvider` writer is async. Register on the application
			// runtime so the gRPC notification path never blocks a worker on
			// the actor's reply.
			let RunTime = self.RunTime.clone();

			tauri::async_runtime::spawn(async move {
				RunTime
					.Environment
					.ApplicationState
					.Feature
					.Markers
					.Handle
					.InsertProvider(u64::from(Handle), DTO)
					.await;
			});
		}

		use Common::SourceControlManagement::DTO::Provider;
	}

	fn CreateSourceControl<'a>(
		&'a self,

		Payload:serde_json::Value,
	) -> futures::future::BoxFuture<'a, ()> {
		let Environment = self.RunTime.Environment.clone();

		use Common::{
			Environment::Requires::Trait as _,
			SourceControlManagement,
		};

		Box::pin(async move {
			let Provider:Arc<dyn SourceControlManagement::Provider::Trait> =
				Environment.Require();

			let _ = Provider.CreateSourceControl(Payload).await;
		})
	}

	fn UpdateSourceControlGroup<'a>(
		&'a self,

		SCMHandle:u32,

		Payload:serde_json::Value,
	) -> futures::future::BoxFuture<'a, ()> {
		let Environment = self.RunTime.Environment.clone();

		use Common::{
			Environment::Requires::Trait as _,
			SourceControlManagement,
		};

		Box::pin(async move {
			let Provider:Arc<dyn SourceControlManagement::Provider::Trait> =
				Environment.Require();

			let _ = Provider.UpdateSourceControlGroup(SCMHandle, Payload).await;
		})
	}

	fn RegisterLanguageProvider(
		&self,

		Handle:u32,

		TypeName:&str,

		Payload:&serde_json::Value,
	) -> bool {
		let ProvType = Compositional::Lookup! {
			Match: TypeName,

			Rows: {
				"hover" => ProviderType::Enum::Hover,

				"completion" | "completion_item" => ProviderType::Enum::Completion,

				"signature_help" => ProviderType::Enum::SignatureHelp,

				"definition" => ProviderType::Enum::Definition,

				"type_definition" => ProviderType::Enum::TypeDefinition,

				"implementation" => ProviderType::Enum::Implementation,

				"reference" | "references" => ProviderType::Enum::References,

				"document_symbol" | "document_symbols" => ProviderType::Enum::DocumentSymbol,

				"workspace_symbol" | "workspace_symbols" => ProviderType::Enum::WorkspaceSymbol,

				"code_action" | "code_actions" => ProviderType::Enum::CodeAction,

				"code_lens" => ProviderType::Enum::CodeLens,

				"document_highlight" => ProviderType::Enum::DocumentHighlight,

				"document_formatting" => ProviderType::Enum::DocumentFormatting,

				"document_range_formatting" => ProviderType::Enum::DocumentRangeFormatting,

				"on_type_formatting" => ProviderType::Enum::OnTypeFormatting,

				"rename" => ProviderType::Enum::Rename,

				"folding_range" => ProviderType::Enum::FoldingRange,

				"selection_range" => ProviderType::Enum::SelectionRange,

				"semantic_tokens" => ProviderType::Enum::SemanticTokens,

				"inline_completion" | "inline_completions" | "inline_completion_item" => ProviderType::Enum::InlineCompletion,

				"document_link" => ProviderType::Enum::DocumentLink,

				"color" => ProviderType::Enum::Color,

				"declaration" => ProviderType::Enum::Declaration,

				"inlay_hints" => ProviderType::Enum::InlayHint,

				"type_hierarchy" => ProviderType::Enum::TypeHierarchy,

				"call_hierarchy" => ProviderType::Enum::CallHierarchy,

				"linked_editing_range" => ProviderType::Enum::LinkedEditingRange,

				"evaluatable_expression" => ProviderType::Enum::EvaluatableExpression,

				"inline_values" => ProviderType::Enum::InlineValues,

				"inline_edit" => ProviderType::Enum::InlineEdit,

				"mapped_edits" => ProviderType::Enum::MappedEdits,

				"multi_document_highlight" => ProviderType::Enum::MultiDocumentHighlight,

				"document_drop_edit" => ProviderType::Enum::DocumentDropEdit,

				"document_paste_edit" => ProviderType::Enum::DocumentPasteEdit,

				"notebook_content" => ProviderType::Enum::NotebookContent,

				"notebook_serializer" => ProviderType::Enum::NotebookSerializer,

				"remote_authority_resolver" => ProviderType::Enum::RemoteAuthorityResolver,

				"resource_label_formatter" => ProviderType::Enum::ResourceLabelFormatter,

				"terminal_link" => ProviderType::Enum::TerminalLink,

				"terminal_profile" => ProviderType::Enum::TerminalProfile,

				"text_document_content" => ProviderType::Enum::TextDocumentContent,

				"uri_handler" => ProviderType::Enum::URIHandler,

				"external_uri_opener" => ProviderType::Enum::ExternalURIOpener,

				"file_decoration" => ProviderType::Enum::FileDecoration,

				"file_system" => ProviderType::Enum::FileSystem,

				"authentication" => ProviderType::Enum::Authentication,

				"task" => ProviderType::Enum::Task,

				"debug_adapter" => ProviderType::Enum::DebugAdapter,

				"debug_configuration" => ProviderType::Enum::DebugConfiguration,

				"document_range_semantic_tokens" => ProviderType::Enum::DocumentRangeSemanticTokens,

				"new_symbol_names" => ProviderType::Enum::NewSymbolNames,

				"structural_diff" => ProviderType::Enum::StructuralDiff,

				"tree_view" => ProviderType::Enum::TreeView,
			},

			Fallback: return false,
		};

		// Authentication and task providers carry their identity in dedicated
		// fields rather than a language selector. Build the same selector and
		// options shapes the typed handlers use so `GetAuthenticationSession`
		// (which matches `[{"provider": id}]`) and task dispatch find them.
		let (Selector, Options) = match ProvType {
			ProviderType::Enum::Authentication => {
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

			ProviderType::Enum::Task => {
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

			ProviderType::Enum::FileSystem => {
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
			ExtensionIdentifier:M!(Alias_Valued(
				Payload,
				"extensionId",
				"extension_id",
				serde_json::Value::Null
			)),

			Handle,

			Options,

			ProviderType:ProvType,

			Selector,

			SideCarIdentifier:"cocoon-main".to_string(),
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

		use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO;

		true
	}

	fn UpdateSCMGroupMarkers(
		&self,

		SCMHandle:u32,

		GroupID:&str,

		ResourceStates:&serde_json::Value,
	) {
		#[cfg(not(feature = "ReactorDiagnostics"))]
		crate::Vine::Server::VineHostImpl::UpdateSCMGroupMarkers::Fn(
			&self.RunTime,
			SCMHandle,
			GroupID,
			ResourceStates,
		);

		#[cfg(feature = "ReactorDiagnostics")]
		{
			// The Vine host trait method is synchronous, while the reactor
			// `SetGroupResources` writer is async. Persist on the application
			// runtime so the gRPC notification path never blocks a worker on
			// the actor's reply.
			let RunTime = self.RunTime.clone();

			let GroupID = GroupID.to_string();

			let ResourceStates = ResourceStates.clone();

			tauri::async_runtime::spawn(async move {
				crate::Vine::Server::VineHostImpl::UpdateSCMGroupMarkers::Fn(
					&RunTime,
					SCMHandle,
					&GroupID,
					&ResourceStates,
				)
				.await;
			});
		}
	}
}

use std::sync::Arc;

use super::super::{super::VineIPCProvider, Struct};
