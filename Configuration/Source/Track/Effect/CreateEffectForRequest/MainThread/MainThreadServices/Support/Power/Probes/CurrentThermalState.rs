//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::Probes::CurrentThermalState: thermal-state probe

/// Maps the hottest readable sensor temperature to a VS Code thermal state.
pub(crate) fn Fn() -> &'static str {
	let Ok(Components) = sysinfo::Components::new_with_refreshed_list() else {
		return "unknown";
	};

	let mut Hottest: f32 = 0.0;

	for Component in &Components {
		if let Some(Temperature) = Component.temperature() {
			if Temperature > Hottest {
				Hottest = Temperature;
			}
		}
	}

	if Hottest <= 0.0 {
		"unknown"
	} else if Hottest < 70.0 {
		"nominal"
	} else if Hottest < 85.0 {
		"fair"
	} else if Hottest < 95.0 {
		"serious"
	} else {
		"critical"
	}
}
