//! # LibraryMountain::ApplicationState::DTO::TreeViewStateDTO: tree-view registration state
//!
//! ## Contract
//!
//! - `New(<ViewIdentifier>, <Provider>, <SideCarIdentifier>, <CanSelectMany>,
//!   <HasHandleDrag>, <HasHandleDrop>) -> Result<TreeViewStateDTO, String>`:
//!   creates hidden state with empty message, title, description and badge.
//! - `SetMessage`, `SetTitle`, `SetDescription`, `SetBadge`: set optional text
//!   within 1,024, 256, 512 and 2,048 bytes.
//! - `IsNative() -> bool` and `IsProxy() -> bool`: true when `Provider` or
//!   `SideCarIdentifier` is `Some`.
//! - `CheckboxStates` holds per-item checkbox state keyed by tree item handle
//!   (written by the `tree:checkboxChanged` IPC handler) and `HasResolve`
//!   caches the `$hasResolve` answer (written by `tree:hasResolve`).
//! - Refuses an identifier over 128 bytes or a text field over its cap
//!   (mechanism: `Result` with `String`).
//!
//! ## Limits
//!
//! - Not serialisable: `Provider` holds `Arc<dyn Trait>`; state is in-memory
//!   only.

use std::sync::Arc;

use bbtree::BBTreeMap;

use Common::{TreeView, TreeView::Provider::Trait as _};

/// Maximum view identifier length
const MaxViewIdentifierLength:usize = 128;

/// Maximum sidecar identifier length
const MaxSidecarIdentifierLength:usize = 128;

/// Maximum message length
const MaxMessageLength:usize = 1024;

/// Maximum title length
const MaxTitleLength:usize = 256;

/// Maximum description length
const MaxDescriptionLength:usize = 512;

/// Maximum badge length (serialized JSON)
const MaxBadgeLength:usize = 2048;

/// Holds the static options and provider for a tree view instance registered
/// by an extension or natively, tracked in `ApplicationState`.
///
/// Holds either a native (Rust) provider or metadata for a proxied (extension)
/// provider. Not serialisable because `Provider` holds `Arc<dyn Trait>`.
#[derive(Clone)]
pub struct TreeViewStateDTO {
	/// The unique identifier for this tree view.
	pub ViewIdentifier:String,

	/// A reference to the native provider, if one exists for this view.
	/// This will be `None` for extension-provided (proxied) tree views.
	pub Provider:Option<Arc<dyn TreeView::Provider::Trait + Send + Sync>>,

	/// The identifier of the sidecar process that hosts the provider logic.
	/// This will be `Some` for extension-provided (proxied) tree views.
	pub SideCarIdentifier:Option<String>,

	/// Whether the tree view supports selecting multiple items.
	pub CanSelectMany:bool,

	/// Whether the tree view supports drag and drop for its items.
	pub HasHandleDrag:bool,

	/// Whether the tree view supports dropping items onto it.
	pub HasHandleDrop:bool,

	/// An optional message to display in the tree view's UI.
	pub Message:Option<String>,

	/// The title of the tree view.
	pub Title:Option<String>,

	/// An optional description that appears with the title.
	pub Description:Option<String>,

	/// Badge to display on the tree view (typically a count or string)
	pub Badge:Option<String>,

	/// Whether the tree view panel is currently visible in the workbench.
	pub IsVisible:bool,

	/// Per-item checkbox state keyed by tree item handle.
	pub CheckboxStates:Arc<BBTreeMap<String, bool>>,

	/// Whether the provider implements `resolveTreeItem` (`$hasResolve`).
	pub HasResolve:bool,
}

impl TreeViewStateDTO {
	/// Creates a new `TreeViewStateDTO` with validation.
	///
	/// # Errors
	///
	/// Returns an error when `ViewIdentifier` or `SideCarIdentifier` exceeds
	/// 128 bytes.
	pub fn New(
		ViewIdentifier:String,

		Provider:Option<Arc<dyn TreeView::Provider::Trait + Send + Sync>>,

		SideCarIdentifier:Option<String>,

		CanSelectMany:bool,

		HasHandleDrag:bool,

		HasHandleDrop:bool,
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
			Badge:None,
			CanSelectMany,
			CheckboxStates:Arc::new(BBTreeMap::new()),
			Description:None,
			HasHandleDrag,
			HasHandleDrop,
			HasResolve:false,
			IsVisible:false,
			Message:None,
			Provider,
			SideCarIdentifier,
			Title:None,
			ViewIdentifier,
		})
	}

	/// Sets the UI message with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Message` exceeds 1,024 bytes.
	pub fn SetMessage(&mut self, Message:String) -> Result<(), String> {
		if Message.len() > MaxMessageLength {
			return Err(format!(
				"Message exceeds maximum length of {} bytes",
				MaxMessageLength
			));
		}

		self.Message = Some(Message);

		Ok(())
	}

	/// Sets the title with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Title` exceeds 256 bytes.
	pub fn SetTitle(&mut self, Title:String) -> Result<(), String> {
		if Title.len() > MaxTitleLength {
			return Err(format!(
				"Title exceeds maximum length of {} bytes",
				MaxTitleLength
			));
		}

		self.Title = Some(Title);

		Ok(())
	}

	/// Sets the description with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Description` exceeds 512 bytes.
	pub fn SetDescription(&mut self, Description:String) -> Result<(), String> {
		if Description.len() > MaxDescriptionLength {
			return Err(format!(
				"Description exceeds maximum length of {} bytes",
				MaxDescriptionLength
			));
		}

		self.Description = Some(Description);

		Ok(())
	}

	/// Sets the badge with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Badge` exceeds 2,048 bytes.
	pub fn SetBadge(&mut self, Badge:String) -> Result<(), String> {
		if Badge.len() > MaxBadgeLength {
			return Err(format!(
				"Badge exceeds maximum length of {} bytes",
				MaxBadgeLength
			));
		}

		self.Badge = Some(Badge);

		Ok(())
	}

	/// Checks if this is a native (Rust) tree view.
	pub fn IsNative(&self) -> bool { self.Provider.is_some() }

	/// Checks if this is a proxy (extension) tree view.
	pub fn IsProxy(&self) -> bool { self.SideCarIdentifier.is_some() }
}
