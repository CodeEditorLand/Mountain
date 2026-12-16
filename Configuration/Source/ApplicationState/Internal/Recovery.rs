//! State validation, error recovery with exponential backoff, and
//! timeout-protected state operations.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// State recovery with validation, backoff, and timeout.
pub mod RecoverState;
