//! # LibraryMountain::Environment::SourceControlManagementProvider: `SourceControlManagement::Provider::Trait`
//!
//! ## Contract
//!
//! - `CreateSourceControl(<Data>) -> Result<u32, Error_Common::Enum>`: honours
//!   a caller-supplied `Handle` (else allocates one), stores the provider and
//!   an empty group map, emits `SCMProviderAdded`, and returns the handle.
//! - `UpdateSourceControl(<Handle>, <Data>)`: patches count, input-box value
//!   and placeholder (creating the input box when one does not exist yet),
//!   commit template and accept-input command, then emits `SCMProviderChanged`;
//!   refuses an unknown handle with `InvalidArgument`.
//! - `UpdateSourceControlGroup(<Handle>, <Data>)`: upserts the group, emits
//!   `SCMGroupChanged`, and warns for an unknown provider handle.
//! - `RegisterInputBox(<Handle>, <Data>)`: attaches the input box, emits
//!   `SCMProviderChanged` and refuses an unknown handle with `InvalidArgument`.
//! - `DisposeSourceControl(<Handle>)`: removes the provider and its groups and
//!   emits `SCMProviderRemoved`.
//! - `GetSourceControls()`: serializes every provider in
//!   `Markers.SourceControlManagementProviders`; `GetSourceControlGroups` and
//!   `GetSourceControlResources` read the provider's group/resource maps.
//! - `SetActiveProvider(<Handle>)`: rejects an unknown handle, stores the
//!   active provider in `Markers.ActiveSourceControlManagementProvider` and
//!   emits `SCMProviderChanged` with the provider and `active: true`.
//! - `RegisterQuickDiffProvider(<Handle>, <SideCar>)` /
//!   `GetQuickDiffProviders()` / `UnregisterQuickDiffProvider(<Handle>)`:
//!   store, list and remove `DTO::QuickDiff::QuickDiffProvider` records in
//!   `MainThread.Services.QuickDiffProviders` keyed by the handle string.
//! - `OnDidChangeSourceControlInputBox` /
//!   `OnDidChangeSourceControlResourceGroup`: record the listener handle in
//!   `SubscriptionProvider` under the matching `scm.*` channel.
//! - `OnInputBoxValueChange(<Handle>, <Value>)` (workbench callback helper):
//!   updates the provider's `InputBox.Value` and sends the
//!   `$onInputBoxValueChange` notification to `cocoon-main`; state machine
//!   `InputBoxIdle -> ValueChanged -> Notified`. A value equal to the stored
//!   `InputBox.Value` (the echo of an extension-written value) stays
//!   `InputBoxIdle` and is not re-notified. Input-box state writes never emit
//!   `SCMProviderChanged`: Sky's `SCMProviderChanged` consumer calls
//!   `ITextModel.setValue`, which would clear the SCM input's undo history on
//!   every keystroke.
//! - `StoreInputBoxValue(<Handle>, <Value>)` /
//!   `StoreInputBoxPlaceholder(<Handle>, <Placeholder>)` /
//!   `StoreInputBoxEnablement(<Handle>, <Enabled>)` /
//!   `StoreInputBoxVisibility(<Handle>, <Visible>)`: persist
//!   extension-written input-box state on the provider without emitting
//!   `SCMProviderChanged`; the workbench widget is updated by Sky's
//!   `sky://scm/command` `setInputBoxValue` / `setInputBoxPlaceholder` /
//!   `setInputBoxEnablement` / `setInputBoxVisibility`. A missing input box is
//!   created with `Visible: true` and `Enabled: true` before the field write;
//!   unknown provider handles are logged and return `false`.
//! - `SetSelectedSourceControl(<Handle>)` (workbench callback helper):
//!   records `Handle` in `ActiveSourceControlManagementProvider` (or `0` when
//!   the workbench clears the selection), emits `SCMProviderChanged` through
//!   `SetActiveProvider` for a known handle, and sends
//!   `$setSelectedSourceControl` to `cocoon-main`; state machine
//!   `SelectedProvider -> Selected -> Notified`.
//! - `ExecuteResourceCommand(<Handle>, <GroupHandle>, <ResourceHandle>,
//!   <PreserveFocus>)` (workbench callback helper): sends the
//!   `$executeResourceCommand` request to `cocoon-main` and returns the
//!   extension host's command result (`Requested -> Dispatched -> Replied`).
//! - Refuses unparseable DTOs by propagating the serde error; emit failures map
//!   to `UserInterfaceInteraction` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `UpdateSourceControl` and `RegisterInputBox` refuse an unknown handle with
//!   `InvalidArgument`; `UpdateSourceControlGroup` still logs a warning and
//!   returns `Ok(())` for an absent provider.
//! - `UpdateSourceControl` and the `StoreInputBox*` helpers create an input box
//!   with `Visible: true` and `Enabled: true` when a value, placeholder,
//!   enablement or visibility arrives before `RegisterInputBox`; other fields
//!   stay absent until the extension registers the box.
//! - `DisposeSourceControl` emits `SCMProviderRemoved` even for an unknown
//!   handle.
//! - `UnregisterQuickDiffProvider` is idempotent: an absent handle is a no-op.
//! - Quick-diff providers are stored with scheme `"file"` and no label; the
//!   trait method has no label parameter.
//! - Subscriptions only record listener handles in the reserved
//!   `SubscriptionProvider` registry (bookkeeping only, no delivery); event
//!   delivery uses the existing `sky://` channels and extension-host proxies.
//! - The callback helpers do not reject unknown provider/group/resource
//!   handles: the ext host answers `undefined` for an unknown source control
//!   or group, and `SetSelectedSourceControl` logs an unknown handle but still
//!   notifies the ext host so a lagging Mountain mirror cannot desync it.

