//! # Mountain::Binary::IPC::ProcessCommand: ProcessPolyfill bridge
//!
//! ## What this is
//!
//! Tauri commands invoked by Wind's `ProcessPolyfill`: `Path` (exec path),
//! `Platform` (`darwin`/`win32`/`linux`), `Architecture` (CPU arch), `Process`
//! (PID), `Environment` (full env map) and `Memory` (`{private, shared,
//! residentSet}`); snake_case function names are the wire identifiers so
//! renderer `process.*` imports keep working.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own probes.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Architecture;

pub mod Path;

pub mod Memory;

pub mod Process;

pub mod Platform;

pub mod Environment;
