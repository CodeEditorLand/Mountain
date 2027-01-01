//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Test: tests

/// The cancellation identifier is bound to the current task and does not
/// leak to a sibling task.
#[tokio::test]
async fn request_identifier_is_task_local() {

	assert_eq!(
		ForwardRequestIdentifier
			.scope(Some("request-1".to_string()), async {
				ForwardRequestIdentifier
					.try_with(|Each| Each.clone())
					.ok()
					.flatten()
			})
			.await
			.as_deref(),

		Some("request-1")
	);

	assert_eq!(
		tokio::spawn(async {
			ForwardRequestIdentifier
				.try_with(|Each| Each.clone())
				.ok()
				.flatten()
		})
		.await
		.expect("task"),

		None
	);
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

use super::super::State::TaskLocal::ForwardRequestIdentifier;
