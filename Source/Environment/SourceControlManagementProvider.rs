//! # SourceControlManagementProvider (Environment)
//!
//! Implements the `SourceControlManagementProvider` trait for the
//! `MountainEnvironment`.
//!
//! ## SCM provider architecture
//!
//! Each SCM provider maintains:
//! - **Handle** - unique `u32` identifier; callers may supply their own so the
//!   same handle key used in `ScmNamespace.ts` maps correctly on both sides of
//!   the IPC boundary.
//! - **Label** - user-friendly name (e.g., "Git")
//! - **Root URI** - URI of the repository root
//! - **Groups** - resource groups organizing changed resources
//! - **Input box** - user input widget (e.g., commit messages)
//! - **Count** - badge count for changed items
//!
//! ## Resource groups
//!
//! Groups organize resources by their state:
//! - **Changes** - modified files ready to commit
//! - **Untracked** - new files not yet tracked
//! - **Staged** - files staged for commit
//! - **Merge changes** - files with merge conflicts
//! - **Conflict unresolved** - unresolved conflict markers
//!
//! ## SCM lifecycle
//!
//! 1. **CreateSourceControl** - register provider, emit `SCMProviderAdded`
//! 2. **UpdateSourceControl** - update badge/input-box, emit
//!    `SCMProviderChanged`
//! 3. **UpdateSourceControlGroup** - upsert group entry, emit `SCMGroupChanged`
//! 4. **RegisterInputBox** - attach input-box DTO to provider
//! 5. **DisposeSourceControl** - remove provider + groups, emit
//!    `SCMProviderRemoved`
//!
//! ## Git integration patterns
//!
//! Typical Git provider workflow:
//! - Detect `.git` directory, run `git status` to populate groups
//! - Run `git diff` for file diffs; use input box for commit messages
//! - Show badge count for changed files
//! - Provide commands: Stage, Unstage, Commit, Push, Pull, Discard
//!
//! ## VS Code reference
//!
//! - `vs/workbench/services/scm/common/scmService.ts`
//! - `vs/platform/scm/common/scm.ts`
//! - `vs/sourcecontrol/git/common/git.ts`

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
		// identifier Cocoon's `ScmNamespace.ts` uses for subsequent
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

		self.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.lock()
			.insert(Handle, ProviderState.clone());

		self.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementGroups
			.lock()
			.insert(Handle, Default::default());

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
			.lock()
			.remove(&ProviderHandle);

		self.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementGroups
			.lock()
			.remove(&ProviderHandle);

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

		let mut ProvidersGuard = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.lock();

		match ProvidersGuard.get_mut(&ProviderHandle) {
			Some(Provider) => {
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

				let ProviderClone = Provider.clone();

				// Release lock before emitting
				drop(ProvidersGuard);

				self.ApplicationHandle
					.emit(
						SkyEvent::Enum::SCMProviderChanged.AsStr(),
						json!({ "handle": ProviderHandle, "provider": ProviderClone }),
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

		let mut GroupsGuard = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementGroups
			.lock();

		match GroupsGuard.get_mut(&ProviderHandle) {
			Some(ProviderGroups) => {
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

				let GroupClone = Group.clone();

				// Release lock before emitting
				drop(GroupsGuard);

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

		let mut ProvidersGuard = self
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.lock();

		match ProvidersGuard.get_mut(&ProviderHandle) {
			Some(Provider) => {
				Provider.InputBox = Some(InputBoxData);

				let ProviderClone = Provider.clone();

				// Release lock before emitting
				drop(ProvidersGuard);

				self.ApplicationHandle
					.emit(
						SkyEvent::Enum::SCMProviderChanged.AsStr(),
						json!({ "handle": ProviderHandle, "provider": ProviderClone }),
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
