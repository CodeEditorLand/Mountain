//! # Mountain::Binary::Build::PostHogPlugin: debug analytics
//!
//! ## What this is
//!
//! Debug-only PostHog analytics integration capturing lifecycle events, IPC
//! commands and errors during dev runs, compile-time gated to
//! `cfg(debug_assertions)` so release builds drop the entire stack. It declares
//! `CaptureError`, `CaptureEvent`, `CaptureHandler`, `CaptureIPC`,
//! `HydrateRuntimeEnvironment`, `Initialize` and the module-private
//! `CaptureAllowed` (`debug_assertions` && `Report != off`), `Client`
//! (singleton), `Constants` (baked from `.env.Land.PostHog`) and `DistinctID`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   emitter.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CaptureError;

pub mod CaptureEvent;

pub mod CaptureHandler;

pub mod CaptureIPC;

pub mod HydrateRuntimeEnvironment;

pub mod Initialize;

pub(crate) mod CaptureAllowed;

pub(crate) mod Client;

pub(crate) mod Constants;

pub(crate) mod DistinctID;
