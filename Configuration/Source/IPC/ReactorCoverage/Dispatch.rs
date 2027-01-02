//! # LibraryMountain::IPC::ReactorCoverage::Dispatch: execute a classified fallback route
//!
//! ## Contract
//!
//! - `Fallback::Fn(command, arguments, runtime, handle)` MUST classify the
//!   method through `Plan::Current::Fn()` with `Shape::Flags::Fn(command)` and
//!   dispatch by decision:
//!   - `Native` -> `None` (the existing dispatcher logic continues);
//!   - `Alias(target)` -> `Alias::Fn`;
//!   - `Delegate` -> `Delegate::Fn` (notification fire-and-forget or request
//!     with bounded timeout);
//!   - `DiscardAck` -> `Some(Ok(Value::Null))` through `Discard::Ack`;
//!   - `Generic`/`Unavailable` -> `Unavailable::Fn` (bounded gap record plus
//!     structured error).
//! - `Delegate::Fn` MUST send notifications through
//!   `Vine::Client::Dispatch::SendNotification` without waiting for a
//!   connection or a reply, and requests through
//!   `WaitForClientConnection("cocoon-main", 3000)` when disconnected plus
//!   `SendRequest("cocoon-main", command, payload, 15000)`.
//! - `Alias::Fn` MUST delegate a normalized wire only when the target namespace
//!   is ext-host owned (`Shape::ExtHost::Namespace(target)`), otherwise record
//!   a gap and return a documented structured error naming the original method,
//!   normalized wire and alias target.
//! - `Unavailable::Fn` MUST record the method in `Gap::Ring::Fn()` with the
//!   classification's final route and reason, and return an error naming the
//!   method, route, requested route, reason, confidence, channel, claim,
//!   protocol gap, priority lane and cumulative gap total.
//!
//! ## Limits
//!
//! - No handler is executed for `Native`; the fallback only returns `None`.
//! - The alias target is never re-dispatched through
//!   `MountainIPCInvoke::Fn::Fn`.
//! - Delegate failures return structured errors and are recorded as gaps; only
//!   notifications that cannot be sent because the ext-host is disconnected
//!   receive a fast `Discard::Ack` null acknowledgement.
//! - No per-event task is spawned; notification sends are awaited directly.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Alias;

pub mod Delegate;

pub mod Fallback;

pub mod Notification;

pub mod Unavailable;
