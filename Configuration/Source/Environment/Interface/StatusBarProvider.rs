//! # LibraryMountain::Environment::Interface::StatusBarProvider: `StatusBar::Provider::Trait` facade
//!
//! ## Contract
//!
//! - Implements `StatusBar::Provider::Trait` for `MountainEnvironment`:
//!   `SetStatusBarEntry` and `DisposeStatusBarEntry` delegate to
//!   `EntryManagement`, `SetStatusBarMessage` and `DisposeStatusBarMessage` to
//!   `MessageManagement::Set::Fn` / `MessageManagement::Dispose::Fn`, and
//!   `ProvideTooltip` to `Tooltip`.
//! - Errors from the helpers propagate as `Error_Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Holds no behaviour of its own; the per-operation invariants live in the
//!   private child modules.

// Private submodules containing the actual implementation
pub(crate) mod EntryManagement;

mod MessageManagement;

mod Tooltip;

#[async_trait]
impl StatusBarProviderTrait for MountainEnvironment {
	/// Creates a new status bar entry or updates an existing one.
	async fn SetStatusBarEntry(
		&self,

		entry: StatusBarDTORow,
	) -> Result<(), Error_Common::ErrorCommon> {
		EntryManagement::SetStatusBarEntryImpl::Fn(self, entry).await
	}

	/// Removes a status bar item from the UI.
	async fn DisposeStatusBarEntry(
		&self,

		entry_identifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		EntryManagement::DisposeStatusBarEntryImpl::Fn(self, entry_identifier)
			.await
	}

	/// Shows a temporary message in the status bar.
	async fn SetStatusBarMessage(
		&self,

		message_identifier: String,

		text: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		MessageManagement::Set::Fn(self, message_identifier, text).await
	}

	/// Disposes of a temporary status bar message.
	async fn DisposeStatusBarMessage(
		&self,

		message_identifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		MessageManagement::Dispose::Fn(self, message_identifier).await
	}

	/// Resolves a dynamic Tooltip by making a reverse call to the extension
	/// host.
	async fn ProvideTooltip(
		&self,

		entry_identifier: String,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		Tooltip::ProvideTooltipImpl(self, entry_identifier).await
	}
}

use Common::{
	Error::Common as Error_Common,
	StatusBar::{DTO::StatusBarDTORow, Provider::StatusBarProviderTrait},
};
use async_trait::async_trait;
use serde_json::Value;
/// Replays the active status bar entries to a freshly connected extension
/// host.
pub(crate) use EntryManagement::ReplayStatusBarEntries::Fn as ReplayStatusBarEntries;

use super::super::MountainEnvironment::MountainEnvironment;
