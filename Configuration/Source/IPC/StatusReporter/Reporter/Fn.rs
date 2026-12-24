use super::*;

impl Struct {

	/// Build the reporter with empty counters, a 100 health score and a 30s
	/// discovery interval; the IPC server handle is attached later by
	/// `Reporter::Set::Server`.
	pub fn Fn(runtime:Arc<ApplicationRunTime>) -> Self {
		dev_log!("lifecycle", "Creating IPC status reporter");

		Self {
			discovered_services:Arc::new(RwLock::new(HashSet::new())),

			error_count:Arc::new(AtomicU32::new(0)),

			health_monitor:Arc::new(Mutex::new(HealthMonitor {
				health_score:100.0,
				issues_detected:Vec::new(),
				last_health_check:M!(SystemTime::now()
					.duration_since(SystemTime::UNIX_EPOCH)
					|> Map(|Each| Each.as_millis() as u64)
					|> Default),
				recovery_attempts:0,
			})),

			ipc_server:None,

			performance_metrics:Arc::new(Mutex::new(PerformanceMetrics {
				average_latency_ms:0.0,
				compression_ratio:1.0,
				connection_pool_utilization:0.0,
				cpu_usage_percent:0.0,
				last_update:M!(SystemTime::now()
					.duration_since(SystemTime::UNIX_EPOCH)
					|> Map(|Each| Each.as_millis() as u64)
					|> Default),
				memory_usage_mb:0.0,
				messages_per_second:0.0,
				peak_latency_ms:0.0,
			})),

			runtime,

			service_registry:Arc::new(RwLock::new(ServiceRegistry {
				discovery_interval:30000,
				last_discovery:M!(SystemTime::now()
					.duration_since(SystemTime::UNIX_EPOCH)
					|> Map(|Each| Each.as_millis() as u64)
					|> Default),
				services:HashMap::new(),
			})),

			start_time:SystemTime::now(),

			status_history:Arc::new(Mutex::new(Vec::new())),
		}
	}
}
