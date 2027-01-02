//! # LibraryMountain::IPC::ReactorConformance::Providers::Catalog::StructuralGap: provider catalog gap structure checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the `"catalog-structural-gaps"` check: the
//!   summary gap count equals `gaps.len()` and gaps are sorted.
//! - With `Surface_Generated` and `ReactorSchema` compiled, also requires 7
//!   distinct gaps: no API gap, `InlineEdit` and `MappedEdits` without an
//!   invocation and without a feature surface, and 3 schema gaps including
//!   `NewSymbolNames` on
//!   `VSCodeAPI/languages/registerNewSymbolNamesProvider`; `has_gap` resolves
//!   the MCP API, `InlineEdit`, `MappedEdits` and `NewSymbolNames` cases
//!   exactly.
//!
//! ## Limits
//!
//! - The pinned gap shape mirrors the derived summary; it is catalog metadata,
//!   not provider behaviour.

/// Builds the `catalog-structural-gaps` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("catalog-structural-gaps", Endpoint, Family, || {
		let Summary = Catalog::Current().summary();

		assert_eq!(Summary.gap_count(), Summary.gaps.len());

		assert!(
			Summary
				.gaps
				.windows(2)
				.all(|Pair| Pair[0] <= Pair[1]),
			"catalog gaps must be sorted"
		);

		#[cfg(all(
			feature = "Surface_Generated",
			feature = "ReactorSchema"
		))]
		{
			assert_eq!(Summary.gap_count(), 7);

			assert!(
				Summary
					.gaps
					.windows(2)
					.all(|Pair| Pair[0] < Pair[1]),
				"catalog gaps must be distinct"
			);

			let mut API_Gaps = 0usize;

			let mut Missing_Invocation:Vec<String> = Vec::new();

			let mut Missing_Feature:Vec<String> = Vec::new();

			let mut Schema_Gaps:Vec<(String, String)> =
				Vec::new();

			for Gap in &Summary.gaps {
				match Gap {
					Gap::APIWithoutProviderKind { .. } => {
						API_Gaps += 1;
					},

					Gap::ProviderKindWithoutInvocation {
						kind,
					} => {
						Missing_Invocation.push(kind.clone());
					},

					Gap::ProviderKindWithoutFeatureSurface {
						kind,
					} => {
						Missing_Feature.push(kind.clone());
					},

					Gap::FeatureSurfaceNotInSchema {
						kind,
						surface,
					} => {
						Schema_Gaps
							.push((kind.clone(), surface.clone()));
					},

					Gap::InvocationNotListedInRPC { .. }
					| Gap::RegistrationWireNotListedInRPC {
						..
					} => {
						panic!(
							"unexpected catalog gap {Gap:?}"
						);
					},
				}
			}

			assert_eq!(
				API_Gaps, 0,
				"every API maps to a provider"
			);

			assert_eq!(
				Missing_Invocation,
				vec![
					"InlineEdit".to_string(),
					"MappedEdits".to_string()
				]
			);

			assert_eq!(
				Missing_Feature,
				vec![
					"InlineEdit".to_string(),
					"MappedEdits".to_string()
				]
			);

			assert_eq!(Schema_Gaps.len(), 3);

			assert!(
				Schema_Gaps.iter().any(|(Kind, Surface)| {
					Kind == "NewSymbolNames"
						&& Surface
							== "VSCodeAPI/languages/\
								registerNewSymbolNamesProvider"
				}),
				"NewSymbolNames must be the pinned schema gap"
			);

			for (Kind, Surface) in &Schema_Gaps {
				assert!(!Kind.is_empty());

				assert!(
					Surface.starts_with("VSCodeAPI/"),
					"schema gap surface {Surface} is not a tile"
				);
			}

			assert!(
				!Summary
					.has_gap(&Gap::APIWithoutProviderKind {
					api:
						"lm.registerMcpServerDefinitionProvider"
							.to_string(),
				})
			);

			assert!(Summary.has_gap(
				&Gap::ProviderKindWithoutInvocation {
					kind:"InlineEdit".to_string(),
				}
			));

			assert!(Summary.has_gap(
				&Gap::ProviderKindWithoutFeatureSurface {
					kind:"MappedEdits".to_string(),
				}
			));

			assert!(
				Summary.has_gap(
					&Gap::FeatureSurfaceNotInSchema {
						kind:"NewSymbolNames".to_string(),

						surface:"VSCodeAPI/languages/\
							registerNewSymbolNamesProvider"
							.to_string(),
					}
				)
			);
		}
	})
}

use Reactor::Conformance::Check as Conformance_Check;

use crate::Environment::Language::ReactorProviders::Providers::Catalog::Catalog;
use crate::Environment::Language::ReactorProviders::Providers::Gap::Gap;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