use std::sync::{Arc, atomic::Ordering as AtomicOrdering};

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::Provider::Trait as _,
	IPC::SkyEvent,
	SourceControlManagement,
	SourceControlManagement::{
		DTO::{
			Create,
			Group,
			GroupUpdate,
			InputBox,
			Provider,
			QuickDiff,
			Resource,
			Update,
		},
		Provider::Trait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;

use super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

// The provider surface above is the full vscode.scm API; the git operations
// live in the bundled git extension over `git:*` and the SCM Tauri commands
// (status, changed files, branches, tags, stashes, blame, submodules, LFS
// files, conflicts, history, stage, commit/push/pull/fetch/stash, repository
// discovery). Still pending: merge-conflict resolution UI.
#[async_trait]
impl SourceControlManagement::Provider::Trait for MountainEnvironment {
	/// Creates a source-control provider and returns its handle.
	///
	/// # Errors
	///
	/// Propagates DTO deserialisation errors and returns
	/// `UserInterfaceInteraction` when the `SCMProviderAdded` event cannot be
	/// emitted.
	async fn CreateSourceControl(
		&self,

		ProviderDataValue:Value,
	) -> Result<u32, Error_Common::Enum> {
		let ProviderData:Create::Struct =
			serde_json::from_value(ProviderDataValue)?;

		// Honor caller-supplied handle when present so the marker maps
		// (`SourceControlManagementProviders` /
		// `SourceControlManagementGroups`) key under the SAME
		// identifier Cocoon's `SCMNamespace.ts` uses for subsequent
		// `register_scm_resource_group` and `update_scm_group`
		// notifications. Without this, `UpdateSourceControlGroup` looks up
		// Cocoon's handle in a map keyed by a Mountain-allocated handle,
		// the entry isn't there, and every group update warns
		// "Received group update for unknown provider handle: <H>" while
		// the SCM viewlet stays empty.
		let Handle = ProviderData.Handle.unwrap_or_else(|| {
			self.ApplicationState.GetNextSourceControlManagementProviderHandle()
		});

		dev_log!(
			"extensions",
			"[SourceControlManagementProvider] Creating new SCM provider with \
			 handle {}",
			Handle
		);

		let ProviderState = Provider::Struct {
			AcceptInputCommand:None,

			CommitTemplate:None,

			Count:None,

			Handle,

			Identifier:ProviderData.ID.clone(),

			InputBox:None,

			Label:ProviderData.Label,

			RootURI:Some(
				json!({ "external": ProviderData.RootURI.to_string() }),
			),
		};

		let _ = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.insert(u64::from(Handle), ProviderState.clone());

		let _ = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementGroups
			.insert(u64::from(Handle), Default::default());

		self.ApplicationHandle
			.emit(SkyEvent::Enum::SCMProviderAdded.AsStr(), ProviderState)
			.map_err(|Error| {
				Error_Common::Enum::UserInterfaceInteraction {
					Reason:format!("Failed to emit scm event: {}", Error),
				}
			})?;

		Ok(Handle)
	}

	/// Removes a source-control provider and its groups.
	///
	/// # Errors
	///
	/// Returns `UserInterfaceInteraction` when the `SCMProviderRemoved` event
	/// cannot be emitted.
	async fn DisposeSourceControl(
		&self,

		ProviderHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"extensions",
			"[SourceControlManagementProvider] Disposing SCM provider with \
			 handle {}",
			ProviderHandle
		);

		self.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.remove(&u64::from(ProviderHandle));

		self.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementGroups
			.remove(&u64::from(ProviderHandle));

		self.ApplicationHandle
			.emit(SkyEvent::Enum::SCMProviderRemoved.AsStr(), ProviderHandle)
			.map_err(|Error| {
				Error_Common::Enum::UserInterfaceInteraction {
					Reason:Error.to_string(),
				}
			})?;

		Ok(())
	}

	/// Patches a provider's count, input box, commit template and
	/// accept-input command.
	///
	/// # Errors
	///
	/// Propagates DTO deserialisation errors and returns
	/// `UserInterfaceInteraction` when the `SCMProviderChanged` event cannot be
	/// emitted; returns `InvalidArgument` for an unknown provider handle.
	async fn UpdateSourceControl(
		&self,

		ProviderHandle:u32,

		UpdateDataValue:Value,
	) -> Result<(), Error_Common::Enum> {
		let UpdateData:Update::Struct =
			serde_json::from_value(UpdateDataValue)?;

		dev_log!(
			"extensions",
			"[SourceControlManagementProvider] Updating provider {}",
			ProviderHandle
		);

		let ProviderClone = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.update(&u64::from(ProviderHandle), |_, Provider| {
				match UpdateData.Count {
					Some(count) => {
						Provider.Count = Some(count);
					},

					None => {},
				}

				match UpdateData.InputBoxValue {
					Some(value) => {
						let input_box = Provider.InputBox.get_or_insert_with(|| {
							InputBox::Struct {
								Enabled:true,
								Placeholder:None,
								Value:String::new(),
								Visible:true,
							}
						});

						input_box.Value = value;
					},

					None => {},
				}

				match UpdateData.InputBoxPlaceholder {
					Some(placeholder) => {
						let input_box = Provider.InputBox.get_or_insert_with(|| {
							InputBox::Struct {
								Enabled:true,
								Placeholder:None,
								Value:String::new(),
								Visible:true,
							}
						});

						input_box.Placeholder = Some(placeholder);
					},

					None => {},
				}

				match UpdateData.CommitTemplate {
					Some(template) => {
						Provider.CommitTemplate = Some(template);
					},

					None => {},
				}

				match UpdateData.AcceptInputCommand {
					Some(cmd) => {
						Provider.AcceptInputCommand = Some(cmd);
					},

					None => {},
				}

				Provider.clone()
			});

		match ProviderClone {
			Some(ProviderClone) => {
				self.ApplicationHandle
					.emit(
						SkyEvent::Enum::SCMProviderChanged.AsStr(),
						json!({
							"handle": ProviderHandle,
							"provider": ProviderClone
						}),
					)
					.map_err(|Error| {
						Error_Common::Enum::UserInterfaceInteraction {
							Reason:Error.to_string(),
						}
					})?;
			},

			None => {
				return Err(Error_Common::Enum::InvalidArgument {
					ArgumentName:"ProviderHandle".into(),

					Reason:format!(
						"Unknown source control provider handle: {}",
						ProviderHandle
					),
				});
			},
		}

		Ok(())
	}

	/// Upserts a resource group for a provider.
	///
	/// # Errors
	///
	/// Propagates DTO deserialisation errors and returns
	/// `UserInterfaceInteraction` when the `SCMGroupChanged` event cannot be
	/// emitted.
	async fn UpdateSourceControlGroup(
		&self,

		ProviderHandle:u32,

		GroupDataValue:Value,
	) -> Result<(), Error_Common::Enum> {
		let GroupData:GroupUpdate::Struct =
			serde_json::from_value(GroupDataValue)?;

		dev_log!(
			"extensions",
			"[SourceControlManagementProvider] Updating group '{}' for \
			 provider {}",
			GroupData.GroupID,
			ProviderHandle
		);

		let GroupClone = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementGroups
			.update(&u64::from(ProviderHandle), |_, ProviderGroups| {
				let Group = ProviderGroups
					.entry(GroupData.GroupID.clone())
					.or_insert_with(|| {
						Group::Struct {
							Identifier:GroupData.GroupID.clone(),
							Label:GroupData.Label.clone(),
							ProviderHandle,
						}
					});

				Group.Label = GroupData.Label;

				Group.clone()
			});

		match GroupClone {
			Some(GroupClone) => {
				self.ApplicationHandle
					.emit(
						SkyEvent::Enum::SCMGroupChanged.AsStr(),
						json!({ "group": GroupClone, "providerHandle": ProviderHandle }),
					)
					.map_err(|Error| {
						Error_Common::Enum::UserInterfaceInteraction {
							Reason:Error.to_string(),
						}
					})?;
			},

			None => {
				dev_log!(
					"extensions",
					"warn: [SourceControlManagementProvider] Received group \
					 update for unknown provider handle: {}",
					ProviderHandle
				);
			},
		}

		Ok(())
	}

	/// Attaches an input box to a provider.
	///
	/// # Errors
	///
	/// Propagates DTO deserialisation errors and returns
	/// `UserInterfaceInteraction` when the `SCMProviderChanged` event cannot be
	/// emitted; returns `InvalidArgument` for an unknown provider handle.
	async fn RegisterInputBox(
		&self,

		ProviderHandle:u32,

		InputBoxDataValue:Value,
	) -> Result<(), Error_Common::Enum> {
		let InputBoxData:InputBox::Struct =
			serde_json::from_value(InputBoxDataValue)?;

		dev_log!(
			"extensions",
			"[SourceControlManagementProvider] Registering input box for \
			 provider {}",
			ProviderHandle
		);

		let ProviderClone = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.update(&u64::from(ProviderHandle), |_, Provider| {
				Provider.InputBox = Some(InputBoxData);

				Provider.clone()
			});

		match ProviderClone {
			Some(ProviderClone) => {
				self.ApplicationHandle
					.emit(
						SkyEvent::Enum::SCMProviderChanged.AsStr(),
						json!({
							"handle": ProviderHandle,
							"provider": ProviderClone
						}),
					)
					.map_err(|Error| {
						Error_Common::Enum::UserInterfaceInteraction {
							Reason:Error.to_string(),
						}
					})?;
			},

			None => {
				return Err(Error_Common::Enum::InvalidArgument {
					ArgumentName:"ProviderHandle".into(),

					Reason:format!(
						"Unknown source control provider handle: {}",
						ProviderHandle
					),
				});
			},
		}

		Ok(())
	}

	/// Returns every registered source-control provider as JSON.
	async fn GetSourceControls(&self) -> Result<Vec<Value>, Error_Common::Enum> {
		let Providers:Vec<Provider::Struct> = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.range_cloned::<u64, _>(..)
			.map(|(_, Provider)| Provider)
			.collect();

		Providers
			.into_iter()
			.map(serde_json::to_value)
			.collect::<Result<Vec<Value>, _>>()
			.map_err(Error_Common::Enum::from)
	}

	/// Marks `ProviderHandle` as the active source-control provider.
	async fn SetActiveProvider(
		&self,

		ProviderHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		let Provider = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.read(&u64::from(ProviderHandle), |_, Provider| Provider.clone())
			.ok_or_else(|| Error_Common::Enum::InvalidArgument {
				ArgumentName:"ProviderHandle".into(),

				Reason:format!(
					"Unknown source control provider handle: {}",
					ProviderHandle
				),
			})?;

		self.ApplicationState
			.Feature
			.Markers
			.ActiveSourceControlManagementProvider
			.store(ProviderHandle, AtomicOrdering::Relaxed);

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::SCMProviderChanged.AsStr(),
				json!({
					"active": true,
					"handle": ProviderHandle,
					"provider": Provider,
				}),
			)
			.map_err(|Error| Error_Common::Enum::UserInterfaceInteraction {
				Reason:Error.to_string(),
			})
	}

	/// Registers a quick-diff provider for `ProviderHandle`.
	async fn RegisterQuickDiffProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		let QuickDiffProvider = QuickDiff::QuickDiffProvider {
			Handle:ProviderHandle,

			Label:None,

			Scheme:"file".to_string(),

			SideCarIdentifier,
		};

		let Entry = serde_json::to_value(&QuickDiffProvider)?;

		let _ = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.QuickDiffProviders
			.Insert(ProviderHandle.to_string(), Entry);

		Ok(())
	}

	/// Returns every registered quick-diff provider ordered by handle.
	async fn GetQuickDiffProviders(
		&self,
	) -> Result<Vec<QuickDiff::QuickDiffProvider>, Error_Common::Enum> {
		let Entries = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.QuickDiffProviders
			.Values();

		let mut Providers = Vec::with_capacity(Entries.len());

		for Entry in Entries {
			Providers.push(serde_json::from_value::<QuickDiff::QuickDiffProvider>(
				Entry,
			)?);
		}

		Providers.sort_by_key(|Provider| Provider.Handle);

		Ok(Providers)
	}

	/// Removes the quick-diff provider for `ProviderHandle`.
	async fn UnregisterQuickDiffProvider(
		&self,

		ProviderHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		let _ = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.QuickDiffProviders
			.Remove(&ProviderHandle.to_string());

		Ok(())
	}

	/// Returns the resource groups registered for `ProviderHandle`.
	async fn GetSourceControlGroups(
		&self,

		ProviderHandle:u32,
	) -> Result<Vec<Group::Struct>, Error_Common::Enum> {
		let Groups = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementGroups
			.read(&u64::from(ProviderHandle), |_, Groups| {
				Groups.values().cloned().collect::<Vec<Group::Struct>>()
			})
			.unwrap_or_default();

		Ok(Groups)
	}

	/// Returns the resources in `GroupIdentifier` for `ProviderHandle`.
	async fn GetSourceControlResources(
		&self,

		ProviderHandle:u32,

		GroupIdentifier:String,
	) -> Result<Vec<Resource::Struct>, Error_Common::Enum> {
		let Resources = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementResources
			.read(&u64::from(ProviderHandle), |_, Resources| {
				Resources
					.get(&GroupIdentifier)
					.cloned()
					.unwrap_or_default()
			})
			.unwrap_or_default();

		Ok(Resources)
	}

	/// Subscribes `ListenerHandle` to input-box changes.
	async fn OnDidChangeSourceControlInputBox(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"scm.onDidChangeSourceControlInputBox",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes `ListenerHandle` to resource-group changes.
	async fn OnDidChangeSourceControlResourceGroup(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"scm.onDidChangeSourceControlResourceGroup",
			ListenerHandle,
		);

		Ok(())
	}
}

