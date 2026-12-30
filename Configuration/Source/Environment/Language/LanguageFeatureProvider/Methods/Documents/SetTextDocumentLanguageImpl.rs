//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Documents::SetTextDocumentLanguageImpl: leaf

impl MountainEnvironment {
	/// Changes the language identifier of the open document at
	/// `DocumentURI`, emits `sky://languages/setDocumentLanguage`, notifies
	/// Cocoon via `$acceptModelLanguageChanged` and returns the updated
	/// document DTO.
	pub(crate) async fn SetTextDocumentLanguageImpl(
		&self,

		DocumentURI:Url,

		LanguageID:String,
	) -> Result<Value, Error_Common::Enum> {
		let Key = DocumentURI.to_string();

		let Documents = &self.ApplicationState.Feature.Documents;

		let Some(mut Document) = Documents.Get(&Key) else {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"DocumentURI".to_string(),
				Reason:format!("Document '{}' is not open", Key),
			});
		};

		let LanguageChanged = Document.LanguageIdentifier != LanguageID;

		Document.LanguageIdentifier = LanguageID.clone();

		#[cfg(not(feature = "ReactorDocuments"))]
		Documents.AddOrUpdate(Key.clone(), Document);

		#[cfg(feature = "ReactorDocuments")]
		Documents.AddOrUpdate(Key.clone(), Document).await;

		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&self.ApplicationHandle,
			SkyEvent::Enum::LanguagesSetDocumentLanguage.AsStr(),
			json!({
				"languageId": LanguageID,
				"uri": Key.clone(),
			}),
		);

		if LanguageChanged {
			crate::Environment::DocumentProvider::Notifications::NotifyModelLanguageChanged::Fn(
				self,

				&DocumentURI,

				&LanguageID,
			)
			.await;
		}

		match Documents.Get(&Key) {
			Some(Document) => Document.ToDTO(),

			None => {
				Store::Foundation::Discard::Ack_With::Fn::<Error_Common::Enum>(
					Store::Foundation::Discard::Reason::Struct::New(
						"LanguageFeatures:SetTextDocumentLanguage:MissingDocument",
					),
				)
			},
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
		Registry::Trait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
