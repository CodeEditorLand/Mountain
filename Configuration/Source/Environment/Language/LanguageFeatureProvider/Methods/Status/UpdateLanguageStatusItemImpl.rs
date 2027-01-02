//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Status::UpdateLanguageStatusItemImpl: implementation helper for `Registry::ContractRegistryTrait::UpdateLanguageStatusItem`

impl MountainEnvironment {
	/// Implementation helper for
	/// `Registry::ContractRegistryTrait::UpdateLanguageStatusItem`.
	///
	/// The extension host assigns its own status-item handles through
	/// `$setLanguageStatus`, so an update inserts the item when the handle is
	/// not present yet and replaces it otherwise.
	pub(crate) async fn UpdateLanguageStatusItemImpl(
		&self,

		Handle: u32,

		Item: LanguageStatusItem::DTOLanguageStatusItem,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.LanguageStatusItems,
			Insert(Handle.to_string(), serde_json::to_value(&Item)?)
		);

		Ok(())
	}
}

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
		Registry::ContractRegistryTrait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
