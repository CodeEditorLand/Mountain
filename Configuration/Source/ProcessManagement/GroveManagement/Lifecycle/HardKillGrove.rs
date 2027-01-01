//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle::HardKillGrove: force-kill Grove

use crate::ProcessManagement::CocoonManagement::Lifecycle::StopProcessSupervisor;

use crate::ProcessManagement::CocoonManagement::Lifecycle::ReleaseSessionScope;

/// Force-terminates the supervised Grove child after shutdown through the ordered
/// StopProcessSupervisor then ReleaseSessionScope phase actions.
pub async fn Fn() {

    crate::dev_log!("grove", "[GroveManagement] Hard-killing Grove sidecar...");

    StopProcessSupervisor::Fn().await;

    ReleaseSessionScope::Fn();

    crate::ProcessManagement::GroveManagement::State::ClearGrovePID();

    crate::dev_log!("grove", "[GroveManagement] Grove sidecar hard-killed");
}
