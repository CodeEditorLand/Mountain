//! # LibraryMountain::Environment::Transport::SourceControlManagementProvider: `SourceControlManagement::Provider::Trait`
//!
//! ## Contract
//!
//! - `CreateSourceControl(<Data>) -> Result<u32, Error_Common::Enum>`: honours
//!   a caller-supplied `Handle` (else allocates one), stores the provider
//!   (including optional `ParentHandle`, `IconPath` and `InputBoxDocumentURI`
//!   from the `DTO::Create` wire shape), stores an empty group map, emits
//!   `SCMProviderAdded`, and returns the handle.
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
//!   `StoreInputBoxVisibility(<Handle>, <Visible>)`: persist extension-written
//!   input-box state on the provider without emitting `SCMProviderChanged`; the
//!   workbench widget is updated by Sky's `sky://scm/command`
//!   `setInputBoxValue` / `setInputBoxPlaceholder` / `setInputBoxEnablement` /
//!   `setInputBoxVisibility`. A missing input box is created with `Visible:
//!   true` and `Enabled: true` before the field write; unknown provider handles
//!   are logged and return `false`.
//! - `SetSelectedSourceControl(<Handle>)` (workbench callback helper): records
//!   `Handle` in `ActiveSourceControlManagementProvider` (or `0` when the
//!   workbench clears the selection), emits `SCMProviderChanged` through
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
//!   handles: the ext host answers `undefined` for an unknown source control or
//!   group, and `SetSelectedSourceControl` logs an unknown handle but still
//!   notifies the ext host so a lagging Mountain mirror cannot desync it.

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
		let Handle = match ProviderData.Handle {
			Some(Handle) => Handle,

			None => {
				#[cfg(not(feature = "ReactorDiagnostics"))]
				{
					self.ApplicationState
						.GetNextSourceControlManagementProviderHandle()
				}

				#[cfg(feature = "ReactorDiagnostics")]
				{
					self.ApplicationState
						.GetNextSourceControlManagementProviderHandle()
						.await
				}
			},
		};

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

			IconPath:ProviderData.IconPath,

			Identifier:ProviderData.ID.clone(),

			InputBox:None,

			InputBoxDocumentURI:ProviderData.InputBoxDocumentURI,

			Label:ProviderData.Label,

			ParentHandle:ProviderData.ParentHandle,

			RootURI:Some(
				json!({ "external": ProviderData.RootURI.to_string() }),
			),
		};

		#[cfg(not(feature = "ReactorDiagnostics"))]
		{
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
		}

		#[cfg(feature = "ReactorDiagnostics")]
		{
			let Markers = &self.ApplicationState.Feature.Markers.Handle;

			Markers
				.InsertProvider(u64::from(Handle), ProviderState.clone())
				.await;

			Markers.InsertGroups(u64::from(Handle), Default::default()).await;
		}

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

		#[cfg(not(feature = "ReactorDiagnostics"))]
		{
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
		}

		#[cfg(feature = "ReactorDiagnostics")]
		{
			let Markers = &self.ApplicationState.Feature.Markers.Handle;

			Markers.RemoveProvider(u64::from(ProviderHandle)).await;

			Markers.RemoveGroups(u64::from(ProviderHandle)).await;
		}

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

		let ApplyUpdate = |Provider:&mut Provider::Struct| {
			match UpdateData.Count {
				Some(count) => {
					Provider.Count = Some(count);
				},

				None => {},
			}

			match UpdateData.InputBoxValue {
				Some(value) => {
					Provider
						.InputBox
						.get_or_insert_with(|| {
							InputBox::Struct {
								Enabled:true,
								Placeholder:None,
								Value:String::new(),
								Visible:true,
							}
						})
						.Value = value;
				},

				None => {},
			}

			match UpdateData.InputBoxPlaceholder {
				Some(placeholder) => {
					Provider
						.InputBox
						.get_or_insert_with(|| {
							InputBox::Struct {
								Enabled:true,
								Placeholder:None,
								Value:String::new(),
								Visible:true,
							}
						})
						.Placeholder = Some(placeholder);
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
		};

		#[cfg(not(feature = "ReactorDiagnostics"))]
		let ProviderClone = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.update(&u64::from(ProviderHandle), |_, Provider| {
				ApplyUpdate(Provider);

				Provider.clone()
			});

		#[cfg(feature = "ReactorDiagnostics")]
		let ProviderClone = self
			.ApplicationState
			.Feature
			.Markers
			.Handle
			.UpdateProvider(u64::from(ProviderHandle), ApplyUpdate)
			.await;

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

		#[cfg(not(feature = "ReactorDiagnostics"))]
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

		#[cfg(feature = "ReactorDiagnostics")]
		let GroupClone = self
			.ApplicationState
			.Feature
			.Markers
			.Handle
			.UpsertGroup(
				u64::from(ProviderHandle),
				GroupData.GroupID.clone(),
				GroupData.Label.clone(),
			)
			.await;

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

		#[cfg(not(feature = "ReactorDiagnostics"))]
		let ProviderClone = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.update(&u64::from(ProviderHandle), |_, Provider| {
				Provider.InputBox = Some(InputBoxData);

				Provider.clone()
			});

		#[cfg(feature = "ReactorDiagnostics")]
		let ProviderClone = self
			.ApplicationState
			.Feature
			.Markers
			.Handle
			.UpdateProvider(u64::from(ProviderHandle), |Provider| {
				Provider.InputBox = Some(InputBoxData);
			})
			.await;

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
	async fn GetSourceControls(
		&self,
	) -> Result<Vec<Value>, Error_Common::Enum> {
		{
			#[cfg(not(feature = "ReactorDiagnostics"))]
			let Eliminated:Vec<Provider::Struct> = self
				.ApplicationState
				.Feature
				.Markers
				.SourceControlManagementProviders
				.range_cloned::<u64, _>(..)
				.map(|(_, Provider)| Provider)
				.collect();

			#[cfg(feature = "ReactorDiagnostics")]
			let Eliminated:Vec<Provider::Struct> =
				self.ApplicationState.Feature.Markers.Handle.Providers(
					|Providers| {
						Providers
							.values()
							.map(|Provider| (**Provider).clone())
							.collect()
					},
				);

			Eliminated
		}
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
		#[cfg(not(feature = "ReactorDiagnostics"))]
		let ProviderOption = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.read(&u64::from(ProviderHandle), |_, Provider| Provider.clone());

		#[cfg(feature = "ReactorDiagnostics")]
		let ProviderOption = self
			.ApplicationState
			.Feature
			.Markers
			.Handle
			.ReadProvider(u64::from(ProviderHandle), |Provider| {
				Provider.clone()
			});

		let Provider = ProviderOption.ok_or_else(|| {
			Error_Common::Enum::InvalidArgument {
				ArgumentName:"ProviderHandle".into(),

				Reason:format!(
					"Unknown source control provider handle: {}",
					ProviderHandle
				),
			}
		})?;

		#[cfg(not(feature = "ReactorDiagnostics"))]
		self.ApplicationState
			.Feature
			.Markers
			.ActiveSourceControlManagementProvider
			.store(ProviderHandle, AtomicOrdering::Relaxed);

		#[cfg(feature = "ReactorDiagnostics")]
		self.ApplicationState
			.Feature
			.Markers
			.Handle
			.SetActiveProvider(ProviderHandle)
			.await;

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::SCMProviderChanged.AsStr(),
				json!({
					"active": true,
					"handle": ProviderHandle,
					"provider": Provider,
				}),
			)
			.map_err(|Error| {
				Error_Common::Enum::UserInterfaceInteraction {
					Reason:Error.to_string(),
				}
			})
	}

	/// Registers a quick-diff provider for `ProviderHandle`.
	async fn RegisterQuickDiffProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		let QuickDiffProvider = QuickDiff::QuickDiffProvider::Struct {
			Handle:ProviderHandle,

			Label:None,

			Scheme:"file".to_string(),

			SideCarIdentifier,
		};

		let _ = crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.QuickDiffProviders,
			Insert(
				ProviderHandle.to_string(),
				serde_json::to_value(&QuickDiffProvider)?,
			)
		);

		Ok(())
	}

	/// Returns every registered quick-diff provider ordered by handle.
	async fn GetQuickDiffProviders(
		&self,
	) -> Result<Vec<QuickDiff::QuickDiffProvider::Struct>, Error_Common::Enum>
	{
		let Entries = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.QuickDiffProviders
			.Values();

		let mut Providers = Vec::with_capacity(Entries.len());

		for Entry in Entries {
			Providers.push(serde_json::from_value::<
				QuickDiff::QuickDiffProvider::Struct,
			>(Entry)?);
		}

		Providers.sort_by_key(|Provider| Provider.Handle);

		Ok(Providers)
	}

	/// Removes the quick-diff provider for `ProviderHandle`.
	async fn UnregisterQuickDiffProvider(
		&self,

		ProviderHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		let _ = crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.QuickDiffProviders,
			Remove(&ProviderHandle.to_string())
		);

		Ok(())
	}

	/// Returns the resource groups registered for `ProviderHandle`.
	async fn GetSourceControlGroups(
		&self,

		ProviderHandle:u32,
	) -> Result<Vec<Group::Struct>, Error_Common::Enum> {
		#[cfg(not(feature = "ReactorDiagnostics"))]
		let Groups = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementGroups
			.read(&u64::from(ProviderHandle), |_, Groups| {
				Groups.values().cloned().collect::<Vec<Group::Struct>>()
			})
			.unwrap_or_default();

		#[cfg(feature = "ReactorDiagnostics")]
		let Groups = self
			.ApplicationState
			.Feature
			.Markers
			.Handle
			.ReadGroupMap(u64::from(ProviderHandle), |Groups| {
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
		#[cfg(not(feature = "ReactorDiagnostics"))]
		let Resources = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementResources
			.read(&u64::from(ProviderHandle), |_, Resources| {
				Resources.get(&GroupIdentifier).cloned().unwrap_or_default()
			})
			.unwrap_or_default();

		#[cfg(feature = "ReactorDiagnostics")]
		let Resources = self
			.ApplicationState
			.Feature
			.Markers
			.Handle
			.ReadResourceMap(u64::from(ProviderHandle), |Resources| {
				Resources.get(&GroupIdentifier).cloned().unwrap_or_default()
			})
			.unwrap_or_default();

		Ok(Resources)
	}

	/// Subscribes `ListenerHandle` to input-box changes.
	async fn OnDidChangeSourceControlInputBox(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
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
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"scm.onDidChangeSourceControlResourceGroup",

			ListenerHandle,
		);

		Ok(())
	}
}

/// UpdateInputBoxValue.
pub mod UpdateInputBoxValue;

/// StoreInputBoxValue.
pub mod StoreInputBoxValue;

/// StoreInputBoxPlaceholder.
pub mod StoreInputBoxPlaceholder;

/// StoreInputBoxEnablement.
pub mod StoreInputBoxEnablement;

/// StoreInputBoxVisibility.
pub mod StoreInputBoxVisibility;

/// OnInputBoxValueChange.
pub mod OnInputBoxValueChange;

/// SetSelectedSourceControl.
pub mod SetSelectedSourceControl;

/// ExecuteResourceCommand.
pub mod ExecuteResourceCommand;

use std::sync::{Arc, atomic::Ordering as AtomicOrdering};

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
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

use super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;
