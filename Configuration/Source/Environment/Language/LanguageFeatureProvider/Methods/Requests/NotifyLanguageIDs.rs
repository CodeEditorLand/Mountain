//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Requests::NotifyLanguageIDs: sends `$acceptLanguageIds` to `cocoon-main` with the current language registry

impl MountainEnvironment {
	/// Sends `$acceptLanguageIds` to `cocoon-main` with the current language
	/// registry.
	///
	/// Fire-and-forget: a missing extension host or a transport failure is
	/// logged and swallowed so the caller's registry update still succeeds.
	/// `$acceptLanguageIds` is a manifest `Notification` (bare wire, no
	/// `<protocol>$` prefix): with `ReactorProviders` and `ReactorBestEffort`
	/// compiled it is submitted verbatim through
	/// `Protocols::Notify_Best_Effort` and a non-accepted outcome is logged
	/// through `Notify_Detail`; otherwise it stays on the direct
	/// `SendNotification` route and a failure is logged. The wire name and the
	/// `{ "ids": [...] }` payload shape are unchanged in both branches.
	pub(crate) async fn NotifyLanguageIDs(&self) {
		let Wire = "$acceptLanguageIds";

		let Payload = json!({ "ids": self.KnownLanguageIDs() });

		#[cfg(all(
			feature = "ReactorProviders",
			feature = "ReactorBestEffort"
		))]
		{
			if let Some(Detail) =
				crate::Environment::Language::ReactorProviders::Protocols::Notify_Detail(
					&crate::Environment::Language::ReactorProviders::Protocols::Notify_Best_Effort(
					Wire, Payload,
				),
				)
			{
				dev_log!(
					"languages",
					"warn: [LanguageFeatureProvider] {} notification not \
					 accepted: {}",
					Wire,
					Detail
				);
			}
		}

		#[cfg(not(all(
			feature = "ReactorProviders",
			feature = "ReactorBestEffort"
		)))]
		{
			M!(Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),
				Wire.to_string(),
				Payload,
			)
			.await |> Best_Effort(|Error| dev_log!(
				"languages",
				"warn: [LanguageFeatureProvider] {} notify failed: {:?}",
				Wire,
				Error
			)));
		}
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
