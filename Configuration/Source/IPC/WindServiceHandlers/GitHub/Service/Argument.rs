//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Argument: GitHub request argument reads
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one argument read.
//! - `FieldText::Fn` reads a string field of a JSON object; `ClientIDOf::Fn`
//!   reads the caller-generated `clientId` of request arguments.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each read.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod FieldText;

pub mod ClientIDOf;
