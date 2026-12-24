//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Impl::ImplVineHost: host trait
//!
//! ## Contract
//!
//! - Implements `Vine::Host::VineHost::Trait`: renderer emit, provider registration,
//!   command registry, terminal creation, SCM registration and language
//!   provider registration.
//! - `MUST` keep `RegisterLanguageProvider` selector/options shapes so
//!   authentication, task, file-system and language provider registrations
//!   survive the gRPC path.
//!
//! ## Limits
//!
//! - `EmitToRenderer` discards the emit result; `RegisterLanguageProvider`
//!   answers `false` for an unknown provider type.

use std::sync::Arc;

use super::super::Struct;

use super::super::super::VineIPCProvider;

impl Vine::Host::VineHost::Trait for Struct {
	fn ApplicationState(&self) -> &dyn Vine::Host::ApplicationStateAccess::Trait {
		self
	}

	fn EmitToRenderer(&self, Channel:&str, Payload:serde_json::Value) {
		let _ = crate::Transport::RendererAdapter::Operations::EmitOn::Fn(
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
		self.RunTime
			.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.LanguageProviders
			.remove(&u64::from(Handle));
	}

	fn RegisterCommandInRegistry(
		&self,

		CommandID:&str,

		SideCarIdentifier:&str,
	) {
		use tauri::Wry;

		use crate::Environment::CommandProvider::Types::CommandHandler::Enum as CommandHandler;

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
	}

	fn UnregisterCommandInRegistry(&self, CommandID:&str) {
		self.RunTime
			.Environment
			.ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.remove(CommandID);
	}

	fn SpawnSendTextToTerminal(&self, TerminalID:u64, Text:String) {
		let RunTime = self.RunTime.clone();

		tauri::async_runtime::spawn(async move {
			let _ = crate::IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn(
				RunTime,

				vec![serde_json::json!(TerminalID), serde_json::json!(Text)],
			)
			.await;
		});
	}

	fn SpawnDisposeTerminal(&self, TerminalID:u64) {
		let RunTime = self.RunTime.clone();

		tauri::async_runtime::spawn(async move {
			let _ =
				crate::IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn(
					RunTime,
					vec![serde_json::json!(TerminalID)],
				)
				.await;
		});
	}

	fn CreateTerminal<'a>(
		&'a self,

		Options:&'a serde_json::Value,
	) -> futures::future::BoxFuture<'a, Option<serde_json::Value>> {
		use Common::{
			Environment::Requires::Trait as _,
			Terminal,
			Terminal::Provider::Trait as _,
		};

		let Options = Options.clone();

		let Environment = self.RunTime.Environment.clone();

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
		use Common::SourceControlManagement::DTO::Provider;

		let Dto = Provider::Struct {
			AcceptInputCommand:None,

			CommitTemplate:None,

			Count:None,

			Handle,

			Identifier:SCMID.to_string(),

			InputBox:None,

			Label:Label.to_string(),

			RootURI:None,
		};

		let _ = self
			.RunTime
			.Environment
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.insert(u64::from(Handle), Dto);
	}

	fn CreateSourceControl<'a>(
		&'a self,

		Payload:serde_json::Value,
	) -> futures::future::BoxFuture<'a, ()> {
		use Common::{
			Environment::Requires::Trait as _,
			SourceControlManagement,
		};

		let Environment = self.RunTime.Environment.clone();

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
		use Common::{
			Environment::Requires::Trait as _,
			SourceControlManagement,
		};

		let Environment = self.RunTime.Environment.clone();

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
		use Common::LanguageFeature::DTO::ProviderType;

		use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO;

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
				let ProviderID = M!(Alias_Valued(
					Payload,
					"id",
					"providerId",
					serde_json::json!("")
				));

				(
					serde_json::json!([{ "provider": ProviderID }]),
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
				let TaskType = M!(Alias_Valued(
					Payload,
					"type",
					"type",
					serde_json::json!("")
				));

				(
					serde_json::json!([{ "language": "*" }]),
					Some(serde_json::json!({ "type": TaskType })),
				)
			},

			ProviderType::Enum::FileSystem => {
				let Scheme = M!(Alias_Valued(
					Payload,
					"scheme",
					"scheme",
					serde_json::json!("")
				));

				let Selector = match Scheme.as_str() {
					Some(Text) if !Text.is_empty() => {
						serde_json::json!([{ "scheme": Text }])
					},

					_ => serde_json::json!([{ "language": "*" }]),
				};

				(Selector, Some(serde_json::json!({ "scheme": Scheme })))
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

		let Dto = ProviderRegistrationDTO {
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

		self.RunTime
			.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(Handle, Dto);

		true
	}

	fn UpdateSCMGroupMarkers(
		&self,

		SCMHandle:u32,

		GroupID:&str,

		ResourceStates:&serde_json::Value,
	) {
		crate::Vine::Server::VineHostImpl::UpdateSCMGroupMarkers::Fn(
			&self.RunTime,
			SCMHandle,
			GroupID,
			ResourceStates,
		);
	}
}
