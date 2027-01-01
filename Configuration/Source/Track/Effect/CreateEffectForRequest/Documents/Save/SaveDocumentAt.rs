//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Documents::Save::SaveDocumentAt: save a document through the provider
//!
//! ## Contract
//!
//! - `Fn(&Arc<ApplicationRunTime>, URL) -> Result<Value, String>`: saves the
//!   document at `URI` through the document provider.
//!
//! ## Limits
//!
//! - Does not resolve or create target documents; the provider owns saving.

/// Saves the document at `URI` through the document provider.
pub(in super::super) async fn Fn(
	run_time: &std::sync::Arc<
		crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime,
	>,

	URI: Url,
) -> Result<Value, String> {
	let document_provider: Arc<dyn Document::Provider::DocumentProviderTrait> =
		run_time.Environment.Require();

	M!(document_provider
		.SaveDocument(URI)
		.await
		.map(|success| json!(success))
		|> Text)
}

use std::sync::Arc;

use Common::{
	Document,
	Document::Provider::DocumentProviderTrait as _,
	Environment::Requires::EnvironmentRequires as _,
};
use serde_json::{Value, json};
use url::Url;
