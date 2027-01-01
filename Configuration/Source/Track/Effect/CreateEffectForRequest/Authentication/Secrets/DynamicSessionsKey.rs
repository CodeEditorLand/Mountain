//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::Secrets::DynamicSessionsKey: dynamic-provider token array key

/// Secret key holding the dynamic provider's token array for `ClientID`.
pub(in super::super) fn Fn(ProviderID: &str, ClientID: &str) -> String {
	format!("dynamicAuthProvider:sessions:{}:{}", ProviderID, ClientID)
}
