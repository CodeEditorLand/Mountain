//! # Reporter::Read::Service: one discovered service
//!
//! ## What this is
//!
//! One `ServiceInfo::Struct` by name, if `Reporter::Discover::Service` has
//! recorded it.
//!
//! ## What it refuses
//!
//! - A live read guard: the caller gets a copy, so no guard escapes the call.

use crate::IPC::StatusReporter::{
	Reporter::Struct,
	ServiceInfo::Struct as ServiceInfo,
};

pub(crate) async fn Fn(
	Reporter:&Struct,

	ServiceName:&str,
) -> Result<Option<ServiceInfo>, String> {
	let Registry = Reporter.service_registry.read().await;

	Ok(Registry.services.get(ServiceName).cloned())
}
