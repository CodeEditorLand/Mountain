//! # LibraryMountain::IPC::ReactorConformance::Providers::Catalog::ProtocolMapping: provider catalog protocol mapping checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the `"catalog-protocol-mappings"` check:
//!   `protocols().len()` equals `Summary.protocols`;
//!   `ExtHostLanguageFeatures` is not a protocol; protocol keys start with
//!   `ExtHost`, shapes end with `Shape`, `has_provider_callback` mirrors
//!   `provider_callbacks`, methods start with `$` and have wire
//!   `<protocol>$<suffix>`, every wire passes `Is_Protocol_Wire`, method and
//!   callback names are sorted and unique, callbacks are methods, and a
//!   missing method is rejected; pins the protocol-wire truth table.
//! - With `Surface_Generated` and `ReactorSchema` compiled, also pins 36
//!   protocols, 33 protocols with a provider callback, 16 protocol-mapped
//!   APIs, the authentication, comments, chat, language-model tools,
//!   embeddings and AI-embedding protocols and the 16-entry API/protocol
//!   mapping table; `FileDecoration` maps to the provider kind through
//!   `window.registerFileDecorationProvider`.
//!
//! ## Limits
//!
//! - Catalog protocol metadata is declared fact coverage, not a live protocol
//!   exchange.

