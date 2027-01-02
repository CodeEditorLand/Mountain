//! # LibraryMountain::IPC::ReactorConformance::Providers::Catalog::KindMapping: provider kind and API mapping checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the `"catalog-kind-mappings"` check:
//!   descriptors are unique by kind, resolve to themselves, carry non-empty
//!   labels and registration wires, derive `primary_invocation` from the first
//!   invocation method, agree with `has_invocation`, bound
//!   `generated_invocations` and derive `api_key` from `feature_surface`;
//!   descriptors without a surface have no API key and no schema presence.
//! - With `Surface_Generated` and `ReactorSchema` compiled, also pins the
//!   hover, completion, semantic tokens, range semantic tokens, call and type
//!   hierarchy, inline edit, mapped edits, file decoration, workspace symbol,
//!   MCP and range-formatting descriptors and API rows; API rows are unique,
//!   sorted and map to exactly one provider kind or protocol (49 keys: 33
//!   kind-mapped, 16 protocol-mapped), and the summary counts agree with the
//!   filtered descriptors.
//!
//! ## Limits
//!
//! - Derives from declared catalog metadata only; no provider is invoked.

/// Builds the `catalog-kind-mappings` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("catalog-kind-mappings", Endpoint, Family, || {
		let Catalog = Catalog::Current();

		let Summary = Catalog.summary();

		// Descriptors are unique by kind and expose a
		// consistent derived shape.
		let mut Seen_Kinds:BBTreeSet<u8> =
			BBTreeSet::new();

		for Descriptor in Catalog.descriptors() {
			assert!(Seen_Kinds.insert(Descriptor.kind as u8));

			assert!(
				Catalog
					.descriptor(Descriptor.kind)
					.is_some_and(|Found| {
						std::ptr::eq(Found, Descriptor)
					})
			);

			assert!(!Descriptor.label.is_empty());

			assert!(
				!Descriptor.registration_wires.is_empty(),
				"{} must list its registration wires",
				Descriptor.label
			);

			assert_eq!(
				Descriptor.primary_invocation,
				Descriptor.invocation_methods.first().copied()
			);

			assert_eq!(
				Descriptor.has_invocation(),
				Descriptor.primary_invocation.is_some()
			);

			assert!(
				Descriptor.generated_invocations.len()
					<= Descriptor.invocation_methods.len()
			);

			match Descriptor.feature_surface {
				Some(Surface) => {
					let Expected_Key = Surface
						.strip_prefix("VSCodeAPI/")
						.expect("feature surface prefix")
						.replacen('/', ".", 1);

					assert_eq!(
						Descriptor.api_key.as_deref(),
						Some(Expected_Key.as_str())
					);
				},

				None => {
					assert!(Descriptor.api_key.is_none());

					assert!(!Descriptor.schema_present);
				},
			}
		}

		#[cfg(all(
			feature = "Surface_Generated",
			feature = "ReactorSchema"
		))]
		{
			let Hover = Catalog
				.descriptor(ProviderType::DTOProviderType::Hover)
				.expect("hover descriptor");

			assert_eq!(
				Hover.primary_invocation,
				Some("$provideHover")
			);

			assert_eq!(
				Hover.feature_surface,
				Some(
					"VSCodeAPI/languages/registerHoverProvider"
				)
			);

			assert_eq!(
				Hover.api_key.as_deref(),
				Some("languages.registerHoverProvider")
			);

			assert!(Hover.schema_present);

			assert!(Hover.gaps.is_empty());

			assert!(Hover.registration_wires.iter().any(
				|Wire| {
					Wire.wire == "registerHoverProvider"
						&& Wire.table
							== "MainThreadLanguageFeaturesShape"
						&& Wire.generated_surface.as_deref()
							== Some(
								"ExtHostRPC/\
							 MainThreadLanguageFeaturesShape/\
							 $registerHoverProvider",
							)
				}
			));

			assert!(Hover.registration_wires.iter().any(
				|Wire| {
					Wire.wire == "register_hover_provider"
						&& Wire.table == "LegacyNotification"
						&& Wire.generated_surface.is_none()
				}
			));

			assert_eq!(
				Hover.generated_invocations,
				vec![
					"ExtHostRPC/ExtHostLanguageFeaturesShape/\
					 $provideHover"
						.to_string()
				]
			);

			let Completion = Catalog
				.descriptor(ProviderType::DTOProviderType::Completion)
				.expect("completion descriptor");

			assert_eq!(
				Completion.primary_invocation,
				Some("$provideCompletionItems")
			);

			assert_eq!(
				Completion.api_key.as_deref(),
				Some(
					"languages.registerCompletionItemProvider"
				)
			);

			let Semantic = Catalog
				.descriptor(ProviderType::DTOProviderType::SemanticTokens)
				.expect("semantic tokens descriptor");

			assert_eq!(
				Semantic.primary_invocation,
				Some("$provideDocumentSemanticTokens")
			);

			let Range = Catalog
				.descriptor(
					ProviderType::DTOProviderType::
						DocumentRangeSemanticTokens,
				)
				.expect("range semantic tokens descriptor");

			assert_eq!(
				Range.primary_invocation,
				Some("$provideDocumentRangeSemanticTokens")
			);

			let Call = Catalog
				.descriptor(ProviderType::DTOProviderType::CallHierarchy)
				.expect("call hierarchy descriptor");

			assert!(Call.primary_invocation.is_some());

			assert!(
				Call.invocation_methods
					.contains(&"$prepareCallHierarchy")
			);

			assert!(Call.invocation_methods.contains(
				&"$provideCallHierarchyIncomingCalls"
			));

			assert_eq!(
				Call.feature_surface,
				Some(
					"VSCodeAPI/languages/\
					 registerCallHierarchyProvider"
				)
			);

			assert!(!Call.gaps.contains(
				&Gap::ProviderKindWithoutFeatureSurface {
					kind:"CallHierarchy".to_string(),
				}
			));

			let Type_Hierarchy = Catalog
				.descriptor(ProviderType::DTOProviderType::TypeHierarchy)
				.expect("type hierarchy descriptor");

			assert_eq!(
				Type_Hierarchy.feature_surface,
				Some(
					"VSCodeAPI/languages/\
					 registerTypeHierarchyProvider"
				)
			);

			let Inline = Catalog
				.descriptor(ProviderType::DTOProviderType::InlineEdit)
				.expect("inline edit descriptor");

			assert!(Inline.primary_invocation.is_none());

			assert!(!Inline.has_invocation());

			assert!(Inline.gaps.contains(
				&Gap::ProviderKindWithoutInvocation {
					kind:"InlineEdit".to_string(),
				}
			));

			let Mapped = Catalog
				.descriptor(ProviderType::DTOProviderType::MappedEdits)
				.expect("mapped edits descriptor");

			assert!(Mapped.primary_invocation.is_none());

			assert!(Mapped.gaps.contains(
				&Gap::ProviderKindWithoutInvocation {
					kind:"MappedEdits".to_string(),
				}
			));

			let Decoration = Catalog
				.descriptor(ProviderType::DTOProviderType::FileDecoration)
				.expect("file decoration descriptor");

			assert_eq!(
				Decoration.primary_invocation,
				Some("$provideFileDecoration")
			);

			assert!(Decoration.has_invocation());

			assert_eq!(
				Decoration.feature_surface,
				Some(
					"VSCodeAPI/window/\
					 registerFileDecorationProvider"
				)
			);

			assert!(Decoration.gaps.is_empty());

			let Hover_API = Catalog
				.api("languages.registerHoverProvider")
				.expect("hover API row");

			assert_eq!(
				Hover_API.provider_kind,
				Some(ProviderType::DTOProviderType::Hover)
			);

			assert_eq!(
				Hover_API.invocation_method,
				Some("$provideHover")
			);

			assert_eq!(
				Hover_API.feature_surface,
				Some(
					"VSCodeAPI/languages/registerHoverProvider"
				)
			);

			assert!(Hover_API.gaps.is_empty());

			assert_eq!(Hover_API.source, "vscode-api");

			let Workspace_Symbol = Catalog
				.api(
					"languages.registerWorkspaceSymbolProvider",
				)
				.expect("workspace symbol API row");

			assert_eq!(
				Workspace_Symbol.provider_kind,
				Some(ProviderType::DTOProviderType::WorkspaceSymbol)
			);

			assert_eq!(
				Workspace_Symbol.feature_surface,
				Some(
					"VSCodeAPI/languages/\
					 registerWorkspaceSymbolProvider"
				)
			);

			assert_eq!(Workspace_Symbol.protocol, None);

			let MCP = Catalog
				.api("lm.registerMcpServerDefinitionProvider")
				.expect("MCP API row");

			assert_eq!(MCP.provider_kind, None);

			assert_eq!(
				MCP.protocol.as_deref(),
				Some("ExtHostMcp")
			);

			assert!(MCP.gaps.is_empty());

			let Range_Formatting = Catalog
				.api(
					"languages.\
					 registerDocumentRangeFormattingEditProvider",
				)
				.expect("range formatting API row");

			assert_eq!(
				Range_Formatting.provider_kind,
				Some(
					ProviderType::DTOProviderType::DocumentRangeFormatting
				)
			);

			assert_eq!(Range_Formatting.protocol, None);

			assert_eq!(
				Range_Formatting.invocation_method,
				Some("$provideDocumentRangeFormattingEdits")
			);

			assert_eq!(
				Range_Formatting.feature_surface,
				Some(
					"VSCodeAPI/languages/\
					 registerDocumentRangeFormattingEditProvider"
				)
			);

			assert_eq!(
				Range_Formatting.generated_surface,
				Some(
					"VSCodeAPI/languages/\
					 registerDocumentRangeFormattingEditProvider"
				)
			);

			assert!(Range_Formatting.gaps.is_empty());

			// Every API row maps to exactly one kind or one
			// protocol, with unique sorted keys.
			let mut API_Keys:Vec<&str> = Vec::new();

			let mut Kind_Mapped = 0usize;

			let mut Protocol_Mapped = 0usize;

			for API in Catalog.apis() {
				API_Keys.push(API.key.as_str());

				assert_eq!(
					API.key,
					format!("{}.{}", API.namespace, API.name)
				);

				assert!(
					API.provider_kind.is_some()
						^ API.protocol.is_some(),
					"{} must map to exactly one provider kind or \
					 protocol",
					API.key
				);

				assert!(API.gaps.is_empty());

				assert!(
					API.generated_surface.is_some(),
					"{} must have a surface",
					API.key
				);

				if let Some(Kind) = API.provider_kind {
					Kind_Mapped += 1;

					let Descriptor = Catalog
						.descriptor(Kind)
						.expect("mapped kind descriptor");

					assert_eq!(
						API.feature_surface,
						Descriptor.feature_surface
					);

					assert_eq!(
						API.invocation_method,
						Descriptor.primary_invocation
					);
				}

				if let Some(Protocol) = &API.protocol {
					Protocol_Mapped += 1;

					assert!(
						Catalog.protocol(Protocol).is_some(),
						"{} maps to missing protocol {Protocol}",
						API.key
					);
				}
			}

			assert_eq!(API_Keys.len(), 49);

			assert_eq!(Kind_Mapped, 33);

			assert_eq!(Protocol_Mapped, 16);

			assert_eq!(Kind_Mapped + Protocol_Mapped, 49);

			assert!(
				API_Keys
					.windows(2)
					.all(|Pair| Pair[0] < Pair[1]),
				"API rows must be sorted by unique key"
			);

			assert_eq!(
				Summary.kinds_with_invocation,
				Catalog
					.descriptors()
					.iter()
					.filter(|Descriptor| {
						Descriptor.has_invocation()
					})
					.count()
			);

			assert_eq!(
				Summary.kinds_with_feature_surface,
				Catalog
					.descriptors()
					.iter()
					.filter(|Descriptor| {
						Descriptor.feature_surface.is_some()
					})
					.count()
			);
		}
	})
}

use bbtree::unsync::BBTreeSet;
use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Conformance::Check as Conformance_Check;

use crate::Environment::Language::ReactorProviders::Providers::Catalog::Catalog;
use crate::Environment::Language::ReactorProviders::Providers::Gap::Gap;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
