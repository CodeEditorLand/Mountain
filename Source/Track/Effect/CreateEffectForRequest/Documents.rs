//! # CreateEffectForRequest::Documents: the document methods
//!
//! ## What this is
//!
//! Answers for `Document.Save` and `Document.SaveAs`, building the effect that
//! carries out each one. `Matches` decides whether a method belongs here;
//! `CreateEffect` returns `None` when it does not and the built effect when it
//! does.
//!
//! ## What it refuses
//!
//! - A method outside that list: `Matches` compares against literal names, so
//!   no neighbouring RPC method is silently absorbed by this module.

/// matches.
pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"Document.Save" | "Document.SaveAs" => true,

		_ => false,
	}
}

use std::sync::Arc;

use CommonLibrary::{
	Document,
	Document::Provider::Trait as _,
	Environment::Requires::Trait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;
use url::Url;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::str_at,
	MappedEffectType::MappedEffect,
};

/// Creates effect.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"Document.Save" => {
			crate::effect!(run_time, {
				let document_provider:Arc<dyn Document::Provider::Trait> =
					run_time.Environment.Require();

				let uri_str = str_at(&Parameters, 0);

				if uri_str.is_empty() {
					return Err("Document.Save: empty URI (resource not \
					            found)"
						.to_string());
				}

				let uri = Url::parse(uri_str).map_err(|e| {
					format!("Document.Save: invalid URI '{}': {}", uri_str, e)
				})?;

				document_provider
					.SaveDocument(uri)
					.await
					.map(|success| json!(success))
					.map_err(|e| e.to_string())
			})
		},

		"Document.SaveAs" => {
			crate::effect!(run_time, {
				let document_provider:Arc<dyn Document::Provider::Trait> =
					run_time.Environment.Require();

				let original_uri_str = str_at(&Parameters, 0);

				if original_uri_str.is_empty() {
					return Err("Document.SaveAs: empty URI (resource not \
					            found)"
						.to_string());
				}

				let original_uri =
					Url::parse(original_uri_str).map_err(|e| {
						format!(
							"Document.SaveAs: invalid URI '{}': {}",
							original_uri_str, e
						)
					})?;

				let target_uri = Parameters
					.get(1)
					.and_then(Value::as_str)
					.map(Url::parse)
					.transpose()
					.unwrap_or(None);

				document_provider
					.SaveDocumentAs(original_uri, target_uri)
					.await
					.map(|uri_option| json!(uri_option))
					.map_err(|e| e.to_string())
			})
		},

		_ => None,
	}
}
