//! # Protocol::Wire::Capability: what a registration actually represents upstream
//!
//! ## Contract
//!
//! - `Fn::Fn(<Editor>, <Provider>) -> Result<Vec<Struct::WireCapability>,
//!   Vec<String>>`: reads `Surface::Const` under `<Editor>` and returns one row
//!   per registration with its wire name, kind, upstream method and `path:line`
//!   evidence.
//! - `Parameter::Fn(<Editor>, <Method>) -> Result<Vec<String>, Vec<String>>`:
//!   reads the parameter names one surface method declares.
//! - `MUST` report `API` and `Evidence` only when one exact candidate or one
//!   candidate match is found; ambiguity leaves both `None`.
//! - Refuses an unreadable surface or a method not on it with `Err` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not resolve an ambiguous provider kind by naming convention; it
//!   leaves the answer unresolved.
//! - Does not verify that the upstream method is actually called by the
//!   provider or that its types match.
//! - `Parameter` reads a single line up to the first `)` and does not parse a
//!   multi-line signature.
//!
//! Because: a wire name locates Mountain's handler, not the upstream
//! capability; the capability has to be read from the pinned Editor source.

pub mod Surface;

pub mod Struct;

pub mod Fn;

pub mod Parameter;

mod Parse;