/// Stores a provider's input-box value without emitting a provider-change
/// event.
///
/// Returns `None` when the provider is unknown, or `Some(previous)` with the
/// value that was stored before the update (itself `None` when the provider
/// had no input box yet).
fn UpdateInputBoxValue(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Value:String,
) -> Option<Option<String>> {
	let Known = Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementProviders
		.read(&u64::from(ProviderHandle), |_, Provider| Provider.Handle)
		.is_some();

	if !Known {
		dev_log!(
			"extensions",
			"warn: [SourceControlManagementProvider] Input box value change for \
			 unknown provider handle: {}",
			ProviderHandle
		);

		return None;
	}

	let Previous = Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementProviders
		.read(&u64::from(ProviderHandle), |_, Provider| {
			Provider
				.InputBox
				.as_ref()
				.map(|InputBox| InputBox.Value.clone())
		})
		.flatten();

	let _ = Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementProviders
		.update(&u64::from(ProviderHandle), |_, Provider| {
			let input_box = Provider.InputBox.get_or_insert_with(|| {
				InputBox::Struct {
					Enabled:true,
					Placeholder:None,
					Value:String::new(),
					Visible:true,
				}
			});

			input_box.Value = Value;
		});

	Some(Previous)
}

/// Stores an extension-written input-box value on the provider without
/// emitting `SCMProviderChanged` (the input-box widget is updated by Sky's
/// `sky://scm/command` `setInputBoxValue` instead).
pub(crate) fn StoreInputBoxValue(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Value:String,
) -> bool {
	UpdateInputBoxValue(Environment, ProviderHandle, Value).is_some()
}

