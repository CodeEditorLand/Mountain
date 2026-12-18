//! # Mountain::IPC::WindServiceHandlers::Git: local Git handlers
//!
//! ## What this is
//!
//! Local Git subprocess handlers mirroring stock VS Code's `ILocalGitService`
//! plus `HandleExec` (arbitrary argv), `HandlePush` (the push the extension's
//! own flow does not cover) and `HandleIsAvailable` (cached probe);
//! long-running entry points take an `operationID`, register the spawned PID in
//! `Shared::RunningProcesses` and `HandleCancel` SIGTERMs/`taskkill`s it. It
//! declares `HandleCancel`, `HandleCheckout`, `HandleClone`, `HandleExec`,
//! `HandleFetch`, `HandleIsAvailable`, `HandlePull`, `HandlePush`,
//! `HandleRevListCount`, `HandleRevParse`, `Router` and private `Shared`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   operation.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod HandleCancel;

pub mod HandleCheckout;

pub mod HandleClone;

pub mod HandleExec;

pub mod HandleFetch;

pub mod HandleIsAvailable;

pub mod HandlePull;

pub mod HandlePush;

pub mod HandleRevListCount;

pub mod HandleRevParse;

pub mod Router;

pub(crate) mod Shared;
