//! # StartupTime::Get: read the bind instant
//!
//! ## What this is
//!
//! The stored startup time, for `dns_get_server_info`.
//!
//! ## What it refuses
//!
//! - A panic on absence: an unset cell reads `unknown`, so a query before the
//!   bind answers rather than aborting.

use super::Const;

pub(crate) fn Fn() -> String {
	Const.get().cloned().unwrap_or_else(|| "unknown".to_string())
}
