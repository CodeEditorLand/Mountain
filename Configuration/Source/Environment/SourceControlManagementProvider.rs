//! # LibraryMountain::Environment::SourceControlManagementProvider: `SourceControlManagement::Provider::Trait`
//!
//! ## Contract
//!
//! - `CreateSourceControl(<Data>) -> Result<u32, Error_Common::Enum>`: honours
//!   a caller-supplied `Handle` (else allocates one), stores the provider and
//!   an empty group map, emits `SCMProviderAdded`, and returns the handle.
//! - `UpdateSourceControl(<Handle>, <Data>)`: patches count, input-box value
//!   and placeholder (only when an input box exists), commit template and
//!   accept-input command, then emits `SCMProviderChanged` if the provider
//!   exists.
//! - `UpdateSourceControlGroup(<Handle>, <Data>)`: upserts the group, emits
//!   `SCMGroupChanged`, and warns for an unknown provider handle.
//! - `RegisterInputBox(<Handle>, <Data>)`: attaches the input box and emits
//!   `SCMProviderChanged` if the provider exists.
//! - `DisposeSourceControl(<Handle>)`: removes the provider and its groups and
//!   emits `SCMProviderRemoved`.
//! - Refuses unparseable DTOs by propagating the serde error; emit failures map
//!   to `UserInterfaceInteraction` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `UpdateSourceControl` and `RegisterInputBox` silently no-op for an unknown
//!   handle; only `UpdateSourceControlGroup` logs a warning.
//! - `UpdateSourceControl` ignores input-box value/placeholder updates when no
//!   input box has been registered.
//! - `DisposeSourceControl` emits `SCMProviderRemoved` even for an unknown
//!   handle.

use Common::{
	Error::Common as Error_Common,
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
	/// emitted.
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
						Error_Common::Enum::UserInterfaceInteraction {
							Reason:Error.to_string(),
						}
					})?;
			},

			None => {},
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
	/// emitted.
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

			None => {},
		}

		Ok(())
	}
}
