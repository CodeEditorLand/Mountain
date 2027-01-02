//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Support::KindInvocation: Kind_Invocation

/// Build one invocation for a derived provider method.
pub fn Fn(kind: ProviderType::DTOProviderType, method: &str) -> Invocation {
	Invocation {
		kind,

		method: method.to_string(),

		sidecar: "cocoon-main".to_string(),

		handle: 7,

		arguments: vec![json!(7), json!("file:///workspace/main.rs")],

		request_id: None,
	}
}

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::json;

use crate::Environment::Language::ReactorProviders::Proactor::Invocation::Invocation;
