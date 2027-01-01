//! # LibraryMountain::IPC::ReactorConformance::VSCode::ProviderRegistration: VS Code language-provider registration and selector oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::ProviderRegistration`.
//! - With `ReactorExtensionState`, exercises the real `ProviderRegistration`
//!   state and the `ProviderRegistrationDTO::MatchesSelector` method against
//!   expectations taken from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/browser/
//!   mainThreadLanguageFeatures.ts` (`_registrations` is a `DisposableMap`
//!   keyed by handle; registering a handle again replaces the previous
//!   registration; `$unregister` disposes it),
//!   `editor/common/languageFeatureRegistry.ts` (`register` adds an entry and
//!   returns a disposable that removes it, `all` returns entries whose selector
//!   scores above zero, `registeredLanguageIds` extracts selector languages),
//!   `workbench/api/test/browser/extHostLanguageFeatures.test.ts` (`registers
//!   and unregisters providers`: one registered provider, then zero after
//!   disposal), `editor/test/common/modes/languageSelector.test.ts` (language,
//!   wildcard, scheme, pattern, filter-array and `selectLanguageIds` cases),
//!   cited per check.
//! - Without `ReactorExtensionState`, the suite holds one `Unsupported` check
//!   naming the missing feature.
//!
//! ## Limits
//!
//! - VS Code's `LanguageFeatureRegistry` scores every matching selector and
//!   orders providers by score; Mountain's `GetProvidersForLanguage` returns
//!   matching providers in ascending handle order and
//!   `ProviderRegistrationDTO::MatchesSelector` answers only whether any
//!   selector entry accepts the document. Score values and priority ordering
//!   are therefore not asserted; checks sort returned handles before comparing.
//! - `GetProvidersForLanguage` queries by language alone and skips URI-based
//!   constraints. VS Code's `selectLanguageIds` extracts no language from a
//!   scheme-only selector (`languageSelector.test.ts:188-189`), while
//!   Mountain's language-only query treats a filter with no `language` key as
//!   matching every language. Scheme-only and pattern-only selectors are
//!   therefore exercised through `MatchesSelector` with a document URI, not
//!   through `GetProvidersForLanguage`.
//! - Mountain ignores `notebookType`, object-shaped `pattern` values (`{ base,
//!   pattern }`) and `hasAccessToAllModels`; those vendored
//!   `languageSelector.test.ts` cases are outside this suite. The supported
//!   string `pattern` glob is exercised against URI paths.
//! - `RegisterProvider`/`UnregisterProvider` are `async fn` under
//!   `ReactorExtensionState`; the checks await them inside `Runtime::Run`. Each
//!   check uses a fresh `ProviderRegistration::default()` and synthetic handles
//!   and extension ids.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::ProviderRegistration` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::ProviderRegistration";

	#[cfg(feature = "ReactorExtensionState")]
	{
		use serde_json::{Value, json};

		use Common::LanguageFeature::DTO::ProviderType;

		use crate::{
			ApplicationState::{
				DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
				State::ExtensionState::ProviderRegistration::ExtensionStateProviderRegistrationRow as ProviderRegistrationState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Registry = "VSCode::ProviderRegistration::Registry";

		let Selector = "VSCode::ProviderRegistration::Selector";

		let mut Checks:Vec<Check> = Vec::new();

		let Provider = |Handle:u32,

		                Type:ProviderType::DTOProviderType,

		                Selector:Value|
		 -> ProviderRegistrationDTO {
			ProviderRegistrationDTO::New(
				Handle,

				Type,

				Selector,

				"cocoon-main".to_string(),

				json!("test.extension"),
			)
			.expect("sidecar identifier within limit")
		};

		let Handles = |Providers:Vec<ProviderRegistrationDTO>| -> Vec<u32> {
			let mut Handles:Vec<u32> =
				Providers.into_iter().map(|Provider| Provider.Handle).collect();

			Handles.sort_unstable();

			Handles
		};

		// Oracle: languageFeatureRegistry.ts:56-64 (`_entries` starts empty)
		// and :104-120 (`all` filters the entries and returns an empty list for
		// an empty registry), with mainThreadLanguageFeatures.ts:49
		// (`_registrations` starts empty). A fresh provider registry has no
		// providers for any handle or language.
		Checks.push(Verify(
			"empty-registry-has-no-providers",

			Registry,

			Family,

			|| {
				let State = ProviderRegistrationState::default();

				assert!(State.GetProviders().is_empty());

				assert!(State.GetProvider(1).is_none());

				assert!(State.GetProvidersForLanguage("typescript").is_empty());
			},
		));

		// Oracle: extHostLanguageFeatures.test.ts:389-398 (registering a
		// provider makes one provider available for the model; disposing the
		// registration returns the count to zero), languageFeatureRegistry.ts:
		// 66-90 (`register` stores an entry and returns a disposable that
		// splices it out) and mainThreadLanguageFeatures.ts:179-180
		// (`$registerDocumentSymbolProvider(handle, selector, ...)` stores the
		// registration under the extension-host handle). The stored provider
		// keeps its handle, type, sidecar, extension id and no options.
		Checks.push(Verify(
			"registers-providers-by-handle",

			Registry,

			Family,

			|| {
				let State = ProviderRegistrationState::default();

				Run(async {
					State
						.RegisterProvider(
							1,

							Provider(
								1,

								ProviderType::DTOProviderType::Hover,

								json!([{ "language": "typescript" }]),
							),
						)
						.await;

					State
						.RegisterProvider(
							2,

							Provider(
								2,

								ProviderType::DTOProviderType::Definition,

								json!([{ "language": "rust" }]),
							),
						)
						.await;

					State
						.RegisterProvider(
							3,

							Provider(
								3,

								ProviderType::DTOProviderType::DocumentSymbol,

								json!([{ "language": "typescript" }]),
							),
						)
						.await;

					let All = State.GetProviders();

					assert_eq!(All.len(), 3);

					assert!(All.contains_key(&1));

					assert!(All.contains_key(&2));

					assert!(All.contains_key(&3));

					assert!(!All.contains_key(&4));

					let First = State.GetProvider(1).expect("hover provider");

					assert_eq!(First.Handle, 1);

					assert_eq!(First.ProviderType, ProviderType::DTOProviderType::Hover);

					assert_eq!(
						First.Selector,

						json!([{ "language": "typescript" }])
					);

					assert_eq!(First.SideCarIdentifier, "cocoon-main");

					assert_eq!(
						First.ExtensionIdentifier,

						json!("test.extension")
					);

					assert!(First.Options.is_none());

					assert!(State.GetProvider(404).is_none());
				});
			},
		));

		// Oracle: extHostLanguageFeatures.test.ts:389-398 (disposing a
		// registration removes that provider: count goes from one to zero),
		// languageFeatureRegistry.ts:79-89 (the registration disposable
		// splices only its own entry) and mainThreadLanguageFeatures.ts:100-101
		// (`$unregister(handle)` deletes and disposes the registration stored
		// under that handle). Unregistering one handle leaves the other
		// providers registered; an unknown handle is a no-op that reports no
		// previous provider.
		Checks.push(Verify(
			"unregister-removes-only-that-handle",

			Registry,

			Family,

			|| {
				let State = ProviderRegistrationState::default();

				Run(async {
					State
						.RegisterProvider(
							1,

							Provider(
								1,

								ProviderType::DTOProviderType::Hover,

								json!([{ "language": "typescript" }]),
							),
						)
						.await;

					State
						.RegisterProvider(
							2,

							Provider(
								2,

								ProviderType::DTOProviderType::Definition,

								json!([{ "language": "rust" }]),
							),
						)
						.await;

					assert!(State.UnregisterProvider(1).await);

					assert!(State.GetProvider(1).is_none());

					let All = State.GetProviders();

					assert_eq!(All.len(), 1);

					assert!(!All.contains_key(&1));

					assert!(All.contains_key(&2));

					assert_eq!(
						Handles(State.GetProvidersForLanguage("rust")),

						vec![2]
					);

					// An absent handle is a no-op reporting false.
					assert!(!State.UnregisterProvider(404).await);

					assert_eq!(State.GetProviders().len(), 1);

					assert!(State.UnregisterProvider(2).await);

					assert!(State.GetProviders().is_empty());

					assert!(State.GetProvider(2).is_none());

					assert!(State.GetProvidersForLanguage("rust").is_empty());
				});
			},
		));

		// Oracle: mainThreadLanguageFeatures.ts:49 (`_registrations` is a
		// `DisposableMap<number>`), :100-101 (`$unregister(handle)` deletes and
		// disposes that handle's registration) and :179-180 (`$register...`
		// calls `_registrations.set(handle, ...)`; setting an existing key
		// replaces the stored registration). Registering the same handle again
		// therefore yields one provider carrying the newer type and selector.
		Checks.push(Verify(
			"re-registering-handle-replaces-provider",

			Registry,

			Family,

			|| {
				let State = ProviderRegistrationState::default();

				Run(async {
					State
						.RegisterProvider(
							1,

							Provider(
								1,

								ProviderType::DTOProviderType::Hover,

								json!([{ "language": "typescript" }]),
							),
						)
						.await;

					State
						.RegisterProvider(
							1,

							Provider(
								1,

								ProviderType::DTOProviderType::Definition,

								json!([{ "language": "rust" }]),
							),
						)
						.await;

					let All = State.GetProviders();

					assert_eq!(All.len(), 1);

					assert!(All.contains_key(&1));

					let Replaced =
						State.GetProvider(1).expect("replaced provider");

					assert_eq!(Replaced.Handle, 1);

					assert_eq!(
						Replaced.ProviderType,

						ProviderType::DTOProviderType::Definition
					);

					assert_eq!(
						Replaced.Selector,

						json!([{ "language": "rust" }])
					);

					assert!(
						State.GetProvidersForLanguage("typescript").is_empty()
					);

					assert_eq!(
						Handles(State.GetProvidersForLanguage("rust")),

						vec![1]
					);
				});
			},
		));

		// Oracle: languageSelector.test.ts:27-33 (`score, any language`:
		// `'*'` matches any language and `'farboo'` matches the `farboo`
		// model), :52-72 (`score, filter`: `'farboo'`, `{ language: 'farboo' }`
		// and `{ language: 'farboo', scheme: 'file' }` match; a mismatching
		// language or scheme scores 0; `['fooLang', '*']` matches via the
		// wildcard), :74-84 (`score, max(filters)`: an array matches when any
		// filter matches) and :177-198 (`selectLanguageIds`: plain strings,
		// object languages, arrays and `'*'` contribute language ids). The
		// provider registry's per-language query selects providers whose
		// selector accepts the language, with wildcard selectors matching every
		// language and mismatching languages excluded.
		Checks.push(Verify(
			"providers-for-language-filter-by-selector-language",

			Registry,

			Family,

			|| {
				let State = ProviderRegistrationState::default();

				Run(async {
					State
						.RegisterProvider(
							1,

							Provider(
								1,

								ProviderType::DTOProviderType::Hover,

								json!([{ "language": "typescript" }]),
							),
						)
						.await;

					State
						.RegisterProvider(
							2,

							Provider(
								2,

								ProviderType::DTOProviderType::Definition,

								json!([{ "language": "rust" }]),
							),
						)
						.await;

					State
						.RegisterProvider(
							3,

							Provider(
								3,

								ProviderType::DTOProviderType::DocumentSymbol,

								json!([{ "language": ["rust", "go"] }]),
							),
						)
						.await;

					State
						.RegisterProvider(
							4,

							Provider(
								4,

								ProviderType::DTOProviderType::Completion,

								json!("typescript"),
							),
						)
						.await;

					State
						.RegisterProvider(
							5,

							Provider(
								5,

								ProviderType::DTOProviderType::CodeLens,

								json!({ "language": "*" }),
							),
						)
						.await;

					assert_eq!(
						Handles(State.GetProvidersForLanguage("typescript")),

						vec![1, 4, 5]
					);

					assert_eq!(
						Handles(State.GetProvidersForLanguage("rust")),

						vec![2, 3, 5]
					);

					assert_eq!(
						Handles(State.GetProvidersForLanguage("go")),

						vec![3, 5]
					);

					assert_eq!(
						Handles(State.GetProvidersForLanguage("python")),

						vec![5]
					);

					assert_eq!(
						Handles(State.GetProvidersForLanguage("missing")),

						vec![5]
					);
				});
			},
		));

		// Oracle: languageSelector.test.ts:27-33 (`score, any language`: `'*'`
		// and `{ language: '*' }` match any language), :52-55 (`'farboo'` and
		// `{ language: 'farboo' }` match the farboo model, a different
		// language does not) and :74-84 (`max(filters)`: an array selector
		// matches when any entry accepts the document).
		Checks.push(Verify(
			"language-only-selectors-match-by-language",

			Selector,

			Family,

			|| {
				let URI = "file:///testbed/file.fb";

				let Plain =
					Provider(1, ProviderType::DTOProviderType::Hover, json!("farboo"));

				assert!(Plain.MatchesSelector(URI, "farboo"));

				assert!(!Plain.MatchesSelector(URI, "other"));

				let Wild = Provider(1, ProviderType::DTOProviderType::Hover, json!("*"));

				assert!(Wild.MatchesSelector(URI, "farboo"));

				assert!(Wild.MatchesSelector(URI, "other"));

				assert!(
					Wild.MatchesSelector("untitled:Untitled-1", "plaintext")
				);

				let Object = Provider(
					1,

					ProviderType::DTOProviderType::Hover,

					json!({ "language": "farboo" }),
				);

				assert!(Object.MatchesSelector(URI, "farboo"));

				assert!(!Object.MatchesSelector(URI, "other"));

				let Any = Provider(
					1,

					ProviderType::DTOProviderType::Hover,

					json!([{ "language": "*" }]),
				);

				assert!(Any.MatchesSelector(URI, "farboo"));

				assert!(Any.MatchesSelector(URI, "other"));
			},
		));

		// Oracle: languageSelector.test.ts:52-72 (`score, filter`):
		// `{ language: 'farboo', scheme: 'file' }` matches the file model,
		// `{ language: 'farboo', scheme: 'http' }` scores 0, `pattern:
		// '**/*.fb'` matches `file:///testbed/file.fb` but not `foo:bar`, and
		// `{ language: 'javascript', scheme: 'git' }` matches
		// `git:/my/file.js`. Every present language, scheme and pattern
		// constraint must hold for a filter to accept the document.
		Checks.push(Verify(
			"scheme-and-pattern-constraints-must-all-hold",

			Selector,

			Family,

			|| {
				let File = "file:///testbed/file.fb";

				let SchemeFile = Provider(
					1,

					ProviderType::DTOProviderType::Hover,

					json!([{ "language": "farboo", "scheme": "file" }]),
				);

				assert!(SchemeFile.MatchesSelector(File, "farboo"));

				assert!(!SchemeFile.MatchesSelector(File, "other"));

				assert!(
					!SchemeFile
						.MatchesSelector("http://testbed/file.fb", "farboo")
				);

				let SchemeHTTP = Provider(
					1,

					ProviderType::DTOProviderType::Hover,

					json!({ "language": "farboo", "scheme": "http" }),
				);

				assert!(!SchemeHTTP.MatchesSelector(File, "farboo"));

				assert!(
					SchemeHTTP
						.MatchesSelector("http://testbed/file.fb", "farboo")
				);

				let Pattern = Provider(
					1,

					ProviderType::DTOProviderType::Hover,

					json!({ "pattern": "**/*.fb" }),
				);

				assert!(Pattern.MatchesSelector(File, "farboo"));

				assert!(!Pattern.MatchesSelector("foo:bar", "farboo"));

				let PatternFile = Provider(
					1,

					ProviderType::DTOProviderType::Hover,

					json!([{ "pattern": "**/*.fb", "scheme": "file" }]),
				);

				assert!(PatternFile.MatchesSelector(File, "farboo"));

				assert!(!PatternFile.MatchesSelector("foo:bar", "farboo"));

				let GitJavaScript = Provider(
					1,

					ProviderType::DTOProviderType::Hover,

					json!({ "language": "javascript", "scheme": "git" }),
				);

				assert!(
					GitJavaScript
						.MatchesSelector("git:/my/file.js", "javascript")
				);

				assert!(
					!GitJavaScript
						.MatchesSelector("file:///my/file.js", "javascript")
				);
			},
		));

		// Oracle: languageSelector.test.ts:74-84 (`score, max(filters)`):
		// `[match, fail]` matches with score 10, `[fail, fail]` scores 0,
		// `['farboo', '*']` and `['*', 'farboo']` both match with score 10.
		// An array selector therefore accepts a document when any entry
		// accepts it, including a wildcard string entry.
		Checks.push(Verify(
			"array-selector-matches-when-any-filter-accepts",

			Selector,

			Family,

			|| {
				let File = "file:///testbed/file.fb";

				let Fail = json!({ "language": "farboo", "scheme": "http" });

				let Mixed = Provider(
					1,

					ProviderType::DTOProviderType::Hover,

					json!([
						json!({ "language": "farboo", "scheme": "file" }),

						Fail
					]),
				);

				assert!(Mixed.MatchesSelector(File, "farboo"));

				assert!(!Mixed.MatchesSelector(File, "other"));

				assert!(
					!Provider(
						1,

						ProviderType::DTOProviderType::Hover,

						json!([Fail, Fail])
					)
					.MatchesSelector(File, "farboo")
				);

				let LanguageThenWildcard = Provider(
					1,

					ProviderType::DTOProviderType::Hover,

					json!(["farboo", "*"]),
				);

				assert!(LanguageThenWildcard.MatchesSelector(File, "farboo"));

				assert!(LanguageThenWildcard.MatchesSelector(File, "other"));

				let WildcardThenLanguage = Provider(
					1,

					ProviderType::DTOProviderType::Hover,

					json!(["*", "farboo"]),
				);

				assert!(WildcardThenLanguage.MatchesSelector(File, "farboo"));

				assert!(WildcardThenLanguage.MatchesSelector(File, "other"));
			},
		));

		Suite::new("VSCode::ProviderRegistration", Family, Checks)
	}

	#[cfg(not(feature = "ReactorExtensionState"))]
	{
		Suite::new(
			"VSCode::ProviderRegistration",

			Family,

			vec![Check::Unsupported(
				"VSCode::ProviderRegistration::Registry/feature-off",

				"VSCode::ProviderRegistration::Registry",

				Family,

				"ReactorExtensionState not compiled: no provider-registration reactor is available to exercise",
			)],
		)
	}
}