/// Builds the `catalog-protocol-mappings` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("catalog-protocol-mappings", Endpoint, Family, || {
		let Catalog = Catalog::Current();

		let Summary = Catalog.summary();

		assert_eq!(
			Catalog.protocols().len(),
			Summary.protocols
		);

		assert!(
			Catalog
				.protocol("ExtHostLanguageFeatures")
				.is_none()
		);

		let mut Protocol_Keys:Vec<&str> = Vec::new();

		for Protocol in Catalog.protocols() {
			Protocol_Keys.push(Protocol.key.as_str());

			assert!(
				Protocol.key.starts_with("ExtHost"),
				"protocol key {} is not an ExtHost target",
				Protocol.key
			);

			assert!(
				Protocol.shape.ends_with("Shape"),
				"protocol shape {} is not a Shape",
				Protocol.shape
			);

			assert_eq!(
				Protocol.has_provider_callback(),
				!Protocol.provider_callbacks.is_empty()
			);

			let mut Method_Names:Vec<&str> = Vec::new();

			for Method in &Protocol.methods {
				Method_Names.push(Method.name.as_str());

				assert!(
					Method.name.starts_with('$'),
					"protocol method {} lacks $",
					Method.name
				);

				let Suffix = Method
					.name
					.strip_prefix('$')
					.unwrap_or(&Method.name);

				assert_eq!(
					Method.wire,
					format!("{}${}", Protocol.key, Suffix)
				);

				assert!(
					Is_Protocol_Wire(&Method.wire),
					"{} must be detected as a protocol wire",
					Method.wire
				);
			}

			assert!(
				Method_Names
					.windows(2)
					.all(|Pair| Pair[0] < Pair[1]),
				"{} methods must be sorted and unique",
				Protocol.key
			);

			let mut Callback_Names:Vec<&str> = Vec::new();

			for Callback in &Protocol.provider_callbacks {
				Callback_Names.push(Callback.as_str());

				assert!(
					Protocol.has_method(Callback),
					"{} callback {Callback} is not a method",
					Protocol.key
				);
			}

			assert!(
				Callback_Names
					.windows(2)
					.all(|Pair| Pair[0] < Pair[1]),
				"{} callbacks must be sorted and unique",
				Protocol.key
			);

			assert!(
				!Is_Protocol_Wire(&format!(
					"{}$$reactorConformanceMissing",
					Protocol.key
				)),
				"{} must reject a missing method",
				Protocol.key
			);
		}

		assert!(
			Protocol_Keys
				.windows(2)
				.all(|Pair| Pair[0] < Pair[1]),
			"protocol keys must be sorted and unique"
		);

		for (Wire, Expected) in [
			("ExtHostAuthentication$getSession", true),
			(
				"ExtHostAuthentication$registerXaaAuthProvider",
				true,
			),
			("ExtHostComments$provideCommentingRanges", true),
			(
				"ExtHostChatProvider$\
				 provideLanguageModelChatInfo",
				true,
			),
			("ExtHostLanguageModelTools$invokeTool", true),
			("ExtHostEmbeddings$provideEmbeddings", true),
			("ExtHostAiSettingsSearch$startSearch", true),
			("ExtHostAuthentication$notARealMethod", false),
			("ExtHostNotAProtocol$getSession", false),
			("no-dollar-sign", false),
			("$getSession", false),
			("ExtHostAuthentication$", false),
		] {
			assert_eq!(
				Is_Protocol_Wire(Wire),
				Expected,
				"Is_Protocol_Wire({Wire})"
			);
		}

		#[cfg(all(
			feature = "Surface_Generated",
			feature = "ReactorSchema"
		))]
		{
			assert_eq!(Summary.protocols, 36);

			assert_eq!(
				Summary.protocols_with_provider_callback,
				33
			);

			assert_eq!(Summary.apis_protocol_mapped, 16);

			let Authentication = Catalog
				.protocol("ExtHostAuthentication")
				.expect("authentication protocol");

			assert_eq!(
				Authentication.shape,
				"ExtHostAuthenticationShape"
			);

			for Method in [
				"$getSession",
				"$getAccounts",
				"$getSessions",
				"$createSession",
				"$removeSession",
				"$getSessionsFromChallenges",
				"$createSessionFromChallenges",
				"$registerDynamicAuthProvider",
				"$registerXaaAuthProvider",
			] {
				assert!(
					Authentication.has_method(Method),
					"missing {Method}"
				);
			}

			let Get_Session = Authentication
				.method("$getSession")
				.expect("getSession method");

			assert_eq!(
				Get_Session.wire,
				"ExtHostAuthentication$getSession"
			);

			assert!(Get_Session.request);

			assert!(
				Authentication.provider_callbacks.contains(
					&"$registerDynamicAuthProvider".to_string()
				)
			);

			let Comments = Catalog
				.protocol("ExtHostComments")
				.expect("comments protocol");

			assert_eq!(
				Comments.wire("$provideCommentingRanges"),
				Some("ExtHostComments$provideCommentingRanges")
			);

			let Chat = Catalog
				.protocol("ExtHostChatProvider")
				.expect("chat provider protocol");

			assert_eq!(
				Chat.shape,
				"ExtHostLanguageModelsShape"
			);

			assert!(
				Chat.has_method(
					"$provideLanguageModelChatInfo"
				)
			);

			assert!(Chat.has_method("$isFileIgnored"));

			let Tools = Catalog
				.protocol("ExtHostLanguageModelTools")
				.expect("language model tools protocol");

			assert!(Tools.has_method("$invokeTool"));

			let Embeddings = Catalog
				.protocol("ExtHostEmbeddings")
				.expect("embeddings protocol");

			assert!(
				Embeddings.has_method("$provideEmbeddings")
			);

			let AI = Catalog
				.protocol("ExtHostAiEmbeddingVector")
				.expect("AI embedding vector protocol");

			assert!(AI.has_method("$provideAiEmbeddingVector"));

			let Expected_Protocols = [
				(
					"authentication.\
					 registerAuthenticationProvider",
					"ExtHostAuthentication",
				),
				(
					"debug.\
					 registerDebugConfigurationProvider",
					"ExtHostDebugService",
				),
				(
					"lm.registerLanguageModelChatProvider",
					"ExtHostChatProvider",
				),
				(
					"lm.registerMcpServerDefinitionProvider",
					"ExtHostMcp",
				),
				(
					"notebooks.\
					 registerNotebookCellStatusBarItemProvider",
					"ExtHostNotebook",
				),
				("tasks.registerTaskProvider", "ExtHostTask"),
				(
					"window.registerCustomEditorProvider",
					"ExtHostCustomEditors",
				),
				(
					"window.registerTerminalLinkProvider",
					"ExtHostTerminalService",
				),
				(
					"window.registerTerminalProfileProvider",
					"ExtHostTerminalService",
				),
				(
					"window.registerTreeDataProvider",
					"ExtHostTreeViews",
				),
				(
					"window.registerWebviewViewProvider",
					"ExtHostWebviewViews",
				),
				(
					"workspace.registerFileSystemProvider",
					"ExtHostFileSystem",
				),
				(
					"workspace.registerTaskProvider",
					"ExtHostTask",
				),
				(
					"workspace.\
					 registerTextDocumentContentProvider",
					"ExtHostDocumentContentProviders",
				),
				(
					"workspace.registerTimelineProvider",
					"ExtHostTimeline",
				),
				(
					"workspace.\
					 registerWorkspaceTimelineProvider",
					"ExtHostTimeline",
				),
			];

			assert_eq!(Expected_Protocols.len(), 16);

			for (Key, Protocol) in Expected_Protocols {
				let API =
					Catalog.api(Key).unwrap_or_else(|| {
						panic!("missing registration API {Key}")
					});

				assert_eq!(
					API.provider_kind, None,
					"{Key} must not invent a kind"
				);

				assert_eq!(
					API.protocol.as_deref(),
					Some(Protocol),
					"{Key}"
				);

				assert!(
					API.gaps.is_empty(),
					"{Key} must have no API gap"
				);

				assert!(
					Catalog.protocol(Protocol).is_some(),
					"{Key} protocol {Protocol} must be in the catalog"
				);
			}

			// `FileDecoration` is derived as a relay-only
			// provider kind from the manifest reverse request
			// `$provideFileDecoration`, so its registration API
			// maps to the kind instead of the protocol.
			let Decoration_API = Catalog
				.api("window.registerFileDecorationProvider")
				.expect("file decoration API row");

			assert_eq!(
				Decoration_API.provider_kind,
				Some(ProviderType::DTOProviderType::FileDecoration)
			);

			assert_eq!(Decoration_API.protocol, None);

			assert_eq!(
				Decoration_API.invocation_method,
				Some("$provideFileDecoration")
			);

			assert_eq!(
				Decoration_API.feature_surface,
				Some(
					"VSCodeAPI/window/\
					 registerFileDecorationProvider"
				)
			);

			assert!(Decoration_API.gaps.is_empty());
		}
	})
}

use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Conformance::Check as Conformance_Check;

use crate::Environment::Language::ReactorProviders::Protocols::Is_Protocol_Wire;
use crate::Environment::Language::ReactorProviders::Providers::Catalog::Catalog;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
