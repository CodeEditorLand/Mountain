//! # Mountain::FileSystem::FileExplorerViewProvider
//!
//! ## What this is
//!
//! Native read-only tree-view provider for the file explorer: `GetChildren`
//! returns workspace-folder roots (handle `None`) or the directory a file-URI
//! handle points to via `ReadDirectory`, and `GetTreeItem` builds one
//! VS Code-shaped item (collapsible directory or `vscode.open` file command);
//! push methods are no-ops.
//!
//! ## What it refuses
//!
//! - A handle that is not a valid URI or not a file path: `InvalidArgument`;
//!   `PersistTreeViewState`: `{supported: false}`.

use std::sync::Arc;

use CommonLibrary::{
	Effect::RunTime::Trait as _,
	Environment,
	Error::Common,
	FileSystem::{DTO::Type, ReadDirectory::Fn as ReadDirectory},
	TreeView,
	TreeView::Provider::Trait as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};
use url::Url;

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime as Runtime,
	dev_log,
};

#[derive(Clone)]
/// DTO for the enclosing request/response.
pub struct Struct {
	AppicationHandle:AppHandle,
}

impl Environment::Trait for Struct {}

impl Struct {
	/// new.
	pub fn New(AppicationHandle:AppHandle) -> Self { Self { AppicationHandle } }

	fn CreateTreeItemDTO(
		&self,

		Name:&str,

		URI:&Url,

		FileType:Type::Enum,
	) -> Value {
		json!({
			"handle": URI.to_string(),
			"label": { "label": Name },
			// 1 = collapsed, 0 = leaf.
			"collapsibleState": if FileType == Type::Enum::Directory { 1 } else { 0 },
			"resourceUri": json!({ "external": URI.to_string() }),
			"command": if FileType == Type::Enum::File {
				Some(json!({
					"id": "vscode.open",
					"title": "Open File",
					"arguments": [json!({ "external": URI.to_string() })]
				}))
			} else {
				None
			}
		})
	}
}

#[async_trait]
impl TreeView::Provider::Trait for Struct {
	// Push methods - no-ops for native providers.

	async fn RegisterTreeDataProvider(
		&self,

		_ViewIdentifier:String,

		_Options:Value,
	) -> Result<(), Common::Enum> {
		Ok(())
	}

	async fn UnregisterTreeDataProvider(
		&self,

		_ViewIdentifier:String,
	) -> Result<(), Common::Enum> {
		Ok(())
	}

	async fn RevealTreeItem(
		&self,

		_ViewIdentifier:String,

		_ItemHandle:String,

		_Options:Value,
	) -> Result<(), Common::Enum> {
		Ok(())
	}

	async fn RefreshTreeView(
		&self,

		_ViewIdentifier:String,

		_ItemsToRefresh:Option<Value>,
	) -> Result<(), Common::Enum> {
		Ok(())
	}

	async fn SetTreeViewMessage(
		&self,

		_ViewIdentifier:String,

		_Message:Option<String>,
	) -> Result<(), Common::Enum> {
		Ok(())
	}

	async fn SetTreeViewTitle(
		&self,

		_ViewIdentifier:String,

		_Title:Option<String>,

		_Description:Option<String>,
	) -> Result<(), Common::Enum> {
		Ok(())
	}

	async fn SetTreeViewBadge(
		&self,

		_ViewIdentifier:String,

		_BadgeValue:Option<Value>,
	) -> Result<(), Common::Enum> {
		Ok(())
	}

	async fn OnTreeNodeExpanded(
		&self,

		_ViewIdentifier:String,

		_ElementHandle:String,

		_IsExpanded:bool,
	) -> Result<(), Common::Enum> {
		dev_log!(
			"vfs",
			"[FileExplorer] OnTreeNodeExpanded - native provider no-op"
		);

		Ok(())
	}

	async fn OnTreeSelectionChanged(
		&self,

		_ViewIdentifier:String,

		_SelectedHandles:Vec<String>,
	) -> Result<(), Common::Enum> {
		dev_log!(
			"vfs",
			"[FileExplorer] OnTreeSelectionChanged - native provider no-op"
		);

		Ok(())
	}

	async fn PersistTreeViewState(
		&self,

		_ViewIdentifier:String,
	) -> Result<Value, Common::Enum> {
		Ok(json!({ "supported": false }))
	}

	async fn RestoreTreeViewState(
		&self,

		_ViewIdentifier:String,

		_StateValue:Value,
	) -> Result<(), Common::Enum> {
		Ok(())
	}

	// Pull methods.

	async fn GetChildren(
		&self,

		_ViewIdentifier:String,

		ElementHandle:Option<String>,
	) -> Result<Vec<Value>, Common::Enum> {
		let RunTime =
			self.AppicationHandle.state::<Arc<Runtime>>().inner().clone();

		let AppState = RunTime.Environment.ApplicationState.clone();

		let PathToRead = match ElementHandle {
			Some(Handle) => {
				Url::parse(&Handle)
					.map_err(|_| {
						Common::Enum::InvalidArgument {
							ArgumentName:"ElementHandle".into(),
							Reason:"Handle is not a valid URI".into(),
						}
					})?
					.to_file_path()
					.map_err(|_| {
						Common::Enum::InvalidArgument {
							ArgumentName:"ElementHandle".into(),
							Reason:"Handle URI is not a file path".into(),
						}
					})?
			},

			None => {
				let Folders = AppState.Workspace.WorkSpaceFolders.lock();

				let RootItems:Vec<Value> = Folders
					.iter()
					.map(|Folder| {
						self.CreateTreeItemDTO(
							&Folder.Name,
							&Folder.URI,
							Type::Enum::Directory,
						)
					})
					.collect();

				return Ok(RootItems);
			},
		};

		dev_log!("vfs", "[FileExplorer] GetChildren {}", PathToRead.display());

		let Entries:Vec<(String, Type::Enum)> =
			RunTime.Run(ReadDirectory(PathToRead.clone())).await?;

		Ok(Entries
			.into_iter()
			.filter_map(|(Name, FileType)| {
				let FullPath = PathToRead.join(&Name);

				let URI = Url::from_file_path(FullPath).ok()?;

				Some(self.CreateTreeItemDTO(&Name, &URI, FileType))
			})
			.collect())
	}

	async fn GetTreeItem(
		&self,

		_ViewIdentifier:String,

		ElementHandle:String,
	) -> Result<Value, Common::Enum> {
		let URI = Url::parse(&ElementHandle).map_err(|Error| {
			Common::Enum::InvalidArgument {
				ArgumentName:"ElementHandle".into(),
				Reason:Error.to_string(),
			}
		})?;

		let Name = URI
			.path_segments()
			.and_then(|S| S.last())
			.unwrap_or("")
			.to_string();

		let IsDirectory = URI.as_str().ends_with('/')
			|| URI.to_file_path().map_or(false, |P| P.is_dir());

		let FileType =
			if IsDirectory { Type::Enum::Directory } else { Type::Enum::File };

		Ok(self.CreateTreeItemDTO(&Name, &URI, FileType))
	}
}
