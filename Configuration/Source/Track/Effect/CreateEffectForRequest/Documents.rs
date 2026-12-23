//! # CreateEffectForRequest::Documents: the document methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `Document.Save`, `Document.SaveAs` and
//!   the MainThread document methods `trySaveDocument`, `tryOpenDocument` and
//!   `tryCreateDocument`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - `MUST` reject an empty original URI and an unparsable original URI with
//!   `Err` (mechanism: early `return Err` and `Spanned`).
//! - `Document.SaveAs` MUST treat a missing or unparsable target URI as `None`
//!   (mechanism: `transpose().unwrap_or(None)`).
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not resolve or create target documents; the provider owns saving.

/// Returns `true` when `MethodName` is `Document.Save` or `Document.SaveAs`.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Documents").contains(&MethodName)
}

use std::sync::Arc;

use Common::{
	Document,
	Document::Provider::Trait as _,
	Environment::Requires::Trait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;
use url::Url;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{StrAt, ValAt},
	MappedEffectType::MappedEffect,
};

/// Converts a URI-shaped JSON value (a string, `{ external }`, `{ value }` or
/// a serialized UriComponents object) into a URI string.
fn UriString(Value_:&Value) -> String {
	match Value_ {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(Text) = Object.get("external").and_then(Value::as_str) {
				return Text.to_string();
			}

			if let Some(Text) = Object.get("value").and_then(Value::as_str) {
				return Text.to_string();
			}

			let Scheme = Object
				.get("scheme")
				.or_else(|| Object.get("_scheme"))
				.and_then(Value::as_str)
				.unwrap_or("file");

			let Authority = Object
				.get("authority")
				.or_else(|| Object.get("_authority"))
				.and_then(Value::as_str)
				.unwrap_or("");

			let Path = Object
				.get("path")
				.or_else(|| Object.get("_path"))
				.and_then(Value::as_str)
				.unwrap_or("");

			if Path.is_empty() {
				String::new()
			} else {
				format!("{}://{}{}", Scheme, Authority, Path)
			}
		},

		_ => String::new(),
	}
}

/// Parses `Text` as a URI, returning the labelled error string on failure.
fn ParsedURI(Text:&str, Label:&str) -> Result<Url, String> {
	Url::parse(Text).map_err(|Error| {
		format!("{}: invalid URI '{}': {}", Label, Text, Error)
	})
}

/// Saves the document at `URI` through the document provider.
async fn SaveDocumentAt(
	run_time:&std::sync::Arc<
		crate::RunTime::ApplicationRunTime::ApplicationRunTime,
	>,

	URI:Url,
) -> Result<Value, String> {
	let document_provider:Arc<dyn Document::Provider::Trait> =
		run_time.Environment.Require();

	M!(document_provider
		.SaveDocument(URI)
		.await
		.map(|success| json!(success))
		|> Text)
}

/// Builds the document effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when the URI is empty or invalid, or when the
/// provider save call fails.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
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
				let document_provider:Arc<dyn Document::Provider::Trait> =
					run_time.Environment.Require();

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
				let uri_str = UriString(&ValAt(&Parameters, 0));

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
				let document_provider:Arc<dyn Document::Provider::Trait> =
					run_time.Environment.Require();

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
				let document_provider:Arc<dyn Document::Provider::Trait> =
					run_time.Environment.Require();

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

				let Stamp = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|D| D.as_nanos())
					.unwrap_or(0);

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
