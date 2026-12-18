//! # Mountain::IPC::WindServiceHandlers::Extensions::ExtensionsRouter
//!
//! ## What this is
//!
//! Extension command router: `extensions:{getAll,get,isActive,getInstalled,
//! scanSystemExtensions,scanUserExtensions,activate,install,uninstall,
//! getManifest,reinstall,updateMetadata,getUninstalled,query,getExtensions,
//! getRecommendations,search,getCoreTranslation,download,
//! getExtensionsControlManifest,resetPinnedStateForAllUserExtensions}` -
//! scan variants rewrite `type` (0 System, 1 User); gallery calls go through
//! `ExtensionManagement::Gallery` (Open VSX).
//!
//! ## What it refuses
//!
//! - Any other command: fallback `None`; `extensions:download` for an empty
//!   identifier: error naming the missing identifier; empty activate id:
//!   `null`.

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
		Utilities::{JSONValueHelpers::ArgString, PathExtraction},
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Recursively copies `From` into `To`, creating `To` when missing.
fn Copy_Directory(
	From:&std::path::Path,

	To:&std::path::Path,
) -> Result<(), String> {
	std::fs::create_dir_all(To).map_err(|Error| {
		format!("extensions:copyExtensions: create {}: {Error}", To.display())
	})?;

	let Entries = std::fs::read_dir(From).map_err(|Error| {
		format!("extensions:copyExtensions: read {}: {Error}", From.display())
	})?;

	for Entry in Entries.flatten() {
		let Source = Entry.path();

		let Target = To.join(Entry.file_name());

		match Entry.file_type() {
			Ok(Kind) if Kind.is_dir() => Copy_Directory(&Source, &Target)?,

			Ok(_) => {
				std::fs::copy(&Source, &Target).map_err(|Error| {
					format!(
						"extensions:copyExtensions: copy {}: {Error}",
						Source.display()
					)
				})?;
			},

			Err(Error) => {
				return Err(format!(
					"extensions:copyExtensions: stat {}: {Error}",
					Source.display()
				));
			},
		}
	}

	Ok(())
}

/// Every extension identifier an argument list names: bare strings, `id`
/// fields or `identifier.id` envelopes (flat or inside one array).
fn Ids_From_Args(Arguments:&[Value]) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Each in Arguments {
		match Each {
			Value::String(Id) => Out.push(Id.clone()),

			Value::Array(Items) => {
				for Item in Items {
					match Item {
						Value::String(Id) => Out.push(Id.clone()),

						Other => {
							if let Some(Id) = Id_From_Value(Other) {
								Out.push(Id);
							}
						},
					}
				}
			},

			Other => {
				if let Some(Id) = Id_From_Value(Other) {
					Out.push(Id);
				}
			},
		}
	}

	Out
}

/// The extension identifier one value names: a string, its `id` field or its
/// `identifier.id` envelope.
fn Id_From_Value(Value:&Value) -> Option<String> {
	match Value {
		Value::String(Id) => Some(Id.clone()),

		Other => {
			Other
				.get("id")
				.and_then(Value::as_str)
				.or_else(|| {
					Other
						.get("identifier")
						.and_then(|Identifier| Identifier.get("id"))
						.and_then(Value::as_str)
				})
				.map(str::to_string)
		},
	}
}

