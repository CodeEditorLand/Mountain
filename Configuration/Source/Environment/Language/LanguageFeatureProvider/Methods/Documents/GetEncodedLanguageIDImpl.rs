//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Documents::GetEncodedLanguageIDImpl: returns the numeric language identifier encoded for `LanguageID`

impl MountainEnvironment {
	/// Returns the numeric language identifier encoded for `LanguageID`.
	///
	/// Known language ids are encoded as their 1-based index in the sorted
	/// `GetLanguages` list; an unknown id gets a stable non-zero hash so the
	/// encoding stays deterministic for the process lifetime.
	pub(crate) async fn GetEncodedLanguageIDImpl(
		&self,

		LanguageID: String,
	) -> Result<u32, Error_Common::ErrorCommon> {
		if let Some(Position) = {
			let Eliminated: Vec<String> = self
				.GetLanguages()
				.await?
				.into_iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect();

			Eliminated
		}
		.iter()
		.position(|Each| Each == &LanguageID)
		{
			return Ok((Position as u32).saturating_add(1));
		}

		let mut Hasher = std::collections::hash_map::DefaultHasher::new();

		std::hash::Hash::hash(&LanguageID, &mut Hasher);

		let Digest = std::hash::Hasher::finish(&Hasher) as u32;

		Ok(Digest.max(1))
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
