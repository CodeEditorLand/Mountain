//! # Mountain::Environment::StatusBarProvider
//!
//! ## What this is
//!
//! `StatusBar::Provider::Trait` for `MountainEnvironment`: `SetStatusBarEntry`,
//! `DisposeStatusBarEntry`, `SetStatusBarMessage`, `DisposeStatusBarMessage`
//! and `ProvideTooltip`, delegating to the private `EntryManagement`,
//! `MessageManagement` and `Tooltip` submodules.
//!
//! ## What it refuses
//!
//! - Nothing locally: submodule errors propagate as `Common::Enum`.
//! Schema index: this file declares its children and holds no definition of its
//! own.

use CommonLibrary::{
	Error::Common,
	StatusBar::{DTO::Entry::Struct, Provider::Trait},
};
use async_trait::async_trait;
use serde_json::Value;

use super::MountainEnvironment::MountainEnvironment;

// Private submodules containing the actual implementation
mod EntryManagement;

mod MessageManagement;

mod Tooltip;

#[async_trait]
impl Trait for MountainEnvironment {
	/// Creates a new status bar entry or updates an existing one.
	async fn SetStatusBarEntry(
		&self,

		entry:Struct,
	) -> Result<(), Common::Enum> {
		EntryManagement::set_status_bar_entry_impl(self, entry).await
	}

	/// Removes a status bar item from the UI.
	async fn DisposeStatusBarEntry(
		&self,

		entry_identifier:String,
	) -> Result<(), Common::Enum> {
		EntryManagement::dispose_status_bar_entry_impl(self, entry_identifier)
			.await
	}

	/// Shows a temporary message in the status bar.
	async fn SetStatusBarMessage(
		&self,

		message_identifier:String,

		text:String,
	) -> Result<(), Common::Enum> {
		MessageManagement::Set::Fn(self, message_identifier, text).await
	}

	/// Disposes of a temporary status bar message.
	async fn DisposeStatusBarMessage(
		&self,

		message_identifier:String,
	) -> Result<(), Common::Enum> {
		MessageManagement::Dispose::Fn(self, message_identifier).await
	}

	/// Resolves a dynamic Tooltip by making a reverse call to the extension
	/// host.
	async fn ProvideTooltip(
		&self,

		entry_identifier:String,
	) -> Result<Option<Value>, Common::Enum> {
		Tooltip::provide_tooltip_impl(self, entry_identifier).await
	}
}
