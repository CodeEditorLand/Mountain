//! # LibraryMountain::IPC::ReactorConformance::VSCode::ExtensionState: VS Code command-registry and proposed-API oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::ExtensionState`.
//! - With `ReactorRegistry`, exercises the real `ExtensionRegistry` state: its
//!   command map (`RegisterCommand`, `UnregisterCommand`, `GetCommands`,
//!   `WithCommands`) against
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/platform/commands/test/
//!   common/commands.test.ts` (`register/dispose`, `register/register/dispose`
//!   override and `command with description` listing), and its
//!   enabled-proposed-API map (`EnableProposedAPI`, `SetEnabledProposedAPIs`,
//!   `GetEnabledProposedAPIs`) against
//!   `workbench/services/extensions/test/common/extensionsProposedApi.test.ts`
//!   (allowlist overrides declaration, unlisted extensions cannot use
//!   proposals, hard-coded exceptions use every declared proposal in order),
//!   cited per check.
//! - Without `ReactorRegistry`, the suite holds one `Unsupported` check naming
//!   the missing feature.
//!
//! ## Limits
//!
//! - VS Code's `CommandsRegistry.registerCommand` returns a disposable that
//!   restores the previously registered handler when the overriding
//!   registration is disposed (`commands.test.ts:26-52`). Mountain's
//!   `UnregisterCommand(name)` removes the command outright and does not keep a
//!   registration stack, so the override check asserts only that the later
//!   registration is the active handler while both are registered, and that
//!   unregistering removes it; handler restoration is not asserted.
//! - VS Code's proposed-API enablement is computed by `ExtensionsProposedApi`
//!   from the extension's declared proposals and the product allowlist.
//!   Mountain's registry stores the resulting per-extension lists; the checks
//!   supply the expected lists as the state writes and assert append order,
//!   absence for an unlisted extension and whole-map replacement.
//! - `ExtensionState::ScannedExtensions` and
//!   `ExtensionState::ProviderRegistration` are gated by
//!   `ReactorExtensionState`, a separate feature from the `ReactorRegistry`
//!   gate of `ExtensionRegistry`. Those two sub-stores and
//!   scan-path/provider-handle bookkeeping are not encoded here.
//! - Command handlers are `CommandHandler::Proxied` values that carry only ids;
//!   nothing is dispatched to a sidecar or extension host.
//! - Each check uses a fresh `ExtensionRegistry::default()` and synthetic
//!   command/extension ids.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::ExtensionState` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::ExtensionState";

	#[cfg(feature = "ReactorRegistry")]
	{

		use tauri::Wry;

		use crate::{
			ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow as ExtensionRegistryState,
			Environment::Workspace::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Commands = "VSCode::ExtensionState::Commands";

		let ProposedAPI = "VSCode::ExtensionState::ProposedAPI";

		let mut Checks:Vec<Check> = Vec::new();

		let Proxied = |CommandIdentifier:&str| -> CommandHandler<Wry> {
			CommandHandler::Proxied {
				SideCarIdentifier:"cocoon-test".to_string(),

				CommandIdentifier:CommandIdentifier.to_string(),
			}
		};

		// Oracle: commands.test.ts:18-24 (`register/dispose`: after
		// registration `getCommand('foo')` returns the handler, and disposing
		// the registration makes it undefined) and :54-81 (`command with
		// description`: several commands are registered and `getCommands()`
		// exposes each by id).
		Checks.push(Verify(
			"register-and-get-command",

			Commands,

			Family,

			|| {
				let State = ExtensionRegistryState::default();

				assert!(State.GetCommands().is_empty());

				Run(async {
					State
						.RegisterCommand(
							"vscode.test.command".to_string(),

							Proxied("cmd-1"),
						)
						.await;

					let Stored = State.GetCommands();

					assert_eq!(Stored.len(), 1);

					match Stored.get("vscode.test.command") {
						Some(CommandHandler::Proxied {
							SideCarIdentifier,
							CommandIdentifier,
						}) => {
							assert_eq!(SideCarIdentifier, "cocoon-test");

							assert_eq!(CommandIdentifier, "cmd-1");
						},

						_ => {
							panic!(
								"registered command must be a proxied handler"
							)
						},
					}

					assert!(State.WithCommands(|Map| {
						Map.contains_key("vscode.test.command")
					}));

					assert!(!State.WithCommands(|Map| {
						Map.contains_key("vscode.test.missing")
					}));
				});
			},
		));

		// Oracle: commands.test.ts:18-24 (disposing a registration removes
		// that command) and :54-81 (multiple registered commands are all
		// listed by `getCommands()`).
		Checks.push(Verify(
			"unregister-command-removes-only-that-command",

			Commands,

			Family,

			|| {
				let State = ExtensionRegistryState::default();

				Run(async {
					State
						.RegisterCommand(
							"vscode.test.first".to_string(),

							Proxied("first"),
						)
						.await;

					State
						.RegisterCommand(
							"vscode.test.second".to_string(),

							Proxied("second"),
						)
						.await;

					assert_eq!(State.GetCommands().len(), 2);

					State.UnregisterCommand("vscode.test.first").await;

					let Stored = State.GetCommands();

					assert_eq!(Stored.len(), 1);

					assert!(!Stored.contains_key("vscode.test.first"));

					assert!(Stored.contains_key("vscode.test.second"));

					// Unregistering an absent command is a no-op.
					State.UnregisterCommand("vscode.test.missing").await;

					assert_eq!(State.GetCommands().len(), 1);
				});
			},
		));

		// Oracle: commands.test.ts:26-36 (`register/register/dispose`:
		// registering `foo` twice makes the second handler the active one, so
		// `getCommand('foo').handler === command2`).
		Checks.push(Verify(
			"later-registration-overrides-same-command",

			Commands,

			Family,

			|| {
				let State = ExtensionRegistryState::default();

				Run(async {
					State
						.RegisterCommand(
							"vscode.test.command".to_string(),

							Proxied("first-handler"),
						)
						.await;

					State
						.RegisterCommand(
							"vscode.test.command".to_string(),

							Proxied("second-handler"),
						)
						.await;

					let Stored = State.GetCommands();

					assert_eq!(Stored.len(), 1);

					match Stored.get("vscode.test.command") {
						Some(CommandHandler::Proxied {
							CommandIdentifier,
							..
						}) => {
							assert_eq!(CommandIdentifier, "second-handler");
						},

						_ => {
							panic!(
								"overridden command must be a proxied handler"
							)
						},
					}

					State.UnregisterCommand("vscode.test.command").await;

					assert!(State.GetCommands().is_empty());
				});
			},
		));

		// Oracle: extensionsProposedApi.test.ts:38-40 (`hard-coded exceptions
		// use every declared proposal, even when product.json lists fewer`:
		// the enabled list for `MS-VSCODE.vscode-team-tools` is
		// `['externalUriOpener', 'terminalShellEnv']` in declaration order).
		Checks.push(Verify(
			"enable-proposed-api-appends-in-order",

			ProposedAPI,

			Family,

			|| {
				let State = ExtensionRegistryState::default();

				assert!(State.GetEnabledProposedAPIs().is_empty());

				let Extension = "MS-VSCODE.vscode-team-tools";

				Run(async {
					State
						.EnableProposedAPI(
							Extension.to_string(),

							"externalUriOpener".to_string(),
						)
						.await;

					State
						.EnableProposedAPI(
							Extension.to_string(),

							"terminalShellEnv".to_string(),
						)
						.await;

					let Enabled = State.GetEnabledProposedAPIs();

					assert_eq!(Enabled.len(), 1);

					assert_eq!(
						Enabled.get(Extension).expect("enabled list"),

						&vec![
							"externalUriOpener".to_string(),

							"terminalShellEnv".to_string(),
						]
					);
				});
			},
		));

		// Oracle: extensionsProposedApi.test.ts:34-36 (`extensions not listed
		// in product.json cannot use proposals`: the enabled list for an
		// unlisted extension is empty, `[]`, even when it declares a proposal).
		Checks.push(Verify(
			"unlisted-extension-has-no-proposals",

			ProposedAPI,

			Family,

			|| {
				let State = ExtensionRegistryState::default();

				Run(async {
					State
						.EnableProposedAPI(
							"pub.allowed".to_string(),

							"externalUriOpener".to_string(),
						)
						.await;

					let Enabled = State.GetEnabledProposedAPIs();

					assert_eq!(Enabled.len(), 1);

					// An absent entry and an empty list both mean the
					// extension has no usable proposals.
					let Unlisted =
						Enabled.get("pub.ext").map(Vec::len).unwrap_or(0);

					assert_eq!(Unlisted, 0);

					assert_eq!(
						Enabled.get("pub.allowed").expect("allowed extension"),

						&vec!["externalUriOpener".to_string()]
					);
				});
			},
		));

		// Oracle: extensionsProposedApi.test.ts:30-32 (`product.json allowlist
		// overrides the extension declaration`: an extension listed with
		// `['externalUriOpener']` gets only that proposal even when it
		// declares more) and :38-40 (the hard-coded exception gets both
		// declared proposals).
		Checks.push(Verify(
			"set-enabled-proposed-apis-replaces-map",

			ProposedAPI,

			Family,

			|| {
				let State = ExtensionRegistryState::default();

				Run(async {
					State
						.EnableProposedAPI(
							"pub.ext".to_string(),

							"terminalShellEnv".to_string(),
						)
						.await;

					State
						.SetEnabledProposedAPIs(BBTreeMap::from([
							(
								"pub.ext".to_string(),

								vec!["externalUriOpener".to_string()],
							),

							(
								"MS-VSCODE.vscode-team-tools".to_string(),

								vec![
									"externalUriOpener".to_string(),

									"terminalShellEnv".to_string(),
								],
							),
						]))
						.await;

					let Enabled = State.GetEnabledProposedAPIs();

					assert_eq!(Enabled.len(), 2);

					assert_eq!(
						Enabled.get("pub.ext").expect("allowlisted"),

						&vec!["externalUriOpener".to_string()]
					);

					assert_eq!(
						Enabled
							.get("MS-VSCODE.vscode-team-tools")
							.expect("exception"),

						&vec![
							"externalUriOpener".to_string(),

							"terminalShellEnv".to_string(),
						]
					);

					// Setting a new map replaces the previous entries rather
					// than merging with them.
					let Next = BBTreeMap::from([(
						"pub.ext".to_string(),

						vec!["terminalShellEnv".to_string()],
					)]);

					State.SetEnabledProposedAPIs(Next).await;

					let Replaced = State.GetEnabledProposedAPIs();

					assert_eq!(Replaced.len(), 1);

					assert!(
						!Replaced.contains_key("MS-VSCODE.vscode-team-tools")
					);

					assert_eq!(
						Replaced.get("pub.ext").expect("replaced"),

						&vec!["terminalShellEnv".to_string()]
					);
				});
			},
		));

		Suite::new("VSCode::ExtensionState", Family, Checks)
	}

	#[cfg(not(feature = "ReactorRegistry"))]
	{
		Suite::new(
			"VSCode::ExtensionState",

			Family,

			vec![Check::Unsupported(
				"VSCode::ExtensionState::Commands/feature-off",

				"VSCode::ExtensionState::Commands",

				Family,

				"ReactorRegistry not compiled: no extension-registry state reactor is available to exercise",
			)],
		)
	}
}

use bbtree::unsync::BBTreeMap;
