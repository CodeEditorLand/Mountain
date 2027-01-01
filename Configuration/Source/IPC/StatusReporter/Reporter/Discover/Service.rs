//! # LibraryMountain::IPC::StatusReporter::Reporter::Discover::Service: discovery pass
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<Vec<ServiceInfo>, String>`: measures the five core
//!   services (`EditorService`, `ExtensionHostService`, `ConfigurationService`,
//!   `FileService`, `StorageService`), writes `service_registry` and
//!   `discovered_services`, emits `mountain_service_discovery` and returns the
//!   measured list.
//! - `MUST` release both write guards before the emit (mechanism: the guards
//!   live in an inner block that ends before `emit`).
//! - `MUST NOT` fail the pass on an emit error; the error is logged and the
//!   list is returned (mechanism: `match` on `emit` logs the `Err` arm).
//!
//! ## Limits
//!
//! - `response_time`, `error_rate` and `throughput` are fixed per-service
//!   estimates; `memory_usage` and `cpu_usage` are process-wide samples.
//! - Always returns `Ok`; the `Result` matches the loop caller's call shape.
//!
//! Because: the `for` over the five core services pushes into the list whose
//! length also assigns each port, which a combinator would obscure.
//!
//! Implementation detail: `Now`, `Dependencies`, `Response`, `Errors`,
//! `Throughput`, `Memory` and `Processor` are read by `Fn` alone, so they stay
//! here rather than taking an address of their own.

/// Runs one discovery pass and returns the services it recorded.
///
/// # Errors
/// Never returns `Err`; the `Result` matches the periodic-loop call shape.
pub(crate) async fn Fn(
	Reporter: &StatusReporterReporter,
) -> Result<Vec<ServiceInfo>, String> {
	dev_log!("lifecycle", "Starting service discovery");

	let mut Services = Vec::new();

	let Core = vec![
		("EditorService", "1.0.0", ServiceStatus::Running),
		("ExtensionHostService", "1.0.0", ServiceStatus::Running),
		("ConfigurationService", "1.0.0", ServiceStatus::Running),
		("FileService", "1.0.0", ServiceStatus::Running),
		("StorageService", "1.0.0", ServiceStatus::Running),
	];

	for (Name, Version, Status) in Core {
		let Port = Common::Generated::Endpoint::GrovegRPC_DefaultPort
			+ Services.len() as u16;

		Services.push(ServiceInfo {
			dependencies: Dependencies::Fn(Name),

			endpoint: Some(format!("localhost:{}", Port)),

			last_heartbeat: Now::Fn(),

			metrics: ServiceMetrics {
				cpu_usage: Processor::Fn(Name),

				error_rate: Errors::Fn(Name),

				last_updated: Now::Fn(),

				memory_usage: Memory::Fn(Name),

				response_time: Response::Fn(Name),

				throughput: Throughput::Fn(Name),
			},

			name: Name.to_string(),

			port: Some(Port),

			status: Status.clone(),

			uptime: Hosted::Time::Now_Millis::Fn()
				.checked_sub(Reporter.start_time)
				.map(|Each| Each / 1000)
				.unwrap_or(0),

			version: Version.to_string(),
		});
	}

	{
		let mut Registry = Reporter.service_registry.write().await;

		let mut Discovered = Reporter.discovered_services.write().await;

		for Info in &Services {
			Registry.services.insert(Info.name.clone(), Info.clone());

			Discovered.insert(Info.name.clone());
		}

		Registry.last_discovery = Now::Fn();
	}

	dev_log!(
		"lifecycle",
		"[StatusReporter] Service discovery completed: {} services found",
		Services.len()
	);

	match Reporter
		.runtime
		.Environment
		.ApplicationHandle
		.emit("mountain_service_discovery", &Services)
	{
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"error: [StatusReporter] Failed to emit service discovery \
				 event: {}",
				Error
			);
		},
	}

	Ok(Services)
}

pub mod Now;

pub mod Dependencies;

pub mod Response;

pub mod Errors;

pub mod Throughput;

pub mod Memory;

pub mod Processor;

use tauri::Emitter;

use crate::{
	IPC::StatusReporter::{
		Reporter::StatusReporterReporter,
		ServiceInfo::HealthServiceInfoRow as ServiceInfo,
		ServiceMetrics::HealthServiceMetrics as ServiceMetrics,
		ServiceStatus::HealthServiceStatus as ServiceStatus,
	},
	dev_log,
};
