//! # LibraryMountain::RPC::ReactorRPC: inbound ext-host RPC safety and proactor routing
//!
//! ## Contract
//!
//! - Inbound ext-host requests and notifications are classified and observed
//!   without bouncing a method back to the extension host that sent it.
//! - `Classify::Request` / `Classify::Notification` classify a method as
//!   `Dispatched`, `Handler`, `Known`, `Gap` or `Unknown` from the explicit
//!   dispatcher outcome plus compiled Generated RPC tables
//!   (`Surface_Generated`), generated `EffectClaims` and the canonical schema
//!   (`ReactorSchema`).
//! - `Observe::Shared` owns bounded request and notification
//!   `Reactor::Routing::Ledger`s and one bounded `Reactor::Coverage::GapRing`;
//!   every recorded outcome updates the matching ledger and gap/unknown
//!   outcomes also update the gap ring. `Snapshot::Fn` returns the diagnostics
//!   snapshot.
//! - `Request::Finish` observes a dispatched generic request, preserves
//!   existing structured `-32601`/`-32000` errors, and converts a silent
//!   null/empty success for an unknown or generated-gap method into a
//!   structured JSON-RPC error.
//! - `Notification::Delivered` / `Degraded` / `Unknown` / `StateChanging`
//!   account for notification outcomes; `StateChanging` propagates a handler
//!   failure as a gRPC `Status` error and records the failed outcome instead of
//!   discarding it.
//! - `MUST NOT` route an inbound method back to the extension host: the layer
//!   only classifies, observes and rewrites local outcomes.
//!
//! ## Limits
//!
//! - Opt-in behind `ReactorRPC`; existing default dispatchers remain unchanged.
//! - Classification is by method name and dispatcher outcome only; it does not
//!   inspect arguments or execute handlers.
//! - Generated RPC facts are compiled only with `Surface_Generated`, canonical
//!   schema lookups only with `ReactorSchema`.
//! - The ledgers and gap ring are in-process, non-durable and bounded; evicted
//!   surfaces lose per-method counts while cumulative counters remain.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Capacity;

pub mod Classify;

pub mod Observe;

pub mod Snapshot;

pub mod Request;

pub mod Notification;

#[cfg(test)]
mod Test;
