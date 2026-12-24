//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Status::ComputeFullSyntaxHighlightingImpl: leaf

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
/// Computes full-document syntax highlighting for `Source`.
	///
	/// Without a TextMate grammar engine in this host, the source is returned
	/// as one token covering the whole document with the default foreground.
	pub(in crate::Environment::Language::LanguageFeatureProvider) async fn ComputeFullSyntaxHighlightingImpl(
		&self,

		Source:String,

		LanguageID:String,
	) -> Result<SyntaxHighlighting::Struct, Error_Common::Enum> {
		let _ = LanguageID;

		let Length = Source.encode_utf16().count() as u32;

		let mut Tokens = Vec::new();

		if Length > 0 {
			Tokens.push(SyntaxHighlighting::Token {
				FontStyle:0,

				Foreground:0,

				Length,
			});
		}

		Ok(SyntaxHighlighting::Struct {
			ColorMap:vec!["#d4d4d4".to_string()],

			Tokens,
		})
	}
}
