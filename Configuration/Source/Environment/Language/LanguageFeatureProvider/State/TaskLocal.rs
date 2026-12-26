//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::State::TaskLocal: leaf

tokio::task_local! {
	/// Cancellation request identifier from the `$provide*` wire token for the
	/// provider forward currently running on this task. `None` when the wire
	/// carried no token.
	pub(crate) static ForwardRequestIdentifier: Option<String>;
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

use super::{
	BuiltinLanguageIDs::Const as BuiltinLanguageIDs,
	LanguageIDsOf::Fn as LanguageIDsOf,
};
