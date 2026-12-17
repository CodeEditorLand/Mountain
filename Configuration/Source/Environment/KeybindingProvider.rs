//! # Mountain::Environment::KeybindingProvider
//!
//! ## What this is
//!
//! `Keybinding::Provider::Trait` for `MountainEnvironment`: `GetResolvedKeybinding`
//! merges extension `contributes.keybindings`, dynamic entries
//! (`dynamic[:id]`) and user `keybindings.json` (`user`, `-` commands unbind),
//! tags each rule with `source`, keeps `when` as source text and sorts the
//! result for deterministic conflict reports.
//!
//! ## What it refuses
//!
//! - A missing app config dir: `ConfigurationLoad`; malformed user keybindings:
//!   logged and skipped; malformed extension rules: skipped.

use std::{collections::HashMap, sync::Arc};

use CommonLibrary::{
	Effect::RunTime::Trait as _,
	Error::Common,
	FileSystem::ReadFile::Fn as ReadFile,
	Keybinding,
	Keybinding::Provider::Trait as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Manager;

use super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

// Still pending: localization, custom schemes (vim/emacs/sublime),
// keybinding recording, per-profile keybindings, export/import,
// search/discovery UI, telemetry.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct KeybindingRule {
	key:String,

	command:String,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	when:Option<String>,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	args:Option<Value>,

	/// Provenance tag added during resolution; absent in the raw
	/// contribution JSON, so deserialization defaults it.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	source:Option<String>,
}

#[async_trait]
impl Keybinding::Provider::Trait for MountainEnvironment {
	async fn GetResolvedKeybinding(&self) -> Result<Value, Common::Enum> {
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
				key:Entry.Keybinding,

				command:Entry.CommandID,

				when:Entry.When,

				args:None,

				source:Some(
					Entry
						.Source
						.map(|Owner| format!("dynamic:{}", Owner))
						.unwrap_or_else(|| "dynamic".to_string()),
				),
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
				Common::Enum::ConfigurationLoad {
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
								// Unbind rule
								ResolvedKeybindings.remove(&UniqueKey);
							} else {
								// Override rule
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
