//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionTipsService: extension tips channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `extensionTipsService:*` and the legacy `extensions:get*BasedTips`
//!   aliases by method name:
//!   - `getConfigBasedTips(<folder>)`: `Config_Based_Tips::Fn` reads the
//!     product document's `configBasedExtensionTips`, reads each named config
//!     file under the folder and answers one `IConfigBasedExtensionTip` row per
//!     recommendation whose `contentPattern` (when present) matches the file
//!     text with JavaScript `i`/`m` semantics; a recommendation without a
//!     pattern always applies.
//!   - `getImportantExecutableBasedTips` / `getOtherExecutableBasedTips` /
//!     `getImportantExecutableBasedTipsForExecutable(<exe>)`:
//!     `Executable_Based_Tips::Fn` reads `exeBasedExtensionTips` and answers one
//!     `IExecutableBasedExtensionTip` row per recommendation whose executable
//!     is present (Windows `windowsPath` with the product placeholders expanded
//!     through `Hosted::Environment::Read`, else `/usr/local/bin/<exe>`,
//!     `/usr/bin/<exe>` or `$HOME/<exe>`).
//!   - `getAllWorkSpacesTips`: `[]`; no workspace tips source is modelled.
//!   - unknown commands return `None`.
//! - With no product tips data the answers are empty lists, exactly like
//!   upstream `ExtensionTipsService` with no product configuration; no
//!   recommendation is invented.
//!
//! ## Limits
//!
//! - No workspace-tip provider exists, so `getAllWorkSpacesTips` is always
//!   empty.
//! - Executable tips check path existence only, not executable permission bits.
//! - Config-tip content patterns compile through `Hosted::Regex` bounded
//!   compilation; a pattern the engine rejects skips that recommendation (and
//!   is logged) instead of failing the list, because upstream catches the
//!   per-config error the same way.
//! - A missing folder argument for `getConfigBasedTips` is a parameter error,
//!   not an empty list.

/// Reads and matches `configBasedExtensionTips` against a workspace folder.
pub mod Config_Based_Tips;

/// Reads and probes `exeBasedExtensionTips` against the host executables.
pub mod Executable_Based_Tips;

/// Dispatches one `extensionTipsService:*` or `extensions:get*BasedTips`
/// command, or `None` when unknown.
pub fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	let Method = Command
		.rsplit_once(':')
		.map(|(_, Method)| Method)
		.unwrap_or(Command);

	match Method {
		"getConfigBasedTips" => Some(Config_Based_Tips::Fn(Arguments)),

		"getImportantExecutableBasedTips" => {
			Some(Executable_Based_Tips::Fn(true, None))
		},

		"getOtherExecutableBasedTips" => {
			Some(Executable_Based_Tips::Fn(false, None))
		},

		"getImportantExecutableBasedTipsForExecutable" => {
			let Executable = Arguments
				.first()
				.and_then(|Each| {
					Each.as_str()
						.or_else(|| {
							Each.get("exeName").and_then(Value::as_str)
						})
						.or_else(|| {
							Each.get("executable")
								.and_then(Value::as_str)
						})
				})
				.map(str::trim)
				.filter(|Name| !Name.is_empty())
				.map(str::to_string);

			Some(Executable_Based_Tips::Fn(
				true,

				Executable.as_deref(),
			))
		},

		"getAllWorkSpacesTips" => Some(Ok(json!([]))),

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	/// With no product tips data the executable and workspace lists are empty.
	#[test]
	fn reports_no_tips_without_product_data() {
		for Method in [
			"extensionTipsService:getImportantExecutableBasedTips",

			"extensionTipsService:getOtherExecutableBasedTips",

			"extensionTipsService:getAllWorkSpacesTips",

			"extensions:getImportantExecutableBasedTips",
		] {
			assert_eq!(
				Route(Method, &[]).expect("tips arm").unwrap(),

				json!([])
			);
		}

		assert!(Route("extensionTipsService:unknown", &[]).is_none());
	}

	/// A config tip row is emitted only when its config file holds the pattern.
	#[test]
	fn config_based_tips_match_a_config_file() {
		let Folder =
			std::env::temp_dir().join(format!("land-tips-{}", std::process::id()));

		std::fs::create_dir_all(&Folder).expect("temp folder");

		std::fs::write(Folder.join("settings.json"), "{ \"eslint.enable\": true }")
			.expect("temp config");

		let Tips = json!({
			"eslint": {
				"configName": "settings.json",
				"configPath": "settings.json",
				"recommendations": {
					"dbaeumer.vscode-eslint": { "contentPattern": "eslint\\.", "important": true, "name": "ESLint" },
					"unrelated.extension": { "contentPattern": "prettier\\.", "name": "Prettier" }
				}
			}
		});

		let Rows = super::Config_Based_Tips::From_Object(&Tips, &Folder, "file");

		assert_eq!(Rows.len(), 1);

		assert_eq!(Rows[0]["extensionId"], json!("dbaeumer.vscode-eslint"));

		assert_eq!(Rows[0]["important"], json!(true));

		assert_eq!(Rows[0]["configName"], json!("settings.json"));

		let _ = std::fs::remove_dir_all(&Folder);
	}

	/// Executable tips split by recommendation importance and probe the exe.
	#[test]
	fn executable_based_tips_split_by_importance() {
		let Tips = json!({
			"python": {
				"friendlyName": "Python",
				"important": true,
				"recommendations": {
					"ms-python.python": { "important": true, "name": "Python" },
					"ms-python.vscode-pylance": { "name": "Pylance" }
				}
			}
		});

		let Present = |Exe_Name:&str, _Windows_Path:Option<&str>| -> bool {
			Exe_Name == "python"
		};

		let (Important, Other) =
			super::Executable_Based_Tips::Rows_With(&Tips, Present);

		assert_eq!(Important.len(), 1);

		assert_eq!(Important[0]["extensionId"], json!("ms-python.python"));

		assert_eq!(Important[0]["exeFriendlyName"], json!("Python"));

		assert_eq!(Other.len(), 1);

		assert_eq!(Other[0]["extensionId"], json!("ms-python.vscode-pylance"));
	}

	use serde_json::json;

	use super::Route;
}

use serde_json::{Value, json};