/// The version one download argument names: a bare string in the second slot
/// or the `version` field of an extension envelope.
fn Version_From_Args(Arguments:&[Value]) -> String {
	match Arguments.get(1) {
		Some(Value::String(Version)) => Version.clone(),

		_ => {
			Arguments
				.first()
				.and_then(|Each| Each.get("version"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},
	}
}

/// The current platform in VS Code's `TargetPlatform` spelling
/// (`darwin-arm64`, `win32-x64`, `linux-x64`, ...).
fn Platform_Target() -> String {
	let Os = match std::env::consts::OS {
		"macos" => "darwin",

		"windows" => "win32",

		Other => Other,
	};

	let Arch = match std::env::consts::ARCH {
		"aarch64" => "arm64",

		"x86_64" => "x64",

		Other => Other,
	};

	format!("{Os}-{Arch}")
}

/// Download one gallery extension's VSIX and install it through the local
/// VSIX path; answers the `ILocalExtension` envelope `ExtensionInstall`
/// returns.
async fn Install_From_Gallery(
	Extension:&Value,

	ApplicationHandle:&tauri::AppHandle,

	RunTime:&Arc<ApplicationRunTime>,
) -> Result<Value, String> {
	let Identifier = Id_From_Value(Extension).ok_or_else(|| {
		String::from(
			"extensions:installFromGallery requires an extension identifier",
		)
	})?;

	let Version =
		Extension.get("version").and_then(Value::as_str).unwrap_or("");

	let Uri =
		crate::ExtensionManagement::Gallery::Download(&Identifier, Version)
			.await?;

	ExtensionInstall::Fn(ApplicationHandle.clone(), RunTime.clone(), vec![Uri])
		.await
}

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

			// Gallery queries: one registry entry per named identifier.
			Store::Vocabulary::IPC::Extensions_Query
			| Store::Vocabulary::IPC::Extensions_Get_Extensions => {
				let Ids = Ids_From_Args(&Arguments);

				dev_log!(
					"extensions",

					"{} querying {} identifier(s)",

					command,

					Ids.len()
				);

				match crate::ExtensionManagement::Gallery::Query(&Ids).await {
					Ok(Entries) => Some(Ok(Value::Array(Entries))),

					Err(Why) => Some(Err(Why)),
				}
			},

			// The registry publishes no recommendation feed; the workbench
			// derives recommendations from its own lists.
			Store::Vocabulary::IPC::Extensions_Get_Recommendations => {
				dev_log!(
					"extensions",

					"{} (no registry recommendation feed - returning [])",

					command
				);

				Some(Ok(Value::Array(Vec::new())))
			},

			Store::Vocabulary::IPC::Extensions_Search => {
				let Query = ArgString(&Arguments, 0);

				let Size = Arguments
					.get(1)
					.and_then(Value::as_u64)
					.unwrap_or(20);

				let Offset = Arguments
					.get(2)
					.and_then(Value::as_u64)
					.unwrap_or(0);

				dev_log!(
					"extensions",

					"extensions:search query='{}' size={} offset={}",

					Query,

					Size,

					Offset
				);

				match crate::ExtensionManagement::Gallery::Search(&Query, Offset, Size).await {
					Ok(Result) => Some(Ok(Result)),

					Err(Why) => Some(Err(Why)),
				}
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
				let Identifier = Arguments
					.first()
					.and_then(Id_From_Value)
					.unwrap_or_default();

				if Identifier.is_empty() {
					return Some(Err(String::from(
						"extensions:download requires an extension identifier",
					)));
				}

				let Version = Version_From_Args(&Arguments);

				dev_log!(
					"extensions",

					"extensions:download {} @ {}",

					Identifier,

					match Version.is_empty() {
						true => "latest",

						false => Version.as_str(),
					}
				);

				match crate::ExtensionManagement::Gallery::Download(&Identifier, &Version).await {
					Ok(Uri) => Some(Ok(Uri)),

					Err(Why) => Some(Err(Why)),
				}
			},

			Store::Vocabulary::IPC::Extensions_Get_Extensions_Control_Manifest => {
				dev_log!("extensions", "{} (control manifest)", command);

				Some(Ok(
					crate::ExtensionManagement::Gallery::ControlManifest(),
				))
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

			// `extensions:reinstall`: fetch the latest VSIX from the gallery
			// and install it through the same local-VSIX path.
			Store::Vocabulary::IPC::Extensions_Reinstall => {
				let ExtID = ArgString(&Arguments, 0);

				if ExtID.is_empty() {
					return Some(Ok(Value::Null));
				}

				dev_log!(
					"extensions",

					"extensions:reinstall {} via gallery",

					ExtID
				);

				match crate::ExtensionManagement::Gallery::Download(&ExtID, "").await {
					Ok(Uri) => {
						Some(
							ExtensionInstall::Fn(
								ApplicationHandle.clone(),

								RunTime.clone(),

								vec![Uri],
							)
							.await,
						)
					},

					Err(Why) => Some(Err(Why)),
				}
			},

			// `extensions:updateMetadata`: refresh one installed extension's
			// gallery metadata from the registry.
			Store::Vocabulary::IPC::Extensions_Update_Metadata => {
				let Ids = Ids_From_Args(&Arguments);

				if Ids.is_empty() {
					return Some(Ok(Value::Null));
				}

				dev_log!(
					"extensions",

					"{} refreshing {} metadata",

					command,

					Ids.len()
				);

				match crate::ExtensionManagement::Gallery::Query(&Ids).await {
					Ok(Entries) => Some(Ok(Entries
						.into_iter()
						.next()
						.unwrap_or(Value::Null))),

					Err(Why) => Some(Err(Why)),
				}
			},

			// Extension-management channels the workbench's channel client
			// calls that are not in the channel registry: platform, gallery
			// installs, zip, scope toggle and cache cleanup.
			"extensions:getTargetPlatform" => Some(Ok(json!(Platform_Target()))),

			"extensions:installFromGallery" => {
				let Extension = Arguments.first().cloned().unwrap_or(Value::Null);

				dev_log!(
					"extensions",

					"extensions:installFromGallery {}",

					Id_From_Value(&Extension).unwrap_or_default()
				);

				match Install_From_Gallery(&Extension, &ApplicationHandle, &RunTime).await {
					Ok(Local) => Some(Ok(Local)),

					Err(Why) => Some(Err(Why)),
				}
			},

			"extensions:installGalleryExtensions" => {
				let Items:Vec<Value> = Arguments
					.first()
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let mut Results:Vec<Value> = Vec::new();

				for Item in Items {
					let Extension = Item
						.get("extension")
						.cloned()
						.unwrap_or_else(|| Item.clone());

					let Identifier = Id_From_Value(&Extension).unwrap_or_default();

					match Install_From_Gallery(&Extension, &ApplicationHandle, &RunTime).await {
						Ok(Local) => Results.push(json!({
							"identifier": { "id": Identifier },
							"source": "gallery",
							"local": Local,
						})),

						Err(Why) => Results.push(json!({
							"identifier": { "id": Identifier },
							"source": "gallery",
							"error": Why,
						})),
					}
				}

				Some(Ok(Value::Array(Results)))
			},

			"extensions:uninstallExtensions" => {
				let Items:Vec<Value> = Arguments
					.first()
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let mut Failed:Option<String> = None;

				for Item in Items {
					let Extension = Item
						.get("extension")
						.cloned()
						.unwrap_or_else(|| Item.clone());

					if let Some(Identifier) = Id_From_Value(&Extension) {
						if let Err(Why) = ExtensionUninstall::Fn(
							ApplicationHandle.clone(),

							RunTime.clone(),

							vec![json!(Identifier)],
						)
						.await
						{
							Failed = Some(Why);
						}
					}
				}

				match Failed {
					Some(Why) => Some(Err(Why)),

					None => Some(Ok(Value::Null)),
				}
			},

			// No profile scopes: the extension is returned unchanged.
			"extensions:toggleApplicationScope" => {
				Some(Ok(Arguments.first().cloned().unwrap_or(Value::Null)))
			},

			// Copies extension directories from one profile location to another
			// (the workbench's `copyExtensions(fromProfileLocation,
			// toProfileLocation)`): every source extension directory not yet
			// present in the target is copied recursively.
			"extensions:copyExtensions" => {
				let From = Arguments.first().and_then(|Each| PathExtraction::Fn(Each).ok());

				let To = Arguments.get(1).and_then(|Each| PathExtraction::Fn(Each).ok());

				match (From, To) {
					(Some(From), Some(To))

						if From != To && std::path::Path::new(&From).is_dir() =>
					{
						let TargetRoot = std::path::Path::new(&To);

						let mut Copied = 0usize;

						let mut Failure: Option<String> = None;

						if let Ok(Entries) = std::fs::read_dir(&From) {
							for Entry in Entries.flatten() {
								let Source = Entry.path();

								if !Source.is_dir() {
									continue;
								}

								let Target = TargetRoot.join(Entry.file_name());

								if Target.exists() {
									continue;
								}

								match Copy_Directory(&Source, &Target) {
									Ok(()) => Copied += 1,

									Err(Why) => {
										Failure = Some(Why);

										break;
									},
								}
							}
						}

						match Failure {
							Some(Why) => Some(Err(Why)),

							None => {
								dev_log!(
									"extensions",

									"extensions:copyExtensions copied {} extension(s) into {}",

									Copied,

									To
								);

								Some(Ok(Value::Null))
							},
						}
					},

					_ => Some(Ok(Value::Null)),
				}
			},

			"extensions:cleanUp" => {
				let Directory =
					crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
						.join("cache")
						.join("extensions");

				let mut Removed = 0usize;

				if let Ok(Entries) = std::fs::read_dir(&Directory) {
					for Entry in Entries.flatten() {
						let Path = Entry.path();

						if Path.is_file() && std::fs::remove_file(&Path).is_ok() {
							Removed += 1;
						}
					}
				}

				dev_log!(
					"extensions",

					"extensions:cleanUp removed {} cached file(s)",

					Removed
				);

				Some(Ok(Value::Null))
			},

			"extensions:zip" => {
				let Extension = Arguments.first().cloned().unwrap_or(Value::Null);

				Some(crate::IPC::WindServiceHandlers::Extension::ExtensionZip::Fn(&Extension))
			},

			// No tips feed, no per-profile extension copies.
			"extensions:getConfigBasedTips"
			| "extensions:getImportantExecutableBasedTips"
			| "extensions:getOtherExecutableBasedTips"
			| "extensions:installExtensionsFromProfile" => Some(Ok(json!([]))),

			// Install an unpacked extension directory: package it as a `.vsix`
			// (entries under `extension/`) and install it through the local
			// VSIX path.
			"extensions:installFromLocation" => {
				let Location = Arguments.first().and_then(|Each| {
					match Each {
						Value::String(Path) => Some(Path.clone()),

						Other => Other
							.get("path")
							.and_then(Value::as_str)
							.map(str::to_string),
					}
				});

				let Location = match Location {
					Some(Location) => Location,

					None => {
						return Some(Err(String::from(
							"extensions:installFromLocation requires a location",
						)));
					},
				};

				let Source = std::path::PathBuf::from(Location);

				match crate::IPC::WindServiceHandlers::Extension::ExtensionZip::Directory_To_Vsix(&Source) {
					Ok(Uri) => {
						Some(
							ExtensionInstall::Fn(
								ApplicationHandle.clone(),

								RunTime.clone(),

								vec![Uri],
							)
							.await,
						)
					},

					Err(Why) => Some(Err(Why)),
				}
			},
		},

		Fallback: None,
	}
}
