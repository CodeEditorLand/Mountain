//! # LibraryMountain::IPC: inter-process communication
//!
//! ## Contract
//!
//! - Declares the IPC surface: `Common`, `TauriIPCServer`, `ChannelServer`,
//!   `AdvancedFeatures`, `Cancellation`, `ConfigurationBridge`,
//!   `StatusReporter`, `WindAdvancedSync`, `WindServiceAdapters`, `DevLog`,
//!   `SkyEmit`, `Generated`, `WindServiceHandlers` and (behind
//!   `ReactorCommands`/`ReactorDomainCommands`) `CommandRuntime`.
//! - `Cancellation` owns the correlation-id cooperative cancellation shared by
//!   the invoke path (`mountain_ipc_invoke`) and the envelope path
//!   (`mountain_ipc_receive_message`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their surfaces.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Common;

pub mod TauriIPCServer;

/// R5 vanilla `ChannelServer` over the `MountainChannelFrame` wire contract.
#[cfg(feature = "RouteIPC")]
pub mod ChannelServer;

pub mod AdvancedFeatures;

/// Correlation-id based cooperative cancellation shared by the invoke path
/// (`mountain_ipc_invoke`) and the envelope path
/// (`mountain_ipc_receive_message`).
pub mod Cancellation;

pub mod ConfigurationBridge;

pub mod StatusReporter;

pub mod WindAdvancedSync;

pub mod WindServiceAdapters;

#[macro_use]
pub mod DevLog;

pub mod SkyEmit;

/// The one notification-versus-request heuristic every IPC consumer shares.
pub mod Notification;

/// Maintain Codegen Sync generated IPC registry tables (handler registry and
/// discard vocabulary); compiled so the generated rows are absorbed by the
/// Mountain module tree.
pub mod Generated;

pub mod WindServiceHandlers;

/// Opt-in typed command descriptors and completion-driven file proactor.
#[cfg(any(feature = "ReactorCommands", feature = "ReactorDomainCommands"))]
pub mod CommandRuntime;

#[cfg(any(feature = "ReactorCommands", feature = "ReactorDomainCommands"))]
pub mod CommandDescriptor;

#[cfg(any(feature = "ReactorCommands", feature = "ReactorDomainCommands"))]
pub mod ReactorDescriptor;

/// Opt-in runtime surface coverage proactor and adaptive fallbacks.
#[cfg(feature = "ReactorCoverage")]
pub mod ReactorCoverage;

/// Opt-in semantic routing catalog, parity observations and generated checks.
#[cfg(feature = "ReactorParity")]
pub mod ReactorParity;

/// Opt-in canonical schema plane compiled from Rest facts and generated tables.
#[cfg(feature = "ReactorSchema")]
pub mod ReactorSchema;

/// Opt-in behavioural conformance suites and parity certificates.
#[cfg(feature = "ReactorConformance")]
pub mod ReactorConformance;

/// Opt-in typed value codecs derived from canonical schema signatures.
#[cfg(feature = "ReactorCodecs")]
pub mod ReactorCodecs;

/// Opt-in native-arm parity observations and outcome accounting.
#[cfg(feature = "ReactorObservation")]
pub mod ReactorObservation;


/// Opt-in single-owner notification/progress actor with coalescing, dedup,
/// lazy expiry, cancellation and bounded history.
#[cfg(feature = "ReactorNotificationProgress")]
pub mod NotificationProgress;
