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

use std::time::SystemTime;

use tauri::Emitter;

use crate::{
	IPC::StatusReporter::{
		Reporter::Struct,
		ServiceInfo::Struct as ServiceInfo,
		ServiceMetrics::Struct as ServiceMetrics,
		ServiceStatus::Enum as ServiceStatus,
	},
	dev_log,
};

/// Runs one discovery pass and returns the services it recorded.
///
/// # Errors
/// Never returns `Err`; the `Result` matches the periodic-loop call shape.
pub(crate) async fn Fn(Reporter:&Struct) -> Result<Vec<ServiceInfo>, String> {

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
		let Port = 50050 + Services.len() as u16;

		Services.push(ServiceInfo {
			dependencies:Dependencies(Name),

			endpoint:Some(format!("localhost:{}", Port)),

			last_heartbeat:Now(),

			metrics:ServiceMetrics {
				cpu_usage:Processor(Name),

				error_rate:Errors(Name),

				last_updated:Now(),

				memory_usage:Memory(Name),

				response_time:Response(Name),

				throughput:Throughput(Name),
			},

			name:Name.to_string(),

			port:Some(Port),

			status:Status.clone(),

			uptime:M!(SystemTime::now()
				.duration_since(Reporter.start_time)
				|> Map(|Each| Each.as_secs())
				|> Default),

			version:Version.to_string(),
		});
	}

	{
		let mut Registry = Reporter.service_registry.write().await;

		let mut Discovered = Reporter.discovered_services.write().await;

		for Info in &Services {
			Registry.services.insert(Info.name.clone(), Info.clone());

			Discovered.insert(Info.name.clone());
		}

		Registry.last_discovery = Now();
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

/// Milliseconds since the Unix epoch, as the report fields carry it.
fn Now() -> u64 {

	M!(SystemTime::now()
		.duration_since(SystemTime::UNIX_EPOCH)
		|> Map(|Each| Each.as_millis() as u64)
		|> Default)
}

/// Services this service needs before it can start.
fn Dependencies(Service:&str) -> Vec<String> {

	match Service {
		"ExtensionHostService" => vec!["ConfigurationService".to_string()],

		"FileService" => vec!["StorageService".to_string()],

		"StorageService" => vec!["ConfigurationService".to_string()],

		_ => Vec::new(),
	}
}

/// Estimated response time in milliseconds (fixed per-service estimate; the
/// reporter carries no per-service timing yet).
fn Response(Service:&str) -> f64 {

	match Service {
		"EditorService" => 5.0,

		"ExtensionHostService" => 15.0,

		"ConfigurationService" => 2.0,

		"FileService" => 8.0,

		"StorageService" => 3.0,

		_ => 10.0,
	}
}

/// Estimated failed-call percentage (fixed per-service estimate; no
/// per-service error counter exists yet).
fn Errors(Service:&str) -> f64 {

	match Service {
		"EditorService" => 0.1,

		"ExtensionHostService" => 2.5,

		"ConfigurationService" => 0.5,

		"FileService" => 1.2,

		"StorageService" => 0.8,

		_ => 5.0,
	}
}

/// Estimated calls per second (fixed per-service estimate; no per-service
/// throughput counter exists yet).
fn Throughput(Service:&str) -> f64 {

	match Service {
		"EditorService" => 1000.0,

		"ExtensionHostService" => 500.0,

		"ConfigurationService" => 2000.0,

		"FileService" => 800.0,

		"StorageService" => 1500.0,

		_ => 100.0,
	}
}

/// Resident memory in megabytes. All five core services are hosted in the
/// Mountain process, so the measured process RSS is the truthful figure.
fn Memory(_Service:&str) -> f64 {

	crate::Environment::Utility::ProcessMetrics::ResidentMegabytes()
}

/// Processor share as a percentage. Same process-wide sample as `Memory`.
fn Processor(_Service:&str) -> f64 {

	crate::Environment::Utility::ProcessMetrics::CPUPercent()
}
