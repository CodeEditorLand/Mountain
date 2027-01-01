//! # LibraryMountain::Environment::Interface::OutputProvider: `Output::Manager::OutputManagerTrait` facade
//!
//! ## Contract
//!
//! - Implements `Output::Manager::OutputManagerTrait` for
//!   `MountainEnvironment`: `RegisterChannel`, `Append`, `Replace`, `Clear`,
//!   `Reveal`, `Close` and `Dispose` delegate to `ChannelLifecycle`,
//!   `ChannelContent` and `ChannelVisibility`.
//! - Errors from the helpers propagate as `Common::ErrorCommon` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Holds no behaviour of its own; the per-operation invariants live in the
//!   three private child modules.

// Private helper modules (not re-exported)
mod ChannelLifecycle;

mod ChannelContent;

mod ChannelVisibility;

#[async_trait]
impl Output::Manager::OutputManagerTrait
	for crate::Environment::MountainEnvironment::MountainEnvironment
{
	/// Registers a channel and returns its identifier.
	async fn RegisterChannel(
		&self,

		name: String,

		language_identifier: Option<String>,
	) -> Result<String, Common::Error::Common::ErrorCommon> {
		ChannelLifecycle::RegisterChannel::Fn(self, name, language_identifier)
			.await
	}

	/// Appends text to a channel.
	async fn Append(
		&self,

		channel_identifier: String,

		value: String,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		ChannelContent::Content::AppendToChannel::Fn(
			self,
			channel_identifier,
			value,
		)
		.await
	}

	/// Replaces a channel's buffer.
	async fn Replace(
		&self,

		channel_identifier: String,

		value: String,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		ChannelContent::Content::ReplaceChannelContent::Fn(
			self,
			channel_identifier,
			value,
		)
		.await
	}

	/// Clears a channel's buffer.
	async fn Clear(
		&self,

		channel_identifier: String,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		ChannelContent::Content::ClearChannel::Fn(self, channel_identifier)
			.await
	}

	/// Shows a channel in the UI.
	async fn Reveal(
		&self,

		channel_identifier: String,

		preserve_focus: bool,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		ChannelVisibility::Content::RevealChannel::Fn(
			self,
			channel_identifier,
			preserve_focus,
		)
		.await
	}

	/// Hides a channel without removing it.
	async fn Close(
		&self,

		channel_identifier: String,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		ChannelVisibility::Content::CloseChannel::Fn(self, channel_identifier)
			.await
	}

	/// Removes a channel permanently.
	async fn Dispose(
		&self,

		channel_identifier: String,
	) -> Result<(), Common::Error::Common::ErrorCommon> {
		ChannelLifecycle::DisposeChannel::Fn(self, channel_identifier).await
	}
}

use Common::{Output, Output::Manager::OutputManagerTrait as _};
use async_trait::async_trait;
