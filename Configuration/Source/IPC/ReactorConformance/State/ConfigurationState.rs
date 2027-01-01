//! # LibraryMountain::IPC::ReactorConformance::State::ConfigurationState: configuration-scope reactor checks
//!
//! ## Contract
//!
//! - With `ReactorConfiguration`, exercises global, workspace and memory scope
//!   reads and writes through the real `ConfigurationState` handle: dotted-path
//!   writes, refused paths, whole-tree replacement and scope isolation.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `ConfigurationState` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorConfiguration")]
	{
		use serde_json::json;

		use crate::{
			ApplicationState::State::ConfigurationState::StateConfigurationState as ConfigurationState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "ConfigurationState";

		let SetGlobalValue = "ConfigurationState::SetGlobalValue";

		let SetGlobalConfiguration =
			"ConfigurationState::SetGlobalConfiguration";

		let SetWorkSpaceConfiguration =
			"ConfigurationState::SetWorkSpaceConfiguration";

		let SetMemoryConfiguration =
			"ConfigurationState::SetMemoryConfiguration";

		Suite::new(
			"State::ConfigurationState",

			Family,

			vec![
				Verify(
					"dotted-path-creates-nested-tree",

					SetGlobalValue,

					Family,

					|| {
						let State = ConfigurationState::default();

						Run(async {
							State
								.SetGlobalValue("editor.fontSize", json!(16))
								.await;

							assert_eq!(
								State.GetGlobalConfiguration(),

								json!({ "editor": { "fontSize": 16 } })
							);

							assert_eq!(
								State.GetGlobalValue("editor"),

								Some(json!({ "fontSize": 16 }))
							);
						});
					},
				),

				Verify(
					"refused-paths-leave-tree-unchanged",

					SetGlobalValue,

					Family,

					|| {
						let State = ConfigurationState::default();

						Run(async {
							State
								.SetGlobalValue("editor.fontSize", json!(16))
								.await;

							let TooDeep = (0..52)
								.map(|Index| format!("k{Index}"))
								.collect::<Vec<_>>()
								.join(".");

							State.SetGlobalValue(&TooDeep, json!(1)).await;

							State.SetGlobalValue("", json!(1)).await;

							assert_eq!(
								State.GetGlobalConfiguration(),

								json!({ "editor": { "fontSize": 16 } }),

								"a refused path must leave the global tree unchanged"
							);
						});
					},
				),

				Verify(
					"whole-tree-replacement",

					SetGlobalConfiguration,

					Family,

					|| {
						let State = ConfigurationState::default();

						Run(async {
							State
								.SetGlobalValue("editor.fontSize", json!(16))
								.await;

							State
								.SetGlobalConfiguration(
									json!({ "files.autoSave": "onFocusChange" }),
								)
								.await;

							assert_eq!(
								State.GetGlobalConfiguration(),

								json!({ "files.autoSave": "onFocusChange" })
							);

							assert_eq!(
								State.GetWorkSpaceConfiguration(),

								json!({})
							);

							assert_eq!(
								State.GetMemoryConfiguration(),

								json!({})
							);
						});
					},
				),

				Verify(
					"replace-keeps-global-and-memory",

					SetWorkSpaceConfiguration,

					Family,

					|| {
						let State = ConfigurationState::default();

						Run(async {
							State
								.SetGlobalValue("editor.fontSize", json!(14))
								.await;

							State
								.SetWorkSpaceConfiguration(
									json!({ "editor.fontSize": 18 }),
								)
								.await;

							State
								.SetMemoryConfiguration(
									json!({ "editor.fontSize": 22 }),
								)
								.await;

							State
								.SetWorkSpaceConfiguration(
									json!({ "terminal.integrated.fontSize": 11 }),
								)
								.await;

							assert_eq!(
								State.GetGlobalConfiguration(),

								json!({ "editor": { "fontSize": 14 } })
							);

							assert_eq!(
								State.GetMemoryConfiguration(),

								json!({ "editor.fontSize": 22 })
							);

							assert_eq!(
								State.with_workspace(|Config| Config.clone()),

								json!({ "terminal.integrated.fontSize": 11 })
							);
						});
					},
				),

				Verify(
					"scopes-are-independent-and-clones-share",

					SetMemoryConfiguration,

					Family,

					|| {
						let State = ConfigurationState::default();

						Run(async {
							State
								.SetGlobalValue("editor.fontSize", json!(14))
								.await;

							State
								.SetWorkSpaceConfiguration(
									json!({ "editor.fontSize": 18 }),
								)
								.await;

							State
								.SetMemoryConfiguration(
									json!({ "editor.fontSize": 22 }),
								)
								.await;

							let Clone = State.clone();

							Clone
								.SetMemoryConfiguration(
									json!({ "editor.tabSize": 2 }),
								)
								.await;

							assert_eq!(
								State.GetGlobalConfiguration(),

								json!({ "editor": { "fontSize": 14 } })
							);

							assert_eq!(
								State.GetWorkSpaceConfiguration(),

								json!({ "editor.fontSize": 18 })
							);

							assert_eq!(
								State.GetMemoryConfiguration(),

								json!({ "editor.tabSize": 2 })
							);
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorConfiguration"))]
	{
		Unsupported(
			"State::ConfigurationState",

			"ConfigurationState",

			"ReactorConfiguration",
		)
	}
}
