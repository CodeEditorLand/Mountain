//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Requests::WithRequestIdentifier: runs `Future` with `RequestIdentifier` bound as the current provider forward's cancellation key

impl MountainEnvironment {
	/// Runs `Future` with `RequestIdentifier` bound as the current provider
	/// forward's cancellation key.
	///
	/// `InvokeProvider` reads the bound key through
	/// `ForwardRequestIdentifier` and registers its watch sender in
	/// `LanguageProviderCancellations` under that key, so
	/// `language:cancelRequest` can flip it while the sidecar request is in
	/// flight.
	pub(crate) async fn WithRequestIdentifier<F: std::future::Future>(
		&self,

		RequestIdentifier: Option<String>,

		Future: F,
	) -> F::Output {
		ForwardRequestIdentifier.scope(RequestIdentifier, Future).await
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
use super::super::super::State::TaskLocal::ForwardRequestIdentifier;
