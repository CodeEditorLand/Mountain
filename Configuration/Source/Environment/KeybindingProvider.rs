//! # Mountain::Environment::KeybindingProvider: resolved keybinding assembly
//!
//! ## Contract
//!
//! - `GetResolvedKeybinding(&self) -> Result<Value, Error_Common::Enum>`:
//!   merges extension `contributes.keybindings`, dynamic registrations and user
//!   `keybindings.json` into a JSON array of `KeybindingRule`, each tagged with
//!   `source`, sorted by `(key, command)`.
//! - `MUST` merge entries by `key + when` (with `when` kept as source text) and
//!   let dynamic entries override extension contributions and user rules
//!   override both; a user command starting with `-` unbinds the entry.
//! - Refuses a missing app config dir with `ConfigurationLoad` (mechanism:
//!   `Result` from `map_err` + `?`); a malformed user keybindings file is
//!   logged and skipped, an unreadable one is ignored (mechanism: `match`).
//!
//! ## Limits
//!
//! - Malformed extension contributions and rules are skipped silently.
//! - A malformed user keybindings file drops every user rule, not only the bad
//!   one; dynamic entries carry no `args`.

use std::{collections::HashMap, sync::Arc};

use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
	Keybinding,
	Keybinding::Trait as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Manager;

use super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

/// One keybinding rule as stored in the resolved map.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct KeybindingRule {
	/// Key combination string from the contribution or registration.
	key:String,

	/// Command identifier to invoke; a leading `-` marks an unbind rule.
	command:String,

	/// Optional `when` clause kept as source text.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	when:Option<String>,

	/// Optional arguments passed to the command.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	args:Option<Value>,

	/// Provenance tag added during resolution; absent in the raw
	/// contribution JSON, so deserialization defaults it.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	source:Option<String>,
}

#[async_trait]
impl Keybinding::Trait for MountainEnvironment {
	/// Resolves all keybindings into a sorted JSON array.
	///
	/// # Errors
	///
	/// Returns `ConfigurationLoad` when the app config directory is
	/// unavailable.
	async fn GetResolvedKeybinding(&self) -> Result<Value, Error_Common::Enum> {
		dev_log!(
			"keybinding",
			"[KeybindingProvider] Resolving all keybindings..."
		);

		let mut ResolvedKeybindings:HashMap<String, KeybindingRule> =
			HashMap::new();

		// 1. Collect default keybindings from extensions
		let Extensions:HashMap<String, crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO> = self
			.ApplicationState
			.Extension
			.ScannedExtensions
			.ScannedExtensions
			.range_cloned::<String, _>(..)
			.collect();

		for (Identifier, Extension) in Extensions.iter() {
			match Extension
				.Contributes
				.as_ref()
				.and_then(|c| M!(c |> Key("keybindings")))
			{
				Some(Contributes) => {
					match M!(Contributes |> Arrayed) {
						Some(KeybindingsArray) => {
							for KeybindingValue in KeybindingsArray {
								match serde_json::from_value::<KeybindingRule>(
									KeybindingValue.clone(),
								) {
									Ok(mut KeybindingRule) => {
										KeybindingRule.source = Some(format!(
											"extension:{}",
											Identifier
										));

										let UniqueKey = format!(
											"{}{}",
											KeybindingRule.key,
											KeybindingRule
												.when
												.as_deref()
												.unwrap_or("")
										);

										ResolvedKeybindings
											.insert(UniqueKey, KeybindingRule);
									},

									Err(_) => {},
								}
							}
						},

						None => {},
					}
				},

				None => {},
			}
		}

		// 2. Overlay dynamically registered entries (keybinding:add /
		// RegisterExtensionKeybindings). They outrank static extension
		// contributions but stay below the user's keybindings.json.
		for Entry in
			self.ApplicationState.Feature.Keybindings.GetAllKeybindings()
		{
			let Rule = KeybindingRule {
				args:None,

				command:Entry.CommandID,

				key:Entry.Keybinding,

				source:Some(
					Entry
						.Source
						.map(|Owner| format!("dynamic:{}", Owner))
						.unwrap_or_else(|| "dynamic".to_string()),
				),

				when:Entry.When,
			};

			let UniqueKey =
				format!("{}{}", Rule.key, Rule.when.as_deref().unwrap_or(""));

			ResolvedKeybindings.insert(UniqueKey, Rule);
		}

		// 3. Load and apply user-defined keybindings from keybindings.json
		let UserKeybindingsPath = self
			.ApplicationHandle
			.path()
			.app_config_dir()
			.map_err(|Error| {
				Error_Common::Enum::ConfigurationLoad {
					Description:format!(
						"Cannot find app config dir: {}",
						Error
					),
				}
			})?
			.join("keybindings.json");

		let RunTime = self
			.ApplicationHandle
			.state::<Arc<ApplicationRunTime>>()
			.inner()
			.clone();

		match RunTime.Run(ReadFile(UserKeybindingsPath)).await {
			Ok(Content) => {
				match serde_json::from_slice::<Vec<KeybindingRule>>(&Content) {
					Ok(UserKeybindings) => {
						for mut UserKeybinding in UserKeybindings {
							let UniqueKey = format!(
								"{}{}",
								UserKeybinding.key,
								UserKeybinding.when.as_deref().unwrap_or("")
							);

							if UserKeybinding.command.starts_with('-') {
								ResolvedKeybindings.remove(&UniqueKey);
							} else {
								UserKeybinding.source =
									Some("user".to_string());

								ResolvedKeybindings
									.insert(UniqueKey, UserKeybinding);
							}
						}
					},

					Err(_) => {
						dev_log!(
							"keybinding",
							"warn: [KeybindingProvider] Failed to parse user \
							 keybindings.json. It may be malformed."
						);
					},
				}
			},

			Err(_) => {},
		}

		let mut FinalRules:Vec<KeybindingRule> =
			ResolvedKeybindings.into_values().collect();

		// HashMap iteration order is nondeterministic; sort so repeated
		// calls (and conflict reports built on top) are stable.
		FinalRules
			.sort_by(|A, B| (&A.key, &A.command).cmp(&(&B.key, &B.command)));

		Ok(json!(FinalRules))
	}
}
