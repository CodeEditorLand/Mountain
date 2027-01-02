//! # LibraryMountain::RunTime::Lifecycle: one typed reload/restart lifecycle owner
//!
//! ## Contract
//!
//! - Owns the single typed state machine for the five product reload/restart
//!   flows: window reload, extension-host restart, DebugService reload, update
//!   restart and workspace reload (`Flow`).
//! - Every flow executes a strictly ordered subset of the canonical phases
//!   `Quiesce` -> `Save_Persistence` -> `Stop_Process_Supervisor` ->
//!   `Release_Session_Scope` -> `Start` -> `Readiness` -> `Restore`
//!   (`Phase::ALL`); `Flow::Phases` is the authored plan per flow and no flow
//!   can skip backwards, reorder or invent a phase at runtime.
//! - `Machine` is the pure transition owner: `Begin` starts a new generation,
//!   `Complete` advances only the current planned phase, `Fail` settles the run
//!   as terminal `Failed`, and stale-generation, out-of-order, skipped and
//!   post-terminal events are refused with typed `Refusal` values. `Run` binds
//!   the current generation for one call site. `History` is a bounded
//!   `HISTORY_CAPACITY`-record transition ledger with monotonic `Sequence`.
//! - The flow orchestrators consume the completed shared owners:
//!   `Hosted::Persistence::Store::Flush_All` (through
//!   `ApplicationState::Internal::Persistence::MementoStore::Flush_All`) for
//!   `Save_Persistence`, `Hosted::Platform::Process::Supervisor::Runtime::{
//!   Control::Stop::Fn, Control::Stop_All::Fn, Handle::Wait_Ready}` for the
//!   process-supervisor stop and readiness phases, `Hosted::SessionScope::SessionScope`
//!   owners through
//!   `ProcessManagement::CocoonManagement::Lifecycle::{StopProcessSupervisor,
//!   ReleaseSessionScope}` for the session release phase, and the existing
//!   `InitializeCocoon`/`LaunchAndManageCocoonSideCar` start owner.
//! - The readiness phase is the process-side authority for the renderer's
//!   `Common/TypeScript/Function/CoordinateReadiness.ts` gate: the final
//!   `Restore`/ready event is emitted only after `Readiness` completes, so a
//!   readiness gate that queues on the reload events observes them in order.
//!
//! ## Limits
//!
//! - The state machine is pure and synchronous; each flow orchestrator owns its
//!   own async effects and maps a refused transition to its existing error/log
//!   contract.
//! - `Debug_Service_Reload` omits `Release_Session_Scope` because its start
//!   owner (`LaunchAndManageCocoonSideCar`) releases the extension-host session
//!   before spawning the next generation; releasing after the new host is
//!   visible would erase fresh state.
//! - `Update_Restart` omits `Readiness` and `Restore`: `Start` calls
//!   `AppHandle::restart()` and the next boot owns them.

#[path = "Lifecycle/Event.rs"]
mod Event_Impl;

pub use Event_Impl::Event;

#[path = "Lifecycle/Flow.rs"]
mod Flow_Impl;

pub use Flow_Impl::Flow;

#[path = "Lifecycle/Machine.rs"]
mod Machine_Impl;

pub use Machine_Impl::{HISTORY_CAPACITY, Machine};

#[path = "Lifecycle/Phase.rs"]
mod Phase_Impl;

pub use Phase_Impl::Phase;

#[path = "Lifecycle/Record.rs"]
mod Record_Impl;

pub use Record_Impl::Record;

#[path = "Lifecycle/Refusal.rs"]
mod Refusal_Impl;

pub use Refusal_Impl::Refusal;

#[path = "Lifecycle/Run.rs"]
mod Run_Impl;

pub use Run_Impl::Run;

#[path = "Lifecycle/Snapshot.rs"]
mod Snapshot_Impl;

pub use Snapshot_Impl::Snapshot;

#[path = "Lifecycle/State.rs"]
mod State_Impl;

pub use State_Impl::State;

#[path = "Lifecycle/Window_Reload.rs"]
pub mod Window_Reload;

#[path = "Lifecycle/Extension_Host_Restart.rs"]
pub mod Extension_Host_Restart;

#[path = "Lifecycle/Update_Restart.rs"]
pub mod Update_Restart;

#[path = "Lifecycle/Workspace_Reload.rs"]
pub mod Workspace_Reload;

#[cfg(test)]
#[path = "Lifecycle/Test.rs"]
mod Test;
