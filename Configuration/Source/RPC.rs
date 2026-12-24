//! # LibraryMountain::RPC: gRPC services
//!
//! ## Contract
//!
//! - Declares four category routers and re-exports each so `RPC::<Name>` keeps
//!   naming every service module directly:
//!   - `Cocoon`: `CocoonService` (the tonic gRPC server the extension host
//!     connects to; compiled with `RouteCocoon`).
//!   - `Generated`: `Dispatch` (the adapter classifying surfaces against
//!     `Generated::RPC` into `Handler`, `Gap` and `Discard` outcomes),
//!     `Family` (the generic `ExtHostRPC/<Shape>/$method` tile) and `Gate`
//!     (the route gate checking all 565 dispatch rows, the 3 explicit gap
//!     shapes, `Passthrough` classification and silent nulls).
//!   - `Legacy`: `Debug` (`debug-protocol`), `Processes` (`child-processes`)
//!     and `SCM` (`scm-support`).
//!   - `Service`: `Commands`, `Configuration`, `EchoAction`, `Telemetry`,
//!     `Terminals` (`terminals`), `Vine`, `Windows` (`grove`/`cocoon`) and
//!     `Workspace`.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own service.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// The tonic Cocoon extension-host service.
pub mod Cocoon;

/// Generated RPC surface classification, family tile and route gate.
pub mod Generated;

/// Legacy typed RPC placeholders kept for feature-flag compilation.
pub mod Legacy;

/// Command, configuration, telemetry, terminal, Vine, window and workspace
/// services.
pub mod Service;

pub use Cocoon::*;

pub use Generated::*;

pub use Legacy::*;

pub use Service::*;
