//! # LibraryMountain::Environment::KeybindingProvider: resolved keybinding assembly
//!
//! ## Contract
//!
//! - `GetResolvedKeybinding(&self) -> Result<Value, Error_Common::Enum>`:
//!   merges extension `contributes.keybindings`, dynamic registrations and user
//!   `keybindings.json` into a JSON array of `KeybindingRule`, each tagged with
//!   `source`, sorted by `(key, command)`.
//! - `GetAllKeybindings` returns the same resolved array. `AddKeybinding`
//!   parses `command`/`CommandId`, `key`/`keybinding` and optional `when` from
//!   the rule and replaces the dynamic entry for that command;
//!   `RemoveKeybinding` drops every dynamic entry for the rule's command; a
//!   missing command or key is refused with `InvalidArgument`.
//! - `LookupKeybinding` returns the first resolved rule whose key matches and
//!   whose `when` equals the supplied clause (when given); `ResolveKeybinding`
//!   returns the same rule; `EvaluateWhenClause` evaluates the clause against
//!   the current workspace-trust, folder-count, open-document and terminal
//!   context snapshot (an unparseable clause is `false`).
//! - `MUST` merge entries by `key + when` (with `when` kept as source text) and
//!   let dynamic entries override extension contributions and user rules
//!   override both; a user command starting with `-` unbinds the entry.
//! - Refuses a missing app config dir with `ConfigurationLoad` (mechanism:
//!   `Result` from `map_err` + `?`); a malformed user keybindings file is
//!   logged and skipped, an unreadable one is ignored (mechanism: `match`).
//! - `MUST` cache the resolved list keyed by the `KeybindingState` revision and
//!   the user file's mtime/length, so an unchanged list is not rebuilt or
//!   re-read per call; a dynamic add/remove or a touched/created/removed user
//!   file invalidates it.
//! - `MUST` persist user-level dynamic entries (`AddKeybinding` /
//!   `keybinding:add`, `Source: None`) to `<app config
//!   dir>/dynamic-keybindings.json`, beside `keybindings.json`, and load them
//!   again on the next resolution: entries added through the raw
//!   `keybinding:add` IPC are mirrored to the file on the next
//!   `GetResolvedKeybinding`/`GetAllKeybindings`, and the provider-level
//!   `AddKeybinding`/`RemoveKeybinding` write the file immediately. On the
//!   first resolution in a process the persisted entries are hydrated into
//!   `KeybindingState` as `Source: None` entries, so later raw
//!   `keybinding:add`/`keybinding:remove` mutations operate on the full set.
//!
//! ## Limits
//!
//! - Malformed extension contributions and rules are skipped silently.
//! - User `keybindings.json` is parsed entry by entry: a malformed entry is
//!   logged and skipped while the remaining entries still apply. Only a file
//!   that is not a JSON array (or cannot be read as JSON at all) is treated as
//!   malformed as a whole; its raw bytes are copied to `keybindings.json.bak`
//!   and a warning notification reports the parse error. A summary warning is
//!   emitted when entries were skipped. The same per-entry recovery applies to
//!   `dynamic-keybindings.json`. Dynamic entries carry no `args`.
//! - Only `User/keybindings.json` and extension `contributes.keybindings` and
//!   user-level dynamic entries in `dynamic-keybindings.json` survive a
//!   restart. Entries owned by an extension (`RegisterExtensionKeybindings`,
//!   `Source: Some`) live only in `ApplicationState.Feature.Keybindings`
//!   (process memory) and are expected to be re-registered by the extension
//!   host; the provider does not write them to disk. Hydration is remembered
//!   per dynamic-file path for the process lifetime: a raw `keybinding:remove`
//!   of the last user entry clears the dynamic file on the next resolution (the
//!   process knows it hydrated the file), while a fresh process with an empty
//!   state hydrates whatever the file holds. Hydration calls
//!   `KeybindingState::AddKeybinding`, so a persisted user entry for a command
//!   also removes an extension-owned dynamic entry for that command (the user
//!   entry is the one that wins in resolution). An external edit of
//!   `dynamic-keybindings.json` is not picked up while the resolved cache stamp
//!   (revision + user file metadata) is unchanged, and hydration itself is
//!   one-shot per process. A malformed dynamic file (not a JSON array) is
//!   logged and skipped and is not overwritten on that resolution; malformed
//!   individual dynamic entries are logged and skipped. A failed dynamic-file
//!   write is logged and the in-memory entry still applies for this session.
//!   The write goes through a sibling `dynamic-keybindings.json.tmp` rename.

use std::sync::Arc;

