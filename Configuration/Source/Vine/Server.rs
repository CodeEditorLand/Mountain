//! # Mountain::Vine::Server: gRPC server
//!
//! ## What this is
//!
//! Mountain gRPC server for incoming connections from sidecars like Cocoon:
//! `MountainVinegRPCService` handles sidecar-to-Mountain calls and
//! `VineHostImpl` the host side, with `Initialize` spawning servers as
//! background tasks and `Notification` holding one atom per Cocoon-to-Mountain
//! notification; security relies on 4 MB request limits, method whitelisting
//! and safe error messages.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own the
//!   server.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Server initialization and startup.
pub mod Initialize;

/// MountainService implementation (handles Cocoon → Mountain calls).
pub mod MountainVinegRPCService;

/// Vine host implementation.
pub mod VineHostImpl;

/// Cocoon-to-Mountain notification atoms. One handler per file so the
/// dispatcher stays a thin match; each wire method lives at
/// `Vine::Server::Notification::<Atom>::<Atom>` for grep-friendly
/// navigation.
pub mod Notification;
