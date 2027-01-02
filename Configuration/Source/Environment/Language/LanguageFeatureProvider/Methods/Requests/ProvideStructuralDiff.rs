//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Requests::ProvideStructuralDiff: provides a structural diff between two documents through the matching `StructuralDiff` provider

impl MountainEnvironment {
	/// Provides a structural diff between two documents through the matching
	/// `StructuralDiff` provider.
	///
	/// The `Registry::ContractRegistryTrait` contract does not declare this
	/// provider kind, so the effect layer reaches the dispatch through this
	/// inherent helper.
	///
	/// # Errors
	///
	/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
	pub(crate) async fn ProvideStructuralDiff(
		&self,

		OriginalURI: Url,

		OriginalVersionDTO: Value,

		ModifiedURI: Url,

		ModifiedVersionDTO: Value,

		ContextDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideStructuralDiff::Fn(
			self,
			OriginalURI,
			OriginalVersionDTO,
			ModifiedURI,
			ModifiedVersionDTO,
			ContextDTO,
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