use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
	Keybinding,
	Keybinding::Trait as _,
};
use async_trait::async_trait;
use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::FeatureState::Keybindings::{
		KeybindingEntry,
		ResolvedKeybindingStamp,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
	dev_log,
};

/// File holding user-level dynamic keybindings (`keybinding:add`) across
/// restarts, beside the user `keybindings.json` in the app config dir.
const DynamicKeybindingsFile:&str = "dynamic-keybindings.json";

/// Dynamic files whose persisted user entries have already been hydrated into
/// the in-memory `KeybindingState` during this process. Keyed by file path so
/// environments and tests with different config directories stay independent.
static HydratedDynamicFiles:std::sync::OnceLock<
	std::sync::Mutex<std::collections::HashSet<String>>,
> = std::sync::OnceLock::new();

/// Load user-level dynamic entries from `path`.
///
/// A missing file yields `Some(empty)`; malformed individual entries are
/// logged and skipped. A file that is not a JSON array is logged and returns
/// `None` so the caller leaves the file untouched.
async fn LoadDynamicKeybindings(
	Path:&std::path::Path,
) -> Option<Vec<KeybindingEntry>> {
	let Content = match tokio::fs::read(Path).await {
		Ok(Content) => Content,

		Err(_) => return Some(Vec::new()),
	};

	match serde_json::from_slice::<Vec<Value>>(&Content) {
		Ok(RawEntries) => {
			let mut Entries:Vec<KeybindingEntry> = Vec::new();

			for RawEntry in RawEntries {
				match serde_json::from_value::<KeybindingEntry>(RawEntry) {
					Ok(Entry) => {
						if Entry.Source.is_none() {
							Entries.push(Entry);
						}
					},

					Err(Error) => {
						dev_log!(
							"keybinding",
							"warn: [KeybindingProvider] skipping malformed \
							 entry in {}: {}",
							Path.display(),
							Error
						);
					},
				}
			}

			Some(Entries)
		},

		Err(Error) => {
			dev_log!(
				"keybinding",
				"warn: [KeybindingProvider] failed to parse {}: {}",
				Path.display(),
				Error
			);

			None
		},
	}
}

