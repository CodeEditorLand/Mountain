//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle::HardKillGrove: force-kill Grove

/// Force-terminates the supervised Grove child after shutdown through the ordered shared
/// Stop_And_Log then Release_Session_Scope phase actions.
pub async fn Fn() {
	crate::dev_log!("grove", "[GroveManagement] Hard-killing Grove sidecar...");

	crate::ProcessManagement::Sidecar::Stop_And_Log::Fn(
		crate::ProcessManagement::Sidecar::Kind::Kind::Grove,
	)
	.await;

	crate::ProcessManagement::Sidecar::Release_Session_Scope::Fn();

	crate::dev_log!("grove", "[GroveManagement] Grove sidecar hard-killed");
}
