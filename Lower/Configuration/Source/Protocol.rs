//! # Protocol: one operation, as the wire paths actually realise it
//!
//! ## Contract
//!
//! - Declares the derivation children: `Capability`, `Channel`, `Codec`,
//!   `Contract`, `Delegate`, `Dispatch`, `Encoding`, `Event`, `FileType`,
//!   `Feature`, `Literal`, `Policy`, `Priority`, `Realization`, `Service` and
//!   `Stat`.
//! - `MUST NOT` hold a definition of its own: this is a schema index.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their
//!   derivations.
//!
//! Because: the four `FileSystem.Stat` realisations differ in link policy,
//! authority checks and response shape, so the matrix is derived rather than
//! assumed.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

/// One method of the Cocoon service and its delegation shape.
pub mod Delegate;

/// Channels the Mountain IPC dispatch match actually names.
pub mod Dispatch;

/// Upstream capability identity of each language-provider wire.
pub mod Capability;

/// Common channel namespace and Mountain's Track intersection.
pub mod Channel;

/// Keys one handler reads from the wire.
pub mod Codec;

/// Mountain wires compared with Cocoon's declared wires.
pub mod Contract;

/// Keys the `IStat` encoder emits.
pub mod Encoding;

/// Emitted event names against the declared registry.
pub mod Event;

/// The `IStat` type bits, read from their declaration.
pub mod FileType;

/// Declared Cargo features against the ones the source tests.
pub mod Feature;

/// Every static value in one file, with its owner.
pub mod Literal;

/// Numeric values that govern runtime behaviour.
pub mod Policy;

/// Method lanes read from their table.
pub mod Priority;

/// One implementation of one operation.
pub mod Realization;

/// The Cocoon service delegation surface.
pub mod Service;

/// The four realisations of `FileSystem.Stat`.
pub mod Stat;
