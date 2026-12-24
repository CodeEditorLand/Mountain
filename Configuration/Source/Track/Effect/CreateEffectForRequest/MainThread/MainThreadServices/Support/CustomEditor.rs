//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::CustomEditor: custom-editor relay argument readers
//!
//! ## Contract
//!
//! - `CustomEditorParameterAt::Fn(&Value, usize, &str) -> Value`: reads a
//!   custom-editor relay argument by array position or named key.
//! - `CustomEditorIntAt::Fn(&Value, usize, &str) -> i64`: reads a
//!   custom-editor relay argument as an integer.
//! - `CustomEditorResourceParameterAt::Fn(&Value, usize) -> Value`: reads a
//!   custom-editor resource argument (`resource`, `resourceComponents` or
//!   `uri`) by array position or named key.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Relay argument reader.
#[path = "CustomEditor/CustomEditorParameterAt.rs"]
pub mod CustomEditorParameterAt;

/// Relay integer reader.
#[path = "CustomEditor/CustomEditorIntAt.rs"]
pub mod CustomEditorIntAt;

/// Relay resource reader.
#[path = "CustomEditor/CustomEditorResourceParameterAt.rs"]
pub mod CustomEditorResourceParameterAt;
