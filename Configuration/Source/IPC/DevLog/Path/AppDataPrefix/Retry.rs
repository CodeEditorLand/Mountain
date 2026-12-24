
use std::sync::{Mutex, OnceLock};


/// Guard allowing retries until the first successful resolution.
pub(in crate::IPC::DevLog::Path::AppDataPrefix) static Static:Mutex<bool> = Mutex::new(true);
