//! # Mountain::IPC::WindServiceHandlers::Extensions::ExtensionsRouter
//!
//! ## What this is
//!
//! Extension command router: `extensions:{getAll,get,isActive,getInstalled,
//! scanSystemExtensions,scanUserExtensions,activate,install,uninstall,
//! getManifest,reinstall,updateMetadata,getUninstalled,query,getExtensions,
//! getRecommendations,search,getCoreTranslation,download,
//! getExtensionsControlManifest,resetPinnedStateForAllUserExtensions}` —
//! scan variants rewrite `type` (0 System, 1 User); gallery is offline.
//!
//! ## What it refuses
//!
//! - Any other command: fallback `None`; `extensions:download`: `"Marketplace
//!   download unavailable in offline mode"`; empty activate id: `null`.

use std::sync::Arc;

use serde_json::{Value, json};

use super::*;
use crate::{
	IPC::WindServiceHandlers::{
		Extension::{
			ExtensionGetManifest,
			ExtensionInstall,
			ExtensionUninstall,
		},
		Extensions::{
			ExtensionsGet::Fn as ExtensionsGet,
			ExtensionsGetAll::Fn as ExtensionsGetAll,
			ExtensionsGetInstalled::Fn as ExtensionsGetInstalled,
			ExtensionsIsActive::Fn as ExtensionsIsActive,
		},
		Utilities::JSONValueHelpers::ArgString,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Routes extensions commands. Returns Some(result) for handled commands,
/// None otherwise (caller falls through to next dispatch arm).
pub(crate) async fn route(
	ApplicationHandle:tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	Connective::Lookup! {
		Match: command,

		Rows: {
			Store::Vocabulary::IPC::Extensions_Get_All => Some(ExtensionsGetAll(RunTime.clone()).await),

			Store::Vocabulary::IPC::Extensions_Get => {
				Some(ExtensionsGet(RunTime.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Extensions_Is_Active => {
				Some(ExtensionsIsActive(RunTime.clone(), Arguments).await)
			},

			// `extensions:activate(extensionID)` - send `$activateByEvent`
			// to Cocoon so the extension host starts the extension.
			Store::Vocabulary::IPC::Extensions_Activate => {
				let ExtensionID = ArgString(&Arguments, 0);

				dev_log!("extensions", "extensions:activate id={}", ExtensionID);

				if ExtensionID.is_empty() {
					Some(Ok(Value::Null))
				} else if crate::ExtensionManagement::Enablement::IsDisabled(
					&RunTime.Environment,
					&ExtensionID,
				) {
					dev_log!(
						"extensions",

						"extensions:activate refused (disabled): {}",

						ExtensionID
					);

					Some(Ok(Value::Null))
				} else {
					let Notification = json!({
						"event": format!("onCustom:{}", ExtensionID),
						"extensionId": ExtensionID,
					});

					let _ = crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),

						"$activateByEvent".to_string(),

						Notification,
					)
					.await;

					Some(Ok(Value::Null))
				}
			},

			// `ExtensionManagementChannelClient.getInstalled` →
			// `extensions:getInstalled`. `ExtensionsGetInstalled` builds the
			// `ILocalExtension[]` wrapper; `ExtensionsGetAll` returns raw
			// manifests. Do NOT alias - payload shapes differ.
			Store::Vocabulary::IPC::Extensions_Get_Installed | Store::Vocabulary::IPC::Extensions_Scan_System_Extensions => {
				// Atom H1a: Arguments[0]=type, Arguments[1]=profileLocation URI,
				// Arguments[2]=productVersion, Arguments[3]=??? (VS Code canonical
				// is 3; shim appears to add a 4th). Dump to find out
				// what it contains on post-nav page reloads where the
				// sidebar renders 0 entries despite Mountain returning
				// 94.
				let ArgsSummary = Arguments
					.iter()
					.enumerate()
					.map(|(Index, V)| {
						let Preview = M!(serde_json::to_string(V) |> Default);

						let Trimmed = if Preview.len() > 180 {
							let CutAt = Preview
								.char_indices()
								.map(|(Index, _)| Index)
								.take_while(|Index| *Index <= 180)
								.last()
								.unwrap_or(0);

							format!("{}...", &Preview[..CutAt])
						} else {
							Preview
						};

						format!("[{}]={}", Index, Trimmed)
					})
					.collect::<Vec<_>>()
					.join(" ");

				dev_log!("extensions", "{} Arguments={}", command, ArgsSummary);

				// `scanSystemExtensions` →
				// `getInstalled(type=ExtensionType.System)`.
				let EffectiveArgs =
					if *command == *Store::Vocabulary::IPC::Extensions_Scan_System_Extensions {
						let mut Overridden = Arguments.clone();

						if Overridden.is_empty() {
							Overridden.push(Value::Null);
						}

						Overridden[0] = json!(0);

						Overridden
					} else {
						Arguments.clone()
					};

				Some(ExtensionsGetInstalled(RunTime.clone(), EffectiveArgs).await)
			},

			Store::Vocabulary::IPC::Extensions_Scan_User_Extensions => {
				dev_log!(
					"extensions",

					"{} (forwarded to getInstalled with type=User)",

					command
				);

				let mut UserArgs = Arguments.clone();

				if UserArgs.is_empty() {
					UserArgs.push(Value::Null);
				}

				UserArgs[0] = json!(1);

				Some(ExtensionsGetInstalled(RunTime.clone(), UserArgs).await)
			},

			Store::Vocabulary::IPC::Extensions_Get_Uninstalled => {
				dev_log!("extensions", "{} (returning [])", command);

				Some(Ok(Value::Array(Vec::new())))
			},

			// Gallery is offline: Mountain has no marketplace backend.
			Store::Vocabulary::IPC::Extensions_Query
			| Store::Vocabulary::IPC::Extensions_Get_Extensions
			| Store::Vocabulary::IPC::Extensions_Get_Recommendations => {
				dev_log!(
					"extensions",

					"{} (offline gallery - returning [])",

					command
				);

				Some(Ok(Value::Array(Vec::new())))
			},

			Store::Vocabulary::IPC::Extensions_Search => {
				dev_log!(
					"extensions",

					"extensions:search (offline gallery - returning empty)"
				);

				Some(Ok(json!({ "galleryExtensions": [], "total": 0 })))
			},

			Store::Vocabulary::IPC::Extensions_Get_Core_Translation => Some(Ok(Value::Null)),

			// The workbench bridge forwards every write to VS Code's
			// disabled-extension list here so Mountain can keep the extension
			// host in step with the UI.
			Store::Vocabulary::IPC::Extensions_Set_Disabled => {
				let Ids = crate::ExtensionManagement::Enablement::Parse(
					Arguments.first().unwrap_or(&Value::Null),
				);

				dev_log!(
					"extensions",

					"extensions:setDisabled count={}",

					Ids.len()
				);

				crate::ExtensionManagement::Enablement::SetDisabled(
					&RunTime.Environment,

					&Ids,
				)
				.await;

				crate::ExtensionManagement::Enablement::Sync(&RunTime.Environment);

				Some(Ok(Value::Null))
			},

			Store::Vocabulary::IPC::Extensions_Download => {
				Some(Err(
					"Marketplace download unavailable in offline mode".to_string()
				))
			},

			Store::Vocabulary::IPC::Extensions_Get_Extensions_Control_Manifest => {
				dev_log!(
					"extensions",

					"{} (offline gallery - empty manifest)",

					command
				);

				Some(Ok(json!({
					"malicious": [],
					"deprecated": {},
					"search": [],
					"autoUpdate": {},
				})))
			},

			Store::Vocabulary::IPC::Extensions_Reset_Pinned_State_For_All_User_Extensions => {
				dev_log!(
					"extensions",

					"{} (no-op, pin state is UI-local)",

					command
				);

				Some(Ok(Value::Null))
			},

			// Local VSIX install.
			Store::Vocabulary::IPC::Extensions_Install => {
				Some(
					ExtensionInstall::Fn(
						ApplicationHandle.clone(),

						RunTime.clone(),

						Arguments,
					)
					.await,
				)
			},

			Store::Vocabulary::IPC::Extensions_Uninstall => {
				Some(
					ExtensionUninstall::Fn(
						ApplicationHandle.clone(),

						RunTime.clone(),

						Arguments,
					)
					.await,
				)
			},

			// Reads `extension/package.json` from a `.vsix` archive.
			Store::Vocabulary::IPC::Extensions_Get_Manifest => {
				Some(ExtensionGetManifest::Fn(Arguments).await)
			},

			// `extensions:reinstall` - no gallery, return minimal envelope.
			Store::Vocabulary::IPC::Extensions_Reinstall => {
				let ExtID = ArgString(&Arguments, 0);

				dev_log!(
					"extensions",

					"extensions:reinstall {} (no-op: no gallery)",

					ExtID
				);

				Some(Ok(
					serde_json::json!({ "identifier": { "id": ExtID }, "version": "0.0.0", "type": 0 }),
				))
			},

			// Metadata update only matters for ratings/icons/readme.
			Store::Vocabulary::IPC::Extensions_Update_Metadata => {
				dev_log!("extensions", "{} (no-op: no gallery backend)", command);

				Some(Ok(Value::Null))
			},
		},

		Fallback: None,
	}
}
