//! # LibraryMountain::Environment::Interface::WebviewProvider::Runtime::OfflineScript: content-script event evaluated when offline mode changes
//!
//! The offline content-script event has two build-time bound variants: the
//! build script (`Build/Scripts.rs`) binds `__LAND_OFFLINE__` through the
//! shared `Syntactic::TypeScript::Bind` pass once, so the runtime only selects
//! the embedded string.

/// Content-script event evaluated when offline mode changes.
pub(crate) fn Fn(Offline: bool) -> String {
	match Offline {
		true => Bound_True.to_string(),

		false => Bound_False.to_string(),
	}
}

/// The pre-bound `__LAND_OFFLINE__ = true` event script.
const Bound_True: &str =
	Script!("Environment/Interface/WebviewProvider/Runtime/OfflineScript.true");

/// The pre-bound `__LAND_OFFLINE__ = false` event script.
const Bound_False: &str = Script!(
	"Environment/Interface/WebviewProvider/Runtime/OfflineScript.false"
);
