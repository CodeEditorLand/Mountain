//! # LibraryMountain::RPC::Cocoon::CocoonService::Protocol: generic protocol modules
//!
//! ## Contract
//!
//! - Declares the generic protocol children: `GenericNotification` (generic
//!   notification dispatcher from Mountain to Cocoon), `GenericRequest`
//!   (generic request dispatcher from Cocoon to Mountain),
//!   `SpawnChannelReadPump` (detached inbound channel read pump) and, under
//!   `ReactorSessions`, `ChannelSession` (bounded concurrent read pump).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own dispatch and the
//!   read pump.

/// Generic notification dispatcher from Mountain to Cocoon.
pub mod GenericNotification;

/// Generic request dispatcher from Cocoon to Mountain.
pub mod GenericRequest;

/// Bounded concurrent inbound channel session (`ReactorSessions`).
#[cfg(feature = "ReactorSessions")]
pub mod ChannelSession;

/// Detached inbound channel read pump.
pub mod SpawnChannelReadPump;
