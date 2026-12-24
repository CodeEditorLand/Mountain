//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::State::BuiltinLanguageIds: leaf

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
/// Builtin language ids every Mountain language registry starts with.
pub(in crate::Environment::Language::LanguageFeatureProvider) const Const:&[&str] = &[
	"plaintext",
	"typescript",
	"javascript",
	"rust",
	"python",
	"go",
	"java",
	"cpp",
	"c",
	"html",
	"css",
	"json",
	"yaml",
	"markdown",
];