/// Stores an extension-written input-box placeholder on the provider without
/// emitting `SCMProviderChanged`.
pub(crate) fn StoreInputBoxPlaceholder(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Placeholder:String,
) -> bool {
	let Updated = Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementProviders
		.update(&u64::from(ProviderHandle), |_, Provider| {
			let input_box = Provider.InputBox.get_or_insert_with(|| {
				InputBox::Struct {
					Enabled:true,
					Placeholder:None,
					Value:String::new(),
					Visible:true,
				}
			});

			input_box.Placeholder = Some(Placeholder);

			Provider.clone()
		});

	if Updated.is_none() {
		dev_log!(
			"extensions",
			"warn: [SourceControlManagementProvider] Input box placeholder \
			 update for unknown provider handle: {}",
			ProviderHandle
		);
	}

	Updated.is_some()
}

/// Stores an extension-written input-box enablement flag on the provider
/// without emitting `SCMProviderChanged` (the workbench widget is updated by
/// Sky's `sky://scm/command` `setInputBoxEnablement` instead).
pub(crate) fn StoreInputBoxEnablement(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Enabled:bool,
) -> bool {
	let Updated = Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementProviders
		.update(&u64::from(ProviderHandle), |_, Provider| {
			let input_box = Provider.InputBox.get_or_insert_with(|| {
				InputBox::Struct {
					Enabled:true,
					Placeholder:None,
					Value:String::new(),
					Visible:true,
				}
			});

			input_box.Enabled = Enabled;

			Provider.clone()
		});

	if Updated.is_none() {
		dev_log!(
			"extensions",
			"warn: [SourceControlManagementProvider] Input box enablement \
			 update for unknown provider handle: {}",
			ProviderHandle
		);
	}

	Updated.is_some()
}

