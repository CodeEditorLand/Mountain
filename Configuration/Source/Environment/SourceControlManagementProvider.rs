//! # Mountain::Environment::SourceControlManagementProvider
//!
//! ## What this is
//!
//! `SourceControlManagement::Provider::Trait` for `MountainEnvironment`:
//! `CreateSourceControl` honours a caller-supplied handle (else allocates one),
//! stores the provider and an empty group map and emits `SCMProviderAdded`;
//! `UpdateSourceControl` patches count/input box/template/command and emits
//! `SCMProviderChanged`; `UpdateSourceControlGroup` upserts and emits
//! `SCMGroupChanged`; `RegisterInputBox` attaches and emits;
//! `DisposeSourceControl` removes and emits `SCMProviderRemoved`.
//!
//! ## What it refuses
//!
//! - Unparseable DTOs propagate; unknown provider handles warn and no-op; emit
//!   failures: `UserInterfaceInteraction`.

use CommonLibrary::{
	Error::Common,
	IPC::SkyEvent,
	SourceControlManagement,
	SourceControlManagement::{
		DTO::{Create, Group, GroupUpdate, InputBox, Provider, Update},
		Provider::Trait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;

use super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

// TODO: built-in Git provider (libgit2 or CLI), repository discovery +
// change detection, staging/unstaging/committing, branch management UI,
// remote ops (push/pull/fetch), merge-conflict UI, Git LFS + submodules,
// credential management, SCM extensions API, history/blame views, stash/pop,
// tag management, detached HEAD / bisect, rebase / cherry-pick, telemetry.
#[async_trait]
impl SourceControlManagement::Provider::Trait for MountainEnvironment {
	async fn CreateSourceControl(
		&self,

		ProviderDataValue:Value,
	) -> Result<u32, Common::Enum> {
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
			Handle,

			Identifier:ProviderData.ID.clone(),

			Label:ProviderData.Label,

			RootURI:Some(
				json!({ "external": ProviderData.RootURI.to_string() }),
			),

			CommitTemplate:None,

			Count:None,

			AcceptInputCommand:None,

			InputBox:None,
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
				Common::Enum::UserInterfaceInteraction {
					Reason:format!("Failed to emit scm event: {}", Error),
				}
			})?;

		Ok(Handle)
	}

	async fn DisposeSourceControl(
		&self,

		ProviderHandle:u32,
	) -> Result<(), Common::Enum> {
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
				Common::Enum::UserInterfaceInteraction {
					Reason:Error.to_string(),
				}
			})?;

		Ok(())
	}

	async fn UpdateSourceControl(
		&self,

		ProviderHandle:u32,

		UpdateDataValue:Value,
	) -> Result<(), Common::Enum> {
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
						match &mut Provider.InputBox {
							Some(input_box) => {
								input_box.Value = value;
							},

							None => {},
						}
					},

					None => {},
				}

				match UpdateData.InputBoxPlaceholder {
					Some(placeholder) => {
						match &mut Provider.InputBox {
							Some(input_box) => {
								input_box.Placeholder = Some(placeholder);
							},

							None => {},
						}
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
						Common::Enum::UserInterfaceInteraction {
							Reason:Error.to_string(),
						}
					})?;
			},

			None => {},
		}

		Ok(())
	}

	async fn UpdateSourceControlGroup(
		&self,

		ProviderHandle:u32,

		GroupDataValue:Value,
	) -> Result<(), Common::Enum> {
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
							ProviderHandle,
							Identifier:GroupData.GroupID.clone(),
							Label:GroupData.Label.clone(),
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
						json!({ "providerHandle": ProviderHandle, "group": GroupClone }),
					)
					.map_err(|Error| {
						Common::Enum::UserInterfaceInteraction {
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

	async fn RegisterInputBox(
		&self,

		ProviderHandle:u32,

		InputBoxDataValue:Value,
	) -> Result<(), Common::Enum> {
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
						Common::Enum::UserInterfaceInteraction {
							Reason:Error.to_string(),
						}
					})?;
			},

			None => {},
		}

		Ok(())
	}
}
