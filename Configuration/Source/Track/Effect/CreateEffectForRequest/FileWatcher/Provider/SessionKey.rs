//! # CreateEffectForRequest::FileWatcher::Provider::SessionKey: ext-host session map key

/// Canonical map key for one ext-host session (`f64` bit pattern).
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) fn Fn(
	Session: f64,
) -> String {
	format!("{:016x}", Session.to_bits())
}
