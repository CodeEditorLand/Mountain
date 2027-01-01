//! # LibraryMountain::Environment::Language::KeybindingProvider::Contract::ImplKeybinding: leaf

#[async_trait]
impl Keybinding::WorkbenchKeybinding for MountainEnvironment {

	/// Resolves all keybindings into a sorted JSON array.
	///
	/// # Errors
	///
	/// Returns `ConfigurationLoad` when the app config directory is
	/// unavailable.
	async fn GetResolvedKeybinding(&self) -> Result<Value, Error_Common::ErrorCommon> {
		dev_log!(
			"keybinding",

			"[KeybindingProvider] Resolving all keybindings..."
		);

		let Keybindings = &self.ApplicationState.Feature.Keybindings;

		let UserKeybindingsPath = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration::Fn(
			&self.ApplicationHandle,
		)
			.map_err(|Error| {
				Error_Common::ErrorCommon::ConfigurationLoad {
					Description:format!(
						"Cannot find app config dir: {}",

						Error
					),
				}
			})?
			.join(Common::Profile::Layout::File::KeybindingsFile::Const);

		let DynamicKeybindingsPath = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration::Fn(
			&self.ApplicationHandle,
		)
			.map_err(|Error| {
				Error_Common::ErrorCommon::ConfigurationLoad {
					Description:format!(
						"Cannot find app config dir: {}",

						Error
					),
				}
			})?
			.join(DynamicKeybindingsFile);

		// Hydrate persisted user-level entries into the in-memory state once
		// per process, so a later raw `keybinding:add`/`keybinding:remove` IPC
		// mutates the full set. The path-keyed marker stops a fresh start from
		// re-hydrating entries the user removed in this process.
		let DynamicKey = DynamicKeybindingsPath.to_string_lossy().to_string();

		let HydratedSet = HydratedDynamicFiles.get_or_init(|| {
			std::sync::Mutex::new(BBTreeSet::new())
		});

		let AlreadyHydrated = HydratedSet
			.lock()
			.map(|Set| Set.contains(&DynamicKey))
			.unwrap_or(false);

		let mut DynamicMalformed = false;

		if !AlreadyHydrated {
			match LoadDynamicKeybindings(&DynamicKeybindingsPath).await {
				Some(Persisted) => {
					let StateUserCommands:BBTreeSet<String> =
						Keybindings
							.GetAllKeybindings()
							.into_iter()
							.filter(|Entry| Entry.Source.is_none())
							.map(|Entry| Entry.CommandID)
							.collect();

					for Entry in Persisted {
						if StateUserCommands.contains(&Entry.CommandID) {
							continue;
						}

						// Under `ReactorKeybindings` the state writer is async
						// (it awaits the keybinding actor's reply); default
						// mode keeps the original synchronous call.
						#[cfg(not(feature = "ReactorKeybindings"))]
						Keybindings.AddKeybinding(
							Entry.CommandID,

							Entry.Keybinding,

							Entry.When,
						);

						#[cfg(feature = "ReactorKeybindings")]
						Keybindings
							.AddKeybinding(
								Entry.CommandID,

								Entry.Keybinding,

								Entry.When,
							)
							.await;
					}

					if let Ok(mut Set) = HydratedSet.lock() {
						Set.insert(DynamicKey);
					}
				},

				None => {
					// Malformed file: leave it untouched and do not hydrate.
					DynamicMalformed = true;
				},
			}
		}

		// Cache key: dynamic-entry revision plus the user file's metadata.
		// A stat is far cheaper than reading and parsing the file, and a
		// missing file stamps as absent so creating it invalidates.
		let (Modified, Length) = std::fs::metadata(&UserKeybindingsPath)
			.map(|Metadata| (Metadata.modified().ok(), Metadata.len()))
			.unwrap_or((None, 0));

		let Stamp = ResolvedKeybindingStamp::New(
			Keybindings.GetRevision(),

			Modified,

			Length,
		);

		if let Some(Cached) = Keybindings.GetResolvedCache(&Stamp) {
			return Ok(Cached);
		}

		let mut ResolvedKeybindings:BBTreeMap<String, KeybindingRule> =
			BBTreeMap::new();

		// 1. Collect default keybindings from extensions
		let Extensions:Vec<(
			String,

			crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO,
		)> = self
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

		// 2. Overlay dynamically registered entries. Persisted user-level
		// entries were hydrated into this state above; extension-owned entries
		// stay in memory and are re-registered by the extension host. Both
		// outrank static extension contributions but stay below the user's
		// keybindings.json.
		let InMemoryEntries =
			self.ApplicationState.Feature.Keybindings.GetAllKeybindings();

		let LiveUserCommands:BBTreeSet<String> =
			InMemoryEntries
				.iter()
				.filter(|Entry| Entry.Source.is_none())
				.map(|Entry| Entry.CommandID.clone())
				.collect();

		for Entry in &InMemoryEntries {
			let Rule = KeybindingRule {
				args:None,

				command:Entry.CommandID.clone(),

				key:Entry.Keybinding.clone(),

				source:Some(
					Entry
						.Source
						.clone()
						.map(|Owner| format!("dynamic:{}", Owner))
						.unwrap_or_else(|| "dynamic".to_string()),
				),

				when:Entry.When.clone(),
			};

			let UniqueKey =
				format!("{}{}", Rule.key, Rule.when.as_deref().unwrap_or(""));

			ResolvedKeybindings.insert(UniqueKey, Rule);
		}

		// 3. Load and apply user-defined keybindings from keybindings.json
		let RunTime = self
			.ApplicationHandle
			.state::<Arc<ApplicationRunTime>>()
			.inner()
			.clone();

		match RunTime.Run(ReadFile(UserKeybindingsPath.clone())).await {
			Ok(Content) => {
				match serde_json::from_slice::<Vec<Value>>(&Content) {
					Ok(RawUserKeybindings) => {
						let mut SkippedEntries = 0usize;

						for RawUserKeybinding in RawUserKeybindings {
							let mut UserKeybinding =
								match serde_json::from_value::<KeybindingRule>(
									RawUserKeybinding,
								) {
									Ok(UserKeybinding) => UserKeybinding,

									Err(Error) => {
										SkippedEntries += 1;

										dev_log!(
											"keybinding",

											"warn: [KeybindingProvider] \
										 skipping malformed entry in {}: \
										 {}",
											UserKeybindingsPath.display(),

											Error
										);

										continue;
									},
								};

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

						if SkippedEntries > 0 {
							let Message = format!(
								"Skipped {} malformed entr{} in user \
								 keybindings.json ({}); the remaining \
								 entries were applied.",
								SkippedEntries,

								if SkippedEntries == 1 { "y" } else { "ies" },

								UserKeybindingsPath.display()
							);

							dev_log!(
								"keybinding",

								"warn: [KeybindingProvider] {}",

								Message
							);

							let _ = crate::IPC::SkyEmit::LogSkyEmit(
								&self.ApplicationHandle,

								Common::IPC::SkyEvent::Enum::NotificationShow
									.AsStr(),

								json!({
									"actions": [],
									"id": "keybindings-malformed-entries",
									"message": Message,
									"severity": "warning",
								}),
							);
						}
					},

					Err(Error) => {
						// Keep the user's bytes: a parse failure must not
						// silently discard every rule in the file.
						let BackupPath =
							UserKeybindingsPath.with_extension("json.bak");

						let BackupNote =
							match tokio::fs::write(&BackupPath, &Content).await
							{
								Ok(()) => {
									format!(
										"A copy was saved to {}.",

										BackupPath.display()
									)
								},

								Err(BackupError) => {
									format!(
										"A backup could not be saved to {}: {}",

										BackupPath.display(),

										BackupError
									)
								},
							};

						let Message = format!(
							"Failed to parse user keybindings.json ({}): {}. {}",

							UserKeybindingsPath.display(),

							Error,

							BackupNote
						);

						dev_log!(
							"keybinding",

							"warn: [KeybindingProvider] {}",

							Message
						);

						let _ = crate::IPC::SkyEmit::LogSkyEmit(
							&self.ApplicationHandle,

							Common::IPC::SkyEvent::Enum::NotificationShow
								.AsStr(),

							json!({
								"actions": [],
								"id": "keybindings-malformed",
								"message": Message,
								"severity": "warning",
							}),
						);
					},
				}
			},

			Err(_) => {},
		}

		let mut FinalRules:Vec<KeybindingRule> =
			ResolvedKeybindings.into_values().collect();

		// The map is ordered by key+when; sort by (key, command) so the
		// wire order stays stable across calls and conflict reports.
		FinalRules
			.sort_by(|A, B| (&A.key, &A.command).cmp(&(&B.key, &B.command)));

		let Resolved = json!(FinalRules);

		// Only cache when no dynamic entry mutated while we were building;
		// a stale stamp must not survive a concurrent add/remove.
		if Keybindings.GetRevision() == Stamp.Body.Revision {
			#[cfg(not(feature = "ReactorKeybindings"))]
			Keybindings.SetResolvedCache(Stamp, Resolved.clone());

			#[cfg(feature = "ReactorKeybindings")]
			Keybindings.SetResolvedCache(Stamp, Resolved.clone()).await;
		}

		// Mirror user-level entries to the dynamic file. The raw
		// `keybinding:add`/`keybinding:remove` IPC mutates the feature state
		// directly, so this is the write that makes it survive a restart. An
		// empty list is written when a dynamic file already exists (the user
		// removed the last entry after hydration); a fresh start with no file
		// writes nothing. A malformed file is never overwritten.
		if !DynamicMalformed
			&& (!LiveUserCommands.is_empty() || DynamicKeybindingsPath.exists())

		{
			M!(SaveDynamicKeybindings(
				&DynamicKeybindingsPath,

				&InMemoryEntries,
			)
			.await |> Best_Effort(|Error| dev_log!(
					"keybinding",

					"warn: [KeybindingProvider] failed to persist dynamic \
					 keybindings: {}",
					Error
				)));
		}

		Ok(Resolved)
	}

	/// Returns every keybinding rule in resolved form.
	///
	/// Reuses the same merge as `GetResolvedKeybinding` so the all-rules
	/// view (extension contributions, dynamic registrations and user
	/// `keybindings.json`) stays consistent with resolution.
	async fn GetAllKeybindings(&self) -> Result<Value, Error_Common::ErrorCommon> {
		self.GetResolvedKeybinding().await
	}

	/// Adds or replaces one dynamic keybinding rule.
	///
	/// The rule is parsed from the `keybinding`/`key`, `command` and optional
	/// `when` fields. A missing command or key is refused as
	/// `InvalidArgument`; a successful add bumps the state revision so the
	/// resolved cache is rebuilt on the next read.
	async fn AddKeybinding(
		&self,

		Rule:Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Command = Rule
			.get("command")
			.or_else(|| Rule.get("CommandID"))
			.or_else(|| Rule.get("CommandId"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let Key = Rule
			.get("key")
			.or_else(|| Rule.get("keybinding"))
			.or_else(|| Rule.get("Keybinding"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		if Command.is_empty() || Key.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName:"Rule".to_string(),
				Reason:"A keybinding rule requires non-empty 'command' and \
				        'key' fields"
					.to_string(),
			});
		}

		// Under `ReactorKeybindings` the state writer is async (it awaits the
		// keybinding actor's reply); default mode keeps the original
		// synchronous call.
		#[cfg(not(feature = "ReactorKeybindings"))]
		self.ApplicationState.Feature.Keybindings.AddKeybinding(
			Command,

			Key,

			Rule.get("when").and_then(Value::as_str).map(str::to_string),
		);

		#[cfg(feature = "ReactorKeybindings")]
		self.ApplicationState
			.Feature
			.Keybindings
			.AddKeybinding(
				Command,

				Key,

				Rule.get("when").and_then(Value::as_str).map(str::to_string),
			)
			.await;

		let DynamicKeybindingsPath = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration::Fn(
			&self.ApplicationHandle,
		)
			.map_err(|Error| {
				Error_Common::ErrorCommon::ConfigurationLoad {
					Description:format!(
						"Cannot find app config dir: {}",

						Error
					),
				}
			})?
			.join(DynamicKeybindingsFile);

		M!(SaveDynamicKeybindings(
			&DynamicKeybindingsPath,

			&self.ApplicationState.Feature.Keybindings.GetAllKeybindings(),
		)
		.await |> Best_Effort(|Error| dev_log!(
				"keybinding",

				"warn: [KeybindingProvider] failed to persist dynamic \
				 keybindings: {}",
				Error
			)));

		Ok(())
	}

	/// Removes every dynamic keybinding rule bound to the rule's command.
	async fn RemoveKeybinding(
		&self,

		Rule:Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Command = Rule
			.get("command")
			.or_else(|| Rule.get("CommandID"))
			.or_else(|| Rule.get("CommandId"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		if Command.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName:"Rule".to_string(),
				Reason:"A keybinding rule requires a non-empty 'command' \
				        field"
					.to_string(),
			});
		}

		// Under `ReactorKeybindings` the state writer is async (it awaits the
		// keybinding actor's reply); default mode keeps the original
		// synchronous call.
		#[cfg(not(feature = "ReactorKeybindings"))]
		self.ApplicationState.Feature.Keybindings.RemoveKeybinding(&Command);

		#[cfg(feature = "ReactorKeybindings")]
		self.ApplicationState
			.Feature
			.Keybindings
			.RemoveKeybinding(&Command)
			.await;

		let DynamicKeybindingsPath = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration::Fn(
			&self.ApplicationHandle,
		)
			.map_err(|Error| {
				Error_Common::ErrorCommon::ConfigurationLoad {
					Description:format!(
						"Cannot find app config dir: {}",

						Error
					),
				}
			})?
			.join(DynamicKeybindingsFile);

		M!(SaveDynamicKeybindings(
			&DynamicKeybindingsPath,

			&self.ApplicationState.Feature.Keybindings.GetAllKeybindings(),
		)
		.await |> Best_Effort(|Error| dev_log!(
				"keybinding",

				"warn: [KeybindingProvider] failed to persist dynamic \
				 keybindings: {}",
				Error
			)));

		Ok(())
	}

	/// Looks up the first resolved rule whose key matches `Key` and whose
	/// `when` clause matches `When` (when supplied).
	async fn LookupKeybinding(
		&self,

		Key:String,

		When:Option<String>,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		let Resolved = self.GetResolvedKeybinding().await?;

		if let Some(Rules) = Resolved.as_array() {
			for Rule in Rules {
				if Rule.get("key").and_then(Value::as_str) != Some(Key.as_str())

				{
					continue;
				}

				if let Some(ExpectedWhen) = When.as_deref() {
					if Rule.get("when").and_then(Value::as_str)

						!= Some(ExpectedWhen)

					{
						continue;
					}
				}

				return Ok(Some(Rule.clone()));
			}
		}

		Ok(None)
	}

	/// Resolves `Key` under `When` to its rule (command, args, key, when).
	async fn ResolveKeybinding(
		&self,

		Key:String,

		When:Option<String>,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		self.LookupKeybinding(Key, When).await
	}

	/// Evaluates a `when` clause against the current context snapshot.
	///
	/// The context is the current state-derived key set: workspace trust,
	/// active editor presence and folder count. An unparseable clause
	/// evaluates to `false`, matching `deserialize::EvaluateClause`.
	async fn EvaluateWhenClause(
		&self,

		When:String,
	) -> Result<bool, Error_Common::ErrorCommon> {
		let FolderCount =
			self.ApplicationState.Workspace.GetWorkSpaceFolders().len();

		let Context = json!({
			"openDocuments": self.ApplicationState.Feature.Documents.Count(),
			"terminals": self.ApplicationState.Feature.Terminals.Count(),
			"workspaceFolderCount": FolderCount,
			"workspaceTrusted": self.ApplicationState.Workspace.GetTrustStatus(),
		});

		Ok(deserialize::Evaluate::EvaluateClause::Fn(
			Some(When.as_str()),

			&Context,
		))
	}
}

use std::sync::Arc;

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
	Keybinding,
	Keybinding::WorkbenchKeybinding as _,
};

use async_trait::async_trait;

use bbtree::unsync::BBTreeMap;

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	State::{
		DynamicKeybindingsFile::Const as DynamicKeybindingsFile,
		HydratedDynamicFiles::Const as HydratedDynamicFiles,
		KeybindingRule::StateKeybindingRule as KeybindingRule,
	},
	Storage::{
		LoadDynamicKeybindings::Fn as LoadDynamicKeybindings,
		SaveDynamicKeybindings::Fn as SaveDynamicKeybindings,
	},
};

use crate::{
	ApplicationState::State::FeatureState::Editor::Keybindings::{
		KeybindingEntry::KeybindingsKeybindingEntry as KeybindingEntry,
		ResolvedKeybindingStamp,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
	dev_log,
};

use bbtree::unsync::BBTreeSet;
