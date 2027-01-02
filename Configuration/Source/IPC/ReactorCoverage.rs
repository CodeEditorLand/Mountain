//! # LibraryMountain::IPC::ReactorCoverage: runtime VS Code surface coverage proactor
//!
//! ## Contract
//!
//! - Opt-in slice behind the `ReactorCoverage` feature: classifies an IPC
//!   method that reached the unknown-command `Fallback` of
//!   `WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke` against a
//!   runtime `Reactor::Coverage::CoveragePlan` built from existing tables.
//! - `Rules::Build::Fn()` MUST derive rules read-only from
//!   `Common::IPC::Channel::Enum` (known wire + `Priority`),
//!   `Common::IPC::Channel::Route::{Alias, Predicate, Tier, Swallow}`,
//!   `crate::EffectClaims` (method -> domain claims), `crate::Generated::RPC`
//!   (generated RPC method/dispatch/gap rows, behind `Surface_Generated`) and
//!   `crate::IPC::CommandDescriptor::File` (behind `ReactorCommands`). The only
//!   explicit tables are `Shape::Claim::Ext_Host_Domains()`,
//!   `Shape::ExtHost::TIER_CAPABILITIES` and `Rules::Discard`; notification
//!   names are classified by the single owner `IPC::Notification::Fn` (via
//!   `Shape::IsNotification`).
//! - `Plan::Current::Fn()` MUST build the process-wide plan once from
//!   `Rules::Build::Fn()` and `Plan::Available::Fn()`.
//! - `Dispatch::Fallback::Fn(command, arguments, runtime, handle)` MUST
//!   classify the method and:
//!   - return `None` for `Native` so the existing dispatcher logic continues
//!     (the fallback never claims a native arm that already ran);
//!   - handle `Alias(target)` by delegating the normalized wire when the target
//!     namespace is ext-host owned, otherwise return a documented structured
//!     error naming the alias target (the full dispatcher is not re-entered
//!     from inside its own fallback);
//!   - handle `Delegate` by sending notifications fire-and-forget through
//!     `Vine::Client::Dispatch::SendNotification` (no request round-trip, no
//!     connection wait) and requests through `WaitForClientConnection` +
//!     `SendRequest` with a bounded timeout;
//!   - handle `DiscardAck` with a fast `Discard::Ack` null acknowledgement for
//!     explicit discard rows only;
//!   - handle `Unavailable` (and any uncovered `Generic`) by recording the
//!     method in the bounded `Gap::Ring` and returning a structured error
//!     naming method, route, reason, channel, claim, protocol gap and priority.
//! - `Gap::Ring::Fn()` MUST be a process-wide bounded gap registry
//!   (`Gap::Capacity::Const`, 128 distinct methods).
//!
//! ## Limits
//!
//! - Only the Wind IPC `Fallback` block is hooked; RPC generic request and
//!   notification dispatchers keep their existing `Passthrough` behavior.
//! - The alias target is never re-dispatched through
//!   `MountainIPCInvoke::Fn::Fn`; only ext-host-owned targets are delegated,
//!   other aliases return a structured error.
//! - Generic proxying is not implemented: no rule selects `Decision::Generic`
//!   and `"generic"` is not listed as an available implementation.
//! - Notifications are sent by awaiting the non-blocking Vine notification send
//!   directly; no unbounded task is spawned per event.
//! - A delegate failure returns a structured error and is recorded as a gap; it
//!   is never silently answered with `null` for a request.
//! - surface rows are matched only for generated RPC command spellings
//!   (`ExtHostRPC/...`, `<Shape>.$method`, `$method`, or a bare method name) so
//!   ordinary Wind wires are not misclassified by bare method names.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Dispatch;

pub mod Gap;

pub mod Plan;

pub mod Protocol;

pub mod Rules;

pub mod Shape;

#[cfg(test)]
mod Test;
