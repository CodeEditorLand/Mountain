//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Requests::ProvideNewSymbolNames: provides new symbol names for a range through the matching `NewSymbolNames` provider

impl MountainEnvironment {
	/// Provides new symbol names for a range through the matching
	/// `NewSymbolNames` provider.
	///
	/// The `Registry::ContractRegistryTrait` contract does not declare this
	/// provider kind, so the effect layer reaches the dispatch through this
	/// inherent helper.
	///
	/// # Errors
	///
	/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
	pub(crate) async fn ProvideNewSymbolNames(
		&self,

		DocumentURI: Url,

		RangeDTO: Value,

		TriggerKindDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideNewSymbolNames::Fn(
			self,
			DocumentURI,
			RangeDTO,
			TriggerKindDTO,
		)
		.await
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
use super::super::super::Support::FeatureMethods;
