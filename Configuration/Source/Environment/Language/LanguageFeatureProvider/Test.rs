//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Test: tests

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

	use super::super::State::TaskLocal::ForwardRequestIdentifier;

	/// The cancellation identifier is bound to the current task and does not
	/// leak to a sibling task.
	#[tokio::test]
	async fn request_identifier_is_task_local() {
		let Bound = ForwardRequestIdentifier
			.scope(Some("request-1".to_string()), async {
				ForwardRequestIdentifier
					.try_with(|Each| Each.clone())
					.ok()
					.flatten()
			})
			.await;

		assert_eq!(Bound.as_deref(), Some("request-1"));

		let Unbound = tokio::spawn(async {
			ForwardRequestIdentifier
				.try_with(|Each| Each.clone())
				.ok()
				.flatten()
		})
		.await
		.expect("task");

		assert_eq!(Unbound, None);
	}