/// Stores an extension-written input-box visibility flag on the provider
/// without emitting `SCMProviderChanged` (the workbench widget is updated by
/// Sky's `sky://scm/command` `setInputBoxVisibility` instead).
pub(crate) fn StoreInputBoxVisibility(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Visible:bool,
) -> bool {
	let Updated = Environment
		.ApplicationState
		.Feature
		.Markers
		.SourceControlManagementProviders
		.update(&u64::from(ProviderHandle), |_, Provider| {
			let input_box = Provider.InputBox.get_or_insert_with(|| {
				InputBox::Struct {
					Enabled:true,
					Placeholder:None,
					Value:String::new(),
					Visible:true,
				}
			});

			input_box.Visible = Visible;

			Provider.clone()
		});

	if Updated.is_none() {
		dev_log!(
			"extensions",
			"warn: [SourceControlManagementProvider] Input box visibility \
			 update for unknown provider handle: {}",
			ProviderHandle
		);
	}

	Updated.is_some()
}

/// Updates the provider's stored input-box value and notifies the extension
/// host that the workbench input box changed.
///
/// State machine: `InputBoxIdle` (no matching provider / unchanged value) ->
/// `ValueChanged` (the provider's `InputBox.Value` is updated, creating the
/// input box when the extension has not registered one yet) -> `Notified`
/// (`$onInputBoxValueChange` is sent to `cocoon-main`).
///
/// # Errors
///
/// Returns the IPC error when the `$onInputBoxValueChange` notification cannot
/// be sent to the extension host.
pub(crate) async fn OnInputBoxValueChange(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	Value:String,
) -> Result<Value, Error_Common::Enum> {
	let Previous = UpdateInputBoxValue(
		Environment,
		ProviderHandle,
		Value.clone(),
	);

	let Changed = match &Previous {
		Some(PreviousValue) => PreviousValue.as_deref() != Some(Value.as_str()),

		None => true,
	};

	// `ValueChanged -> Notified`: deliver the workbench input-box value to the
	// ext host so `SourceControlInputBox.value` and `onDidChange` stay live.
	// An unchanged value (for example the echo of an extension-written value
	// that `$scm:setInputBoxValue` already stored) stays in `InputBoxIdle`.
	if Changed {
		let Provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

		Provider
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),

				"$onInputBoxValueChange".to_string(),

				json!([ProviderHandle, Value.clone()]),
			)
			.await?;
	}

	Ok(json!({
		"handle": ProviderHandle,
		"notified": Changed,
		"phase": if Changed { "Notified" } else { "InputBoxIdle" },
		"value": Value,
	}))
}

