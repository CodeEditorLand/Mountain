//! # LibraryMountain::IPC::ReactorConformance::State::ExtensionRegistry: extension-registry reactor checks
//!
//! ## Contract
//!
//! - With `ReactorRegistry`, exercises scan-path replacement, proposed-API
//!   enablement and whole-map replacement, provider-handle allocation, command
//!   registration/overwrite/unregistration and instance independence through
//!   the real `ExtensionRegistry` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `ExtensionRegistry` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorRegistry")]
	{
		use std::{collections::HashMap, path::PathBuf};

		use tauri::Wry;

		use crate::{
			ApplicationState::State::ExtensionState::ExtensionRegistry::Struct as ExtensionRegistry,
			Environment::CommandProvider::Types::CommandHandler::Enum as CommandHandler,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "ExtensionRegistry";

		let ScanPaths = "ExtensionRegistry::SetExtensionScanPaths";

		let EnableProposed = "ExtensionRegistry::EnableProposedAPI";

		let SetProposed = "ExtensionRegistry::SetEnabledProposedAPIs";

		let NextProviderHandle = "ExtensionRegistry::GetNextProviderHandle";

		let RegisterCommand = "ExtensionRegistry::RegisterCommand";

		let Independence = "ExtensionRegistry::NewInstance";

		Suite::new(
			"State::ExtensionRegistry",

			Family,

			vec![
				Verify(
					"scan-paths-replace-and-read",

					ScanPaths,

					Family,

					|| {
						let State = ExtensionRegistry::default();

						assert!(State.GetExtensionScanPaths().is_empty());

						Run(async {
							State
								.SetExtensionScanPaths(vec![
									PathBuf::from("/first"),

									PathBuf::from("/second"),
								])
								.await;

							assert_eq!(
								State.GetExtensionScanPaths(),

								vec![
									PathBuf::from("/first"),

									PathBuf::from("/second")
								]
							);

							State
								.SetExtensionScanPaths(vec![PathBuf::from(
									"/third",
								)])
								.await;

							assert_eq!(
								State.GetExtensionScanPaths(),

								vec![PathBuf::from("/third")]
							);
						});
					},
				),

				Verify(
					"enable-proposed-api-appends-per-extension",

					EnableProposed,

					Family,

					|| {
						let State = ExtensionRegistry::default();

						Run(async {
							State
								.EnableProposedAPI(
									"ext.a".to_string(),

									"api.one".to_string(),
								)
								.await;

							State
								.EnableProposedAPI(
									"ext.a".to_string(),

									"api.two".to_string(),
								)
								.await;

							State
								.EnableProposedAPI(
									"ext.b".to_string(),

									"api.three".to_string(),
								)
								.await;

							let Apis = State.GetEnabledProposedAPIs();

							assert_eq!(
								Apis.get("ext.a").cloned(),

								Some(vec![
									"api.one".to_string(),

									"api.two".to_string()
								])
							);

							assert_eq!(
								Apis.get("ext.b").cloned(),

								Some(vec!["api.three".to_string()])
							);
						});
					},
				),

				Verify(
					"set-proposed-api-replaces-whole-map",

					SetProposed,

					Family,

					|| {
						let State = ExtensionRegistry::default();

						Run(async {
							State
								.EnableProposedAPI(
									"ext.a".to_string(),

									"api.one".to_string(),
								)
								.await;

							let mut Replacement = HashMap::new();

							Replacement.insert(
								"ext.c".to_string(),

								vec!["api.four".to_string()],
							);

							State.SetEnabledProposedAPIs(Replacement).await;

							let Apis = State.GetEnabledProposedAPIs();

							assert_eq!(Apis.len(), 1);

							assert!(!Apis.contains_key("ext.a"));

							assert_eq!(
								Apis.get("ext.c").cloned(),

								Some(vec!["api.four".to_string()])
							);
						});
					},
				),

				Verify(
					"provider-handle-starts-at-one-and-increments",

					NextProviderHandle,

					Family,

					|| {
						let State = ExtensionRegistry::default();

						Run(async {
							assert_eq!(State.GetNextProviderHandle().await, 1);

							assert_eq!(State.GetNextProviderHandle().await, 2);

							assert_eq!(State.GetNextProviderHandle().await, 3);
						});
					},
				),

				Verify(
					"command-registration-overwrites-and-unregisters",

					RegisterCommand,

					Family,

					|| {
						let State = ExtensionRegistry::default();

						Run(async {
							// Unregistering an absent command is a no-op.
							State.UnregisterCommand("missing").await;

							assert!(State.GetCommands().is_empty());

							// Registration overwrites a same-named command.
							State
								.RegisterCommand(
									"dup".to_string(),

									CommandHandler::<Wry>::Proxied {
										SideCarIdentifier:"one".to_string(),
										CommandIdentifier:"dup".to_string(),
									},
								)
								.await;

							State
								.RegisterCommand(
									"dup".to_string(),

									CommandHandler::<Wry>::Proxied {
										SideCarIdentifier:"two".to_string(),
										CommandIdentifier:"dup".to_string(),
									},
								)
								.await;

							let Commands = State.GetCommands();

							assert_eq!(Commands.len(), 1);

							match Commands.get("dup") {
								Some(CommandHandler::Proxied {
									SideCarIdentifier,
									..
								}) => {
									assert_eq!(SideCarIdentifier, "two")
								},

								_ => {
									panic!(
										"expected the overwritten proxied handler"
									)
								},
							}

							State.UnregisterCommand("dup").await;

							assert!(State.GetCommands().is_empty());

							State.UnregisterCommand("dup").await;

							assert!(State.GetCommands().is_empty());
						});
					},
				),

				Verify(
					"separate-instances-are-independent",

					Independence,

					Family,

					|| {
						let First = ExtensionRegistry::default();

						let Second = ExtensionRegistry::default();

						Run(async {
							First
								.SetExtensionScanPaths(vec![PathBuf::from(
									"/first",
								)])
								.await;

							First
								.EnableProposedAPI(
									"ext.a".to_string(),

									"api.one".to_string(),
								)
								.await;

							assert_eq!(First.GetNextProviderHandle().await, 1);

							assert_eq!(
								First.GetExtensionScanPaths(),

								vec![PathBuf::from("/first")]
							);

							assert!(
								First
									.GetEnabledProposedAPIs()
									.get("ext.a")
									.cloned()
									== Some(vec!["api.one".to_string()])
							);

							// A separate registry instance has its own
							// snapshots, actor and counter.
							assert!(Second.GetExtensionScanPaths().is_empty());

							assert!(Second.GetEnabledProposedAPIs().is_empty());

							assert!(Second.GetCommands().is_empty());

							assert_eq!(Second.GetNextProviderHandle().await, 1);
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorRegistry"))]
	{
		Unsupported(
			"State::ExtensionRegistry",

			"ExtensionRegistry",

			"ReactorRegistry",
		)
	}
}
