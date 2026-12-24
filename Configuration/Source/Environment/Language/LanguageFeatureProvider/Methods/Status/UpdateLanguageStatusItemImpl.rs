//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Status::UpdateLanguageStatusItemImpl: leaf

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	LanguageFeature::{
		DTO::{
			CompletionContext,
			CompletionList,
			HoverResult,
			LanguageStatusItem,
			Location,
			Position,
			ProviderType,
			SyntaxHighlighting,
			TextEdit,
		},
		Registry,
		Registry::Trait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
impl MountainEnvironment {
/// Implementation helper for `Registry::Trait::UpdateLanguageStatusItem`.
	///
	/// The extension host assigns its own status-item handles through
	/// `$setLanguageStatus`, so an update inserts the item when the handle is
	/// not present yet and replaces it otherwise.
	pub(in crate::Environment::Language::LanguageFeatureProvider) async fn UpdateLanguageStatusItemImpl(
		&self,

		Handle:u32,

		Item:LanguageStatusItem::Struct,
	) -> Result<(), Error_Common::Enum> {
		let Serialized = serde_json::to_value(&Item)?;

		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.LanguageStatusItems
			.Insert(Handle.to_string(), Serialized);

		Ok(())
	}
}
