//! # LibraryMountain::FileSystem::Struct::ImplTreeViewProvider: TreeView provider impl

#[async_trait]
impl Common::TreeView::Provider::TreeViewProviderTrait
	for super::MountainFileSystem
{
	// Push methods - no-ops for native providers.

	/// No-op: native providers have no registration step.
	async fn RegisterTreeDataProvider(
		&self,

		_ViewIdentifier: String,

		_Options: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		Ok(())
	}

	/// No-op: native providers have no unregistration step.
	async fn UnregisterTreeDataProvider(
		&self,

		_ViewIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		Ok(())
	}

	/// No-op: reveal is driven by the workbench, not the native provider.
	async fn RevealTreeItem(
		&self,

		_ViewIdentifier: String,

		_ItemHandle: String,

		_Options: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		Ok(())
	}

	/// No-op: refresh is driven by the workbench, not the native provider.
	async fn RefreshTreeView(
		&self,

		_ViewIdentifier: String,

		_ItemsToRefresh: Option<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		Ok(())
	}

	/// No-op: message display is driven by the workbench.
	async fn SetTreeViewMessage(
		&self,

		_ViewIdentifier: String,

		_Message: Option<String>,
	) -> Result<(), Error_Common::ErrorCommon> {
		Ok(())
	}

	/// No-op: title/description display is driven by the workbench.
	async fn SetTreeViewTitle(
		&self,

		_ViewIdentifier: String,

		_Title: Option<String>,

		_Description: Option<String>,
	) -> Result<(), Error_Common::ErrorCommon> {
		Ok(())
	}

	/// No-op: badges are driven by the workbench.
	async fn SetTreeViewBadge(
		&self,

		_ViewIdentifier: String,

		_BadgeValue: Option<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		Ok(())
	}

	/// Logs the event and returns `Ok(())`; the native provider keeps no
	/// expansion state.
	async fn OnTreeNodeExpanded(
		&self,

		_ViewIdentifier: String,

		_ElementHandle: String,

		_IsExpanded: bool,
	) -> Result<(), Error_Common::ErrorCommon> {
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

		_ViewIdentifier: String,

		_SelectedHandles: Vec<String>,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"vfs",
			"[FileExplorer] OnTreeSelectionChanged - native provider no-op"
		);

		Ok(())
	}

	/// Returns `{"supported": false}`; the native provider persists no state.
	async fn PersistTreeViewState(
		&self,

		_ViewIdentifier: String,
	) -> Result<Value, Error_Common::ErrorCommon> {
		Ok(json!({ "supported": false }))
	}

	/// No-op: the native provider restores no state.
	async fn RestoreTreeViewState(
		&self,

		_ViewIdentifier: String,

		_StateValue: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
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

		_ViewIdentifier: String,

		ElementHandle: Option<String>,
	) -> Result<Vec<Value>, Error_Common::ErrorCommon> {
		let RunTime =
			self.AppicationHandle.state::<Arc<Runtime>>().inner().clone();

		let AppState = RunTime.Environment.ApplicationState.clone();

		let PathToRead = match ElementHandle {
			Some(Handle) => {
				Url::parse(&Handle)
					.map_err(|_| {
						Error_Common::ErrorCommon::InvalidArgument {
							ArgumentName: "ElementHandle".into(),
							Reason: "Handle is not a valid URI".into(),
						}
					})?
					.to_file_path()
					.map_err(|_| {
						Error_Common::ErrorCommon::InvalidArgument {
							ArgumentName: "ElementHandle".into(),
							Reason: "Handle URI is not a file path".into(),
						}
					})?
			},

			None => {
				return Ok({
					let Eliminated: Vec<Value> = AppState
						.Workspace
						.GetWorkSpaceFolders()
						.iter()
						.map(|Folder| {
							self.CreateTreeItemDTO(
								&Folder.Name,
								&Folder.URI,
								Type::ContractDTOEnum::Directory,
							)
						})
						.collect();

					Eliminated
				});
			},
		};

		dev_log!("vfs", "[FileExplorer] GetChildren {}", PathToRead.display());

		let Entries: Vec<(String, Type::ContractDTOEnum)> =
			RunTime.Run(ReadDirectory(PathToRead.clone())).await?;

		Ok(Entries
			.into_iter()
			.filter_map(|(Name, FileType)| {
				let URI = Url::from_file_path(PathToRead.join(&Name)).ok()?;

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

		_ViewIdentifier: String,

		ElementHandle: String,
	) -> Result<Value, Error_Common::ErrorCommon> {
		let URI = Url::parse(&ElementHandle).map_err(|Error| {
			Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "ElementHandle".into(),
				Reason: Error.to_string(),
			}
		})?;

		let Name = URI
			.path_segments()
			.and_then(|S| S.last())
			.unwrap_or("")
			.to_string();

		let FileType = if URI.as_str().ends_with('/')
			|| URI.to_file_path().map_or(false, |P| P.is_dir())
		{
			Type::ContractDTOEnum::Directory
		} else {
			Type::ContractDTOEnum::File
		};

		Ok(self.CreateTreeItemDTO(&Name, &URI, FileType))
	}
}

use std::sync::Arc;

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::{DTO::Type, ReadDirectory::Fn as ReadDirectory},
	TreeView::Provider::TreeViewProviderTrait as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Manager;
use url::Url;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as Runtime,
	dev_log,
};
