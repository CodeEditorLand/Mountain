//! # Mountain::FileSystem: workspace file explorer
//!
//! ## Contract
//!
//! - `Struct` (native read-only tree-view provider) implements
//!   `Environment::Trait` and `TreeView::Provider::Trait`.
//! - `GetChildren(<ViewIdentifier>, <ElementHandle>) -> Result<Vec<Value>,
//!   Error_Common::Enum>`: with `None` returns workspace-folder roots as
//!   directory items; with `Some(handle)` parses a file URI and reads that
//!   directory via `ReadDirectory`.
//! - `GetTreeItem(<ViewIdentifier>, <ElementHandle>) -> Result<Value,
//!   Error_Common::Enum>`: builds one VS Code-shaped item; a directory is
//!   collapsible, a file carries a `vscode.open` command.
//! - Push methods (`RegisterTreeDataProvider`, `UnregisterTreeDataProvider`,
//!   `RevealTreeItem`, `RefreshTreeView`, `SetTreeViewMessage`,
//!   `SetTreeViewTitle`, `SetTreeViewBadge`, `OnTreeNodeExpanded`,
//!   `OnTreeSelectionChanged`, `RestoreTreeViewState`) are no-ops returning
//!   `Ok(())`; `PersistTreeViewState` returns `{"supported": false}`.
//! - Refuses a handle that is not a valid URI or not a file path with
//!   `Error_Common::Enum::InvalidArgument` (mechanism: `map_err` on
//!   `Url::parse`/`to_file_path`); `ReadDirectory` errors propagate.
//!
//! ## Limits
//!
//! - Read-only: push methods have no side effects.
//! - `GetTreeItem` decides directory status from a trailing `/` or filesystem
//!   `is_dir()`, not from a stored DTO.
//! - Items are built directly from `ReadDirectory` entries; no state is
//!   persisted.

use std::sync::Arc;

use Common::{
	Effect::RunTime::Trait as _,
	Environment,
	Error::Common as Error_Common,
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
/// Native read-only tree-view provider for the workspace file explorer.
pub struct Struct {
	/// Tauri app handle used to reach the application runtime.
	AppicationHandle:AppHandle,
}

impl Environment::Trait for Struct {}

impl Struct {
	/// Creates the provider around the Tauri app handle.
	pub fn New(AppicationHandle:AppHandle) -> Self { Self { AppicationHandle } }

	/// Builds one VS Code-shaped tree item for a file or directory.
	fn CreateTreeItemDTO(
		&self,

		Name:&str,

		URI:&Url,

		FileType:Type::Enum,
	) -> Value {
		json!({
			// 1 = collapsed, 0 = leaf.
			"collapsibleState": if FileType == Type::Enum::Directory { 1 } else { 0 },
			"command": if FileType == Type::Enum::File {
				Some(json!({
					"arguments": [json!({ "external": URI.to_string() })],
					"id": "vscode.open",
					"title": "Open File"
				}))
			} else {
				None
			},
			"handle": URI.to_string(),
			"label": { "label": Name },
			"resourceUri": json!({ "external": URI.to_string() })
		})
	}
}

#[async_trait]
impl TreeView::Provider::Trait for Struct {
	// Push methods - no-ops for native providers.

	/// No-op: native providers have no registration step.
	async fn RegisterTreeDataProvider(
		&self,

		_ViewIdentifier:String,

		_Options:Value,
	) -> Result<(), Error_Common::Enum> {
		Ok(())
	}

	/// No-op: native providers have no unregistration step.
	async fn UnregisterTreeDataProvider(
		&self,

		_ViewIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		Ok(())
	}

	/// No-op: reveal is driven by the workbench, not the native provider.
	async fn RevealTreeItem(
		&self,

		_ViewIdentifier:String,

		_ItemHandle:String,

		_Options:Value,
	) -> Result<(), Error_Common::Enum> {
		Ok(())
	}

	/// No-op: refresh is driven by the workbench, not the native provider.
	async fn RefreshTreeView(
		&self,

		_ViewIdentifier:String,

		_ItemsToRefresh:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		Ok(())
	}

	/// No-op: message display is driven by the workbench.
	async fn SetTreeViewMessage(
		&self,

		_ViewIdentifier:String,

		_Message:Option<String>,
	) -> Result<(), Error_Common::Enum> {
		Ok(())
	}

	/// No-op: title/description display is driven by the workbench.
	async fn SetTreeViewTitle(
		&self,

		_ViewIdentifier:String,

		_Title:Option<String>,

		_Description:Option<String>,
	) -> Result<(), Error_Common::Enum> {
		Ok(())
	}

	/// No-op: badges are driven by the workbench.
	async fn SetTreeViewBadge(
		&self,

		_ViewIdentifier:String,

		_BadgeValue:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		Ok(())
	}

	/// Logs the event and returns `Ok(())`; the native provider keeps no
	/// expansion state.
	async fn OnTreeNodeExpanded(
		&self,

		_ViewIdentifier:String,

		_ElementHandle:String,

		_IsExpanded:bool,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"vfs",
			"[FileExplorer] OnTreeNodeExpanded - native provider no-op"
		);

		Ok(())
	}

	/// Logs the event and returns `Ok(())`; the native provider keeps no
	/// selection state.
	async fn OnTreeSelectionChanged(
		&self,

		_ViewIdentifier:String,

		_SelectedHandles:Vec<String>,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"vfs",
			"[FileExplorer] OnTreeSelectionChanged - native provider no-op"
		);

		Ok(())
	}

	/// Returns `{"supported": false}`; the native provider persists no state.
	async fn PersistTreeViewState(
		&self,

		_ViewIdentifier:String,
	) -> Result<Value, Error_Common::Enum> {
		Ok(json!({ "supported": false }))
	}

	/// No-op: the native provider restores no state.
	async fn RestoreTreeViewState(
		&self,

		_ViewIdentifier:String,

		_StateValue:Value,
	) -> Result<(), Error_Common::Enum> {
		Ok(())
	}

	// Pull methods.

	/// Returns workspace-folder roots when `ElementHandle` is `None`, or the
	/// directory entries for a file-URI handle.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::InvalidArgument` when the handle is not a
	/// valid URI or not a file path; `ReadDirectory` errors propagate.
	async fn GetChildren(
		&self,

		_ViewIdentifier:String,

		ElementHandle:Option<String>,
	) -> Result<Vec<Value>, Error_Common::Enum> {
		let RunTime =
			self.AppicationHandle.state::<Arc<Runtime>>().inner().clone();

		let AppState = RunTime.Environment.ApplicationState.clone();

		let PathToRead = match ElementHandle {
			Some(Handle) => {
				Url::parse(&Handle)
					.map_err(|_| {
						Error_Common::Enum::InvalidArgument {
							ArgumentName:"ElementHandle".into(),
							Reason:"Handle is not a valid URI".into(),
						}
					})?
					.to_file_path()
					.map_err(|_| {
						Error_Common::Enum::InvalidArgument {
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

	/// Builds one tree item for the URI in `ElementHandle`.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::InvalidArgument` when `ElementHandle` is
	/// not a valid URI.
	async fn GetTreeItem(
		&self,

		_ViewIdentifier:String,

		ElementHandle:String,
	) -> Result<Value, Error_Common::Enum> {
		let URI = Url::parse(&ElementHandle).map_err(|Error| {
			Error_Common::Enum::InvalidArgument {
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
