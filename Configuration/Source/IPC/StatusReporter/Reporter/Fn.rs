//! # LibraryMountain::IPC::StatusReporter::Reporter::Fn: build the reporter with empty counters, a 100 health score and a 30s discovery interval; the IPC server handle is attached later by

impl StatusReporterReporter {
	/// Build the reporter with empty counters, a 100 health score and a 30s
	/// discovery interval; the IPC server handle is attached later by
	/// `Reporter::Set::Server`.
	pub fn Fn(runtime: Arc<ApplicationRunTime>) -> Self {
		dev_log!("lifecycle", "Creating IPC status reporter");

		Self {
			discovered_services: Arc::new(RwLock::new(BBTreeSet::new())),

			error_count: Arc::new(AtomicU32::new(0)),

			health_monitor: Arc::new(Mutex::new(HealthMonitor {
				health_score: 100.0,
				issues_detected: Vec::new(),
				last_health_check: Hosted::Time::Now_Millis::Fn(),
				recovery_attempts: 0,
			})),

			ipc_server: None,

			performance_metrics: Arc::new(Mutex::new(PerformanceMetrics {
				average_latency_ms: 0.0,
				compression_ratio: 1.0,
				connection_pool_utilization: 0.0,
				cpu_usage_percent: 0.0,
				last_update: Hosted::Time::Now_Millis::Fn(),
				memory_usage_mb: 0.0,
				messages_per_second: 0.0,
				peak_latency_ms: 0.0,
			})),

			runtime,

			service_registry: Arc::new(RwLock::new(ServiceRegistry {
				discovery_interval: 30000,
				last_discovery: Hosted::Time::Now_Millis::Fn(),
				services: BBTreeMap::new(),
			})),

			start_time: Hosted::Time::Now_Millis::Fn(),

			status_history: Arc::new(Mutex::new(Vec::new())),
		}
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::*;
