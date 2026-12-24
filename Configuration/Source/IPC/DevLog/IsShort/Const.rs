
use std::sync::OnceLock;


use crate::IPC::DevLog::IsEnabled;


/// Cached result of the `short` trace check.
pub(in crate::IPC::DevLog::IsShort) static Static:OnceLock<bool> = OnceLock::new();
