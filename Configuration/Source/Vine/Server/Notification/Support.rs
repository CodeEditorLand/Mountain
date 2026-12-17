//! # Mountain::Vine::Server::Notification::Support: dispatcher helpers
//!
//! ## What this is
//!
//! Support helpers for the notification dispatcher: `UnregisterByHandle` for
//! provider-unregistration arms and `RelayToSky` forwarding events to the Sky
//! IPC bridge; the dispatcher in `MountainVinegRPCService` calls them via
//! `Vine::Server::Notification::Support::*`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   behaviour.
