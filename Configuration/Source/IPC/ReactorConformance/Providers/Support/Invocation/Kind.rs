//! # LibraryMountain::IPC::ReactorConformance::Providers::Support::Invocation::Kind: provider-kind invocation fixture
//!
//! ## Contract
//!
//! - `Fn(Kind, Method)` builds a provider-kind `Invocation` for sidecar
//!   `cocoon-main`, handle 7, arguments `[7, "file:///workspace/main.rs"]` and
//!   no request id.
//!
//! ## Limits
//!
//! - Fixed fixture values only; no real extension-host handle or request.

/// Builds one provider-kind invocation for a derived method.
pub fn Fn(Kind: ProviderType::DTOProviderType, Method: &str) -> Invocation {
	Invocation {
		kind: Kind,

		method: Method.to_string(),

		sidecar: "cocoon-main".to_string(),

		handle: 7,

		arguments: vec![json!(7), json!("file:///workspace/main.rs")],

		request_id: None,
	}
}

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::json;

use crate::Environment::Language::ReactorProviders::Proactor::Invocation::Invocation;
