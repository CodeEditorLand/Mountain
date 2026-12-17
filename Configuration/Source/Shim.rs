//! # Mountain::Shim: deep-hook interception layer
//!
//! ## What this is
//!
//! Deep-hook interception for VS Code engine events at the Rust level, gated
//! behind the `TierShim` env var (default `None`, zero overhead): `Gate`
//! (compile-time tier gate reading `env!("TierShim")`), `NativeBus` and
//! `SwallowMap` (pattern-matching engine for IPC method routing).
//!
//! ## What it refuses
//!
//! - Interception when `TierShim` is unset: the layer is disabled by default.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Gate;

pub mod NativeBus;

pub mod SwallowMap;
