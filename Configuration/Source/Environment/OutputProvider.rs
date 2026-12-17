//! # Mountain::Environment::OutputProvider
//!
//! ## What this is
//!
//! `Output::Manager::Trait` for `MountainEnvironment`: the single impl block
//! delegates `RegisterChannel`, `Append`, `Replace`, `Clear`, `Reveal`, `Close`
//! and `Dispose` to private helper modules `ChannelLifecycle`,
//! `ChannelContent` and `ChannelVisibility`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: helper errors propagate as `Common::Enum`.
//! Schema index: this file declares its children and holds no definition of its
//! own.

use CommonLibrary::{Output, Output::Manager::Trait as _};
use async_trait::async_trait;

// Private helper modules (not re-exported)
mod ChannelLifecycle;

mod ChannelContent;

mod ChannelVisibility;

#[async_trait]
impl Output::Manager::Trait
	for crate::Environment::MountainEnvironment::MountainEnvironment
{
	async fn RegisterChannel(
		&self,

		name:String,

		language_identifier:Option<String>,
	) -> Result<String, CommonLibrary::Error::Common::Enum> {
		ChannelLifecycle::register_channel(self, name, language_identifier)
			.await
	}

	async fn Append(
		&self,

		channel_identifier:String,

		value:String,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		ChannelContent::append_to_channel(self, channel_identifier, value).await
	}

	async fn Replace(
		&self,

		channel_identifier:String,

		value:String,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		ChannelContent::replace_channel_content(self, channel_identifier, value)
			.await
	}

	async fn Clear(
		&self,

		channel_identifier:String,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		ChannelContent::clear_channel(self, channel_identifier).await
	}

	async fn Reveal(
		&self,

		channel_identifier:String,

		preserve_focus:bool,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		ChannelVisibility::reveal_channel(
			self,
			channel_identifier,
			preserve_focus,
		)
		.await
	}

	async fn Close(
		&self,

		channel_identifier:String,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		ChannelVisibility::close_channel(self, channel_identifier).await
	}

	async fn Dispose(
		&self,

		channel_identifier:String,
	) -> Result<(), CommonLibrary::Error::Common::Enum> {
		ChannelLifecycle::dispose_channel(self, channel_identifier).await
	}
}
