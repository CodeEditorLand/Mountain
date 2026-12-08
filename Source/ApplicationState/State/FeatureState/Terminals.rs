//! Terminal instance state. Tracks active terminal instances by terminal ID,
//! storing process metadata and I/O state.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Terminal state container.
pub mod TerminalState;
