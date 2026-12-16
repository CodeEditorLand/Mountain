//! # Reporter::Read::Registry: the service registry
//!
//! ## What this is
//!
//! The full `ServiceRegistry::Struct` that `Reporter::Discover::Service` last
//! wrote.
//!
//! ## What it refuses
//!
//! - A live read guard: the caller gets a copy, so no guard escapes the call.

use crate::IPC::StatusReporter::{
	Reporter::Struct,
	ServiceRegistry::Struct as ServiceRegistry,
};

pub(crate) async fn Fn(Reporter:&Struct) -> Result<ServiceRegistry, String> {
	let Registry = Reporter.service_registry.read().await;

	Ok(Registry.clone())
}