/// Records the workbench-selected source-control repository and notifies the
/// extension host.
///
/// State machine: `SelectedProvider` (the workbench reports the focused
/// repository handle, or `None` when the selection is cleared) -> `Selected`
/// (stored in `ActiveSourceControlManagementProvider`; a known handle also
/// emits `SCMProviderChanged` through `SetActiveProvider`) -> `Notified`
/// (`$setSelectedSourceControl` is sent to `cocoon-main`).
///
/// # Errors
///
/// Returns the IPC error when the `$setSelectedSourceControl` notification
/// cannot be sent to the extension host. An unknown provider handle is logged
/// and still notified so a stale Mountain mirror cannot desync the ext host.
pub(crate) async fn SetSelectedSourceControl(
	Environment:&MountainEnvironment,

	ProviderHandle:Option<u32>,
) -> Result<Value, Error_Common::Enum> {
	match ProviderHandle {
		Some(Handle) => {
			match Environment.SetActiveProvider(Handle).await {
				Ok(()) => {},

				Err(Error) => {
					dev_log!(
						"extensions",
						"warn: [SourceControlManagementProvider] Selected \
						 unknown provider handle {}: {:?}",
						Handle,
						Error
					);
				},
			}
		},

		None => {
			Environment
				.ApplicationState
				.Feature
				.Markers
				.ActiveSourceControlManagementProvider
				.store(0, AtomicOrdering::Relaxed);
		},
	}

	let Provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	Provider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),

			"$setSelectedSourceControl".to_string(),

			json!([ProviderHandle]),
		)
		.await?;

	Ok(json!({
		"phase": "Notified",
		"selected": ProviderHandle,
	}))
}

/// Dispatches a workbench resource-command execution to the extension host and
/// returns the command's result.
///
/// State machine: `Requested` (the workbench resource was opened) ->
/// `Dispatched` (`$executeResourceCommand` was sent to `cocoon-main`) ->
/// `Replied` (the ext host's command result is returned to the caller).
///
/// # Errors
///
/// Returns the IPC error when the `$executeResourceCommand` request fails or
/// times out.
pub(crate) async fn ExecuteResourceCommand(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	GroupHandle:u32,

	ResourceHandle:u32,

	PreserveFocus:bool,
) -> Result<Value, Error_Common::Enum> {
	let Provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	let Reply = Provider
		.SendRequestToSideCar(
			"cocoon-main".to_string(),

			"$executeResourceCommand".to_string(),

			json!([
				ProviderHandle,
				GroupHandle,
				ResourceHandle,
				PreserveFocus
			]),

			30_000,
		)
		.await?;

	Ok(Reply)
}
