//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::Secrets::ClientRegistrationKey: dynamic-provider client registration key

/// Secret key holding the dynamic provider's `{ authorizationServer,
/// clientId, clientSecret, label }` registration.
pub(in super::super) fn Fn(ProviderID: &str) -> String {
	format!("dynamicAuthProvider:clientRegistration:{}", ProviderID)
}
