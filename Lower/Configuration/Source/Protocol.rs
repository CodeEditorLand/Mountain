//! # Protocol: one operation, as the wire paths actually realise it
//!
//! ## Contract
//!
//! - Declares the derivation categories: `Wire` (`Capability`, `Channel`,
//!   `Codec`, `Contract`, `Dispatch`, `Encoding`, `Event`), `Delegation`
//!   (`Delegate`, `Realization`, `Service`, `Stat`) and `Source` (`Feature`,
//!   `FileType`, `Literal`, `Policy`, `Priority`).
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

pub mod Wire;

pub mod Delegation;

pub mod Source;
