//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Status::ComputeFullSyntaxHighlightingImpl: leaf

impl MountainEnvironment {
	/// Computes full-document syntax highlighting for `Source`.
	///
	/// Delegates to the built-in deterministic pure-Rust lexer in
	/// `LanguageFeatureProvider::SyntaxHighlighting`: `LanguageID` selects the
	/// language lexer, the returned dense tokens cover `Source` exactly in
	/// UTF-16 code units with `Foreground` indices into the dark-plus
	/// `ColorMap`, and an unknown/plaintext language id or a source larger
	/// than the byte bound falls back to one default-foreground token.
	pub(crate) async fn ComputeFullSyntaxHighlightingImpl(
		&self,

		Source:String,

		LanguageID:String,
	) -> Result<SyntaxHighlighting::Struct, Error_Common::Enum> {
		let _ = self;

		Ok(super::super::super::SyntaxHighlighting::Highlight(
			&Source,
			&LanguageID,
		))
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
		Registry::Trait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