/// Write the user-level (`Source: None`) dynamic entries to `path` atomically
/// through a sibling temporary file.
///
/// Returns the write error so the caller can log it; the in-memory state has
/// already been updated.
async fn SaveDynamicKeybindings(
	Path:&std::path::Path,

	Entries:&[KeybindingEntry],
) -> Result<(), String> {
	let UserEntries:Vec<&KeybindingEntry> =
		Entries.iter().filter(|Entry| Entry.Source.is_none()).collect();

	let Body = serde_json::to_vec_pretty(&UserEntries)
		.map_err(|Error| format!("serialize: {}", Error))?;

	let Temp = Path.with_extension("json.tmp");

	tokio::fs::write(&Temp, &Body)
		.await
		.map_err(|Error| format!("write {}: {}", Temp.display(), Error))?;

	tokio::fs::rename(&Temp, Path)
		.await
		.map_err(|Error| format!("rename {}: {}", Path.display(), Error))?;

	Ok(())
}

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

		let Keybindings = &self.ApplicationState.Feature.Keybindings;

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
			.join(Common::Profile::Layout::KeybindingsFile);

		let DynamicKeybindingsPath = self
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
			.join(DynamicKeybindingsFile);

		// Hydrate persisted user-level entries into the in-memory state once
		// per process, so a later raw `keybinding:add`/`keybinding:remove` IPC
		// mutates the full set. The path-keyed marker stops a fresh start from
		// re-hydrating entries the user removed in this process.
		let DynamicKey = DynamicKeybindingsPath.to_string_lossy().to_string();

		let HydratedSet = HydratedDynamicFiles.get_or_init(|| {
			std::sync::Mutex::new(std::collections::HashSet::new())
		});

		let AlreadyHydrated = HydratedSet
			.lock()
			.map(|Set| Set.contains(&DynamicKey))
			.unwrap_or(false);

		let mut DynamicMalformed = false;

		if !AlreadyHydrated {
			match LoadDynamicKeybindings(&DynamicKeybindingsPath).await {
				Some(Persisted) => {
					let StateUserCommands:std::collections::HashSet<String> =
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

						Keybindings.AddKeybinding(
							Entry.CommandID,
							Entry.Keybinding,
							Entry.When,
						);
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

		let Stamp = ResolvedKeybindingStamp {
			Revision:Keybindings.GetRevision(),

			Modified,

			Length,
		};

		if let Some(Cached) = Keybindings.GetResolvedCache(&Stamp) {
			return Ok(Cached);
		}

		let mut ResolvedKeybindings:BBTreeMap<String, KeybindingRule> =
			BBTreeMap::new();

		// 1. Collect default keybindings from extensions
		let Extensions:Vec<(
			String,

			crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO,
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

		let LiveUserCommands:std::collections::HashSet<String> =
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

							let _ = self.ApplicationHandle.emit(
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

						let _ = self.ApplicationHandle.emit(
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
		if Keybindings.GetRevision() == Stamp.Revision {
			Keybindings.SetResolvedCache(Stamp, Resolved.clone());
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
			if let Err(Error) = SaveDynamicKeybindings(
				&DynamicKeybindingsPath,
				&InMemoryEntries,
			)
			.await
			{
				dev_log!(
					"keybinding",
					"warn: [KeybindingProvider] failed to persist dynamic \
					 keybindings: {}",
					Error
				);
			}
		}

		Ok(Resolved)
	}

	/// Returns every keybinding rule in resolved form.
	///
	/// Reuses the same merge as `GetResolvedKeybinding` so the all-rules
	/// view (extension contributions, dynamic registrations and user
	/// `keybindings.json`) stays consistent with resolution.
	async fn GetAllKeybindings(&self) -> Result<Value, Error_Common::Enum> {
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
	) -> Result<(), Error_Common::Enum> {
		let Command = Rule
			.get("command")
			.or_else(|| Rule.get("CommandId"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let Key = Rule
			.get("key")
			.or_else(|| Rule.get("keybinding"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		if Command.is_empty() || Key.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Rule".to_string(),
				Reason:"A keybinding rule requires non-empty 'command' and \
				        'key' fields"
					.to_string(),
			});
		}

		let When = Rule.get("when").and_then(Value::as_str).map(str::to_string);

		self.ApplicationState
			.Feature
			.Keybindings
			.AddKeybinding(Command, Key, When);

		let DynamicKeybindingsPath = self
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
			.join(DynamicKeybindingsFile);

		let Entries =
			self.ApplicationState.Feature.Keybindings.GetAllKeybindings();

		if let Err(Error) =
			SaveDynamicKeybindings(&DynamicKeybindingsPath, &Entries).await
		{
			dev_log!(
				"keybinding",
				"warn: [KeybindingProvider] failed to persist dynamic \
				 keybindings: {}",
				Error
			);
		}

		Ok(())
	}

	/// Removes every dynamic keybinding rule bound to the rule's command.
	async fn RemoveKeybinding(
		&self,

		Rule:Value,
	) -> Result<(), Error_Common::Enum> {
		let Command = Rule
			.get("command")
			.or_else(|| Rule.get("CommandId"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		if Command.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Rule".to_string(),
				Reason:"A keybinding rule requires a non-empty 'command' \
				        field"
					.to_string(),
			});
		}

		self.ApplicationState.Feature.Keybindings.RemoveKeybinding(&Command);

		let DynamicKeybindingsPath = self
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
			.join(DynamicKeybindingsFile);

		let Entries =
			self.ApplicationState.Feature.Keybindings.GetAllKeybindings();

		if let Err(Error) =
			SaveDynamicKeybindings(&DynamicKeybindingsPath, &Entries).await
		{
			dev_log!(
				"keybinding",
				"warn: [KeybindingProvider] failed to persist dynamic \
				 keybindings: {}",
				Error
			);
		}

		Ok(())
	}

	/// Looks up the first resolved rule whose key matches `Key` and whose
	/// `when` clause matches `When` (when supplied).
	async fn LookupKeybinding(
		&self,

		Key:String,

		When:Option<String>,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let Resolved = self.GetResolvedKeybinding().await?;

		if let Some(Rules) = Resolved.as_array() {
			for Rule in Rules {
				let RuleKey = Rule.get("key").and_then(Value::as_str);

				if RuleKey != Some(Key.as_str()) {
					continue;
				}

				if let Some(ExpectedWhen) = When.as_deref() {
					let RuleWhen = Rule.get("when").and_then(Value::as_str);

					if RuleWhen != Some(ExpectedWhen) {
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
	) -> Result<Option<Value>, Error_Common::Enum> {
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
	) -> Result<bool, Error_Common::Enum> {
		let FolderCount =
			self.ApplicationState.Workspace.GetWorkSpaceFolders().len();

		let Context = json!({
			"openDocuments": self.ApplicationState.Feature.Documents.Count(),
			"terminals": self.ApplicationState.Feature.Terminals.Count(),
			"workspaceFolderCount": FolderCount,
			"workspaceTrusted": self.ApplicationState.Workspace.GetTrustStatus(),
		});

		Ok(deserialize::EvaluateClause(Some(When.as_str()), &Context))
	}
}
