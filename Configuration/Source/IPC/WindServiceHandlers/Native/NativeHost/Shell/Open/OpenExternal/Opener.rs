//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Opener: external URI opener selection
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one opener step.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each step.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod OpenerCandidatesOf;

pub mod EvaluateOpener;

pub mod ChooseOpener;
