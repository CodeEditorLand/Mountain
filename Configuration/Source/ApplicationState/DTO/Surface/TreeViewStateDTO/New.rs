//! # LibraryMountain::ApplicationState::DTO::Surface::TreeViewStateDTO::New: creates a new tree-view state DTO, refusing overlong identifiers

impl SurfaceTreeViewStateDTO {
	/// Creates a new `Struct` with validation.
	///
	/// # Errors
	///
	/// Returns an error when `ViewIdentifier` or `SideCarIdentifier` exceeds
	/// 128 bytes.
	pub fn New(
		ViewIdentifier: String,

		Provider: Option<
			Arc<dyn TreeView::Provider::TreeViewProviderTrait + Send + Sync>,
		>,

		SideCarIdentifier: Option<String>,

		CanSelectMany: bool,

		HasHandleDrag: bool,

		HasHandleDrop: bool,
	) -> Result<Self, String> {
		// Validate view identifier length
		if ViewIdentifier.len() > MaxViewIdentifierLength {
			return Err(format!(
				"View identifier exceeds maximum length of {} bytes",
				MaxViewIdentifierLength
			));
		}

		// Validate sidecar identifier length
		match &SideCarIdentifier {
			Some(SideCarID) => {
				if SideCarID.len() > MaxSidecarIdentifierLength {
					return Err(format!(
						"SideCar identifier exceeds maximum length of {} bytes",
						MaxSidecarIdentifierLength
					));
				}
			},

			None => {},
		}

		Ok(Self {
			Badge: None,
			CanSelectMany,
			CheckboxStates: Arc::new(BBTreeMap::new()),
			Description: None,
			ExpandedNodes: Arc::new(BBTreeMap::new()),
			HasHandleDrag,
			HasHandleDrop,
			HasResolve: false,
			IsVisible: false,
			Message: None,
			Provider,
			SelectedHandles: Arc::new(Vec::new()),
			SideCarIdentifier,
			Title: None,
			ViewIdentifier,
		})
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;
use Common::{TreeView, TreeView::Provider::TreeViewProviderTrait as _};

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::{
	Support::{
		MaxSidecarIdentifierLength::Const as MaxSidecarIdentifierLength,
		MaxViewIdentifierLength::Const as MaxViewIdentifierLength,
	},
	SurfaceTreeViewStateDTO,
};
