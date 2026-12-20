//! # CreateEffectForRequest::Documents: the document methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true only for `Document.Save` and
//!   `Document.SaveAs`.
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

	match MethodName {
		"Document.Save" | "Document.SaveAs" => true,

		_ => false,
	}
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
	CreateEffectForRequest::Utilities::Params::StrAt,
	MappedEffectType::MappedEffect,
};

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
				let document_provider:Arc<dyn Document::Provider::Trait> =
					run_time.Environment.Require();

				let uri_str = StrAt(&Parameters, 0);

				if uri_str.is_empty() {
					return Err("Document.Save: empty URI (resource not \
					            found)"
						.to_string());
				}

				let uri = M!(Url::parse(uri_str)
					|> Spanned("Document.Save: invalid URI '{}': {}", uri_str))?;

				M!(document_provider
					.SaveDocument(uri)
					.await
					.map(|success| json!(success))
					|> Text)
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

				let original_uri = M!(Url::parse(original_uri_str)
						|> Spanned("Document.SaveAs: invalid URI '{}': {}", original_uri_str))?;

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

		_ => None,
	}
}
