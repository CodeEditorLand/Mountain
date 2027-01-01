//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Documents::CreateEffect: document effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for each document method and returns `None` otherwise.
//! - `MUST` reject an empty original URI and an unparsable original URI with
//!   `Err` (mechanism: early `return Err` and `Spanned`).
//! - `Document.SaveAs` MUST treat a missing or unparsable target URI as `None`
//!   (mechanism: `transpose().unwrap_or(None)`).
//! - Refuses a method outside the list by returning `None` (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Does not resolve or create target documents; the provider owns saving.

/// Builds the document effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when the URI is empty or invalid, or when the
/// provider save call fails.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"Document.Save" => {
			effect!(run_time, {
				let uri_str = StrAt(&Parameters, 0);

				if uri_str.is_empty() {
					return Err("Document.Save: empty URI (resource not \
					            found)"
						.to_string());
				}

				let uri = ParsedURI(uri_str, "Document.Save")?;

				SaveDocumentAt(&run_time, uri).await
			})
		},

		"Document.SaveAs" => {
			effect!(run_time, {
				let document_provider: Arc<
					dyn Document::Provider::DocumentProviderTrait,
				> = run_time.Environment.Require();

				let original_uri_str = StrAt(&Parameters, 0);

				if original_uri_str.is_empty() {
					return Err("Document.SaveAs: empty URI (resource not \
					            found)"
						.to_string());
				}

				let original_uri =
					ParsedURI(original_uri_str, "Document.SaveAs")?;

				let target_uri = Parameters
					.get(1)
					.and_then(Value::as_str)
					.map(Url::parse)
					.transpose()
					.unwrap_or(None);

				M!(document_provider
					.SaveDocumentAs(original_uri, target_uri)
					.await
					.map(|uri_option| json!(uri_option))
					|> Text)
			})
		},

		// MainThreadDocumentsShape.$trySaveDocument(uri).
		"trySaveDocument" => {
			effect!(run_time, {
				let uri_str = URIString(&ValAt(&Parameters, 0));

				if uri_str.is_empty() {
					return Err(
						"trySaveDocument: empty URI (resource not found)"
							.to_string(),
					);
				}

				let uri = ParsedURI(&uri_str, "trySaveDocument")?;

				SaveDocumentAt(&run_time, uri).await
			})
		},

		// MainThreadDocumentsShape.$tryOpenDocument(uri, options).
		"tryOpenDocument" => {
			effect!(run_time, {
				let document_provider: Arc<
					dyn Document::Provider::DocumentProviderTrait,
				> = run_time.Environment.Require();

				let URIValue = ValAt(&Parameters, 0);

				M!(document_provider
					.OpenDocument(URIValue, None, None)
					.await
					.map(|url| json!(url.to_string()))
					|> Text)
			})
		},

		// MainThreadDocumentsShape.$tryCreateDocument(options): opens a new
		// untitled document with the requested language and content.
		"tryCreateDocument" => {
			effect!(run_time, {
				let document_provider: Arc<
					dyn Document::Provider::DocumentProviderTrait,
				> = run_time.Environment.Require();

				let Options =
					Parameters.get(0).cloned().unwrap_or_else(|| json!({}));

				let Language = Options
					.get("language")
					.and_then(Value::as_str)
					.map(str::to_string);

				let Content = Options
					.get("content")
					.and_then(Value::as_str)
					.map(str::to_string);

				let Stamp = Hosted::Time::Now_Nanos::Fn();

				let URIValue = json!({
					"path": format!("/Untitled-{}", Stamp),
					"scheme": "untitled",
				});

				M!(document_provider
					.OpenDocument(URIValue, Language, Content)
					.await
					.map(|url| json!(url.to_string()))
					|> Text)
			})
		},

		_ => None,
	}
}

use std::sync::Arc;

use Common::{
	Document,
	Document::Provider::DocumentProviderTrait as _,
	Environment::Requires::EnvironmentRequires as _,
};
use serde_json::{Value, json};
use tauri::Runtime;
use url::Url;

use super::{
	Save::SaveDocumentAt::Fn as SaveDocumentAt,
	URI::{ParsedURI::Fn as ParsedURI, URIString::Fn as URIString},
};
use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{
		Text::StrAt::Fn as StrAt,
		Value::ValAt::Fn as ValAt,
	},
	MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
};
