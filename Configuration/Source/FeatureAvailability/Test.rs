//! # FeatureAvailability::Test: opt-in runtime availability tests
//!
//! Run explicitly with `cargo test -p Mountain --lib FeatureAvailability`
//! (the generated `Generated_FeatureCore` manifest must be present).

use Common::Domain::FeatureAvailability::Availability::Availability;

use crate::Generated_FeatureCore::{ProfileSnapshot, SnapshotFeature};
use super::{Current, Fallback, Report, Select};

static FEATURES: &[SnapshotFeature] = &[
	SnapshotFeature {
		ID: "Test.Feature.Reactor",

		Owner: "Test",

		Enabled: true,

		Reachable: true,

		Strategy: "rust-native-host-boundary",

		Availability: "Reactor",

		Implementation: "reactor slice",

		Reason: "selected",

		ReactorFeature: "ReactorConfiguration",

		NonReactorFeature: "",
	},
	SnapshotFeature {
		ID: "Test.Feature.Legacy",

		Owner: "Test",

		Enabled: true,

		Reachable: true,

		Strategy: "upstream-typescript-shim",

		Availability: "Legacy",

		Implementation: "legacy path",

		Reason: "selected",

		ReactorFeature: "ReactorTerminal",

		NonReactorFeature: "RouteWindow",
	},
	SnapshotFeature {
		ID: "Test.Feature.Degraded",

		Owner: "Test",

		Enabled: true,

		Reachable: true,

		Strategy: "rust-native-host-boundary",

		Availability: "Reactor",

		Implementation: "reactor slice",

		Reason: "selected",

		ReactorFeature: "ReactorDebug",

		NonReactorFeature: "",
	},
	SnapshotFeature {
		ID: "Test.Feature.MissingGate",

		Owner: "Test",

		Enabled: true,

		Reachable: true,

		Strategy: "upstream-typescript-shim",

		Availability: "UpstreamShim",

		Implementation: "shim",

		Reason: "selected",

		ReactorFeature: "",

		NonReactorFeature: "RouteCocoon",
	},
	SnapshotFeature {
		ID: "Test.Feature.Disabled",

		Owner: "Test",

		Enabled: false,

		Reachable: false,

		Strategy: "upstream-typescript-shim",

		Availability: "Legacy",

		Implementation: "legacy path",

		Reason: "not selected",

		ReactorFeature: "",

		NonReactorFeature: "RouteWindow",
	},
	SnapshotFeature {
		ID: "Test.Feature.Unknown",

		Owner: "Test",

		Enabled: true,

		Reachable: true,

		Strategy: "upstream-typescript-shim",

		Availability: "Bogus",

		Implementation: "shim",

		Reason: "selected",

		ReactorFeature: "",

		NonReactorFeature: "RouteWindow",
	},
];

static CAPABILITIES: &[(&str, &str)] =
	&[("Transport", "IPC"), ("TestOnlyCapability", "On")];

static PROFILE: ProfileSnapshot = ProfileSnapshot {
	Name: "test-profile",

	Base: "test",

	Flavor: "Test",

	Shell: "Tauri",

	Workbench: "Desktop",

	ExtensionHost: "CocoonNode",

	Transport: "IPC",

	Reactor: false,

	CargoProfile: "debug",

	Enabled: &[],

	Inactive: &[],

	Capabilities: CAPABILITIES,

	CargoFeatures: &["RouteWindow", "ReactorConfiguration"],
};

fn Compiled(Name: &str) -> bool {
	matches!(Name, "ReactorConfiguration" | "RouteWindow")
}

#[test]
fn runtime_report_reports_reactor_legacy_degraded_and_unavailable_states() {
	let Report = Report::Build_With(
		&PROFILE,
		FEATURES,
		CAPABILITIES,
		"compiled-features",
		false,
		&Compiled,
	);

	let Find = |ID: &str| {
		Report
			.Body
			.Features
			.iter()
			.find(|Each| Each.Body.ID == ID)
			.cloned()
			.unwrap_or_else(|| panic!("missing feature {ID}"))
	};

	let Reactor = Find("Test.Feature.Reactor");

	assert_eq!(Reactor.Body.State, Availability::Reactor);

	assert_eq!(Reactor.Body.Declared, Availability::Reactor);

	assert!(Reactor.Body.ReactorCompiled);

	assert!(!Reactor.Body.Degraded);

	let Legacy = Find("Test.Feature.Legacy");

	assert_eq!(Legacy.Body.State, Availability::Legacy);

	assert!(!Legacy.Body.ReactorCompiled);

	assert!(Legacy.Body.NonReactorCompiled);

	assert!(!Legacy.Body.Degraded);

	let Degraded = Find("Test.Feature.Degraded");

	assert_eq!(Degraded.Body.State, Availability::Degraded);

	assert!(Degraded.Body.Degraded);

	assert!(Degraded.Body.NonReactorCompiled);

	assert_eq!(
		Find("Test.Feature.MissingGate").Body.State,
		Availability::Unavailable
	);

	let Disabled = Find("Test.Feature.Disabled");

	assert_eq!(Disabled.Body.State, Availability::Unavailable);

	assert!(!Disabled.Body.Enabled);

	let Unknown = Find("Test.Feature.Unknown");

	assert_eq!(Unknown.Body.State, Availability::Unavailable);

	assert_eq!(Unknown.Body.Declared, Availability::Unavailable);

	assert_eq!(Report.Body.Schema, "land.feature-availability/1");

	assert_eq!(Report.Body.Profile, "test-profile");

	assert_eq!(Report.Body.SelectedBy, "compiled-features");

	assert_eq!(Report.Body.Counts.Body.Enabled.Value(), 5);

	assert_eq!(Report.Body.Counts.Body.Reactor.Value(), 1);

	assert_eq!(Report.Body.Counts.Body.Degraded.Value(), 1);

	assert_eq!(Report.Body.Fallbacks.len(), 1);

	assert_eq!(Report.Body.Fallbacks[0].Body.Feature, "Test.Feature.Degraded");

	assert_eq!(Report.Body.Fallbacks[0].Body.Declared, Availability::Reactor);

	assert_eq!(Report.Body.Fallbacks[0].Body.Runtime, Availability::Degraded);

	assert_eq!(Report.Body.Warnings.len(), 3);

	assert!(
		Report
			.Body
			.Warnings
			.iter()
			.any(|Each| Each.contains("Test.Feature.Degraded"))
	);

	assert!(
		Report
			.Body
			.Warnings
			.iter()
			.any(|Each| Each.contains("Test.Feature.MissingGate"))
	);

	assert!(
		Report
			.Body
			.Warnings
			.iter()
			.any(|Each| Each.contains("unknown availability"))
	);

	// Registry-only rows are appended as disabled/unavailable.
	assert!(
		Report.Body.Counts.Body.Features.Value()
			>= (FEATURES.len() + crate::Generated_FeatureCore::FEATURES.len())
				as u64
	);
}

#[test]
fn runtime_report_carries_capability_values_and_defaults() {
	let Report = Report::Build_With(
		&PROFILE,
		FEATURES,
		CAPABILITIES,
		"compiled-features",
		false,
		&Compiled,
	);

	assert_eq!(
		Report
			.Body
			.Capabilities
			.iter()
			.find(|Each| Each.Body.Name == "Transport")
			.expect("transport capability")
			.Body
			.Value,
		"IPC"
	);

	let SnapshotOnly = Report
		.Body
		.Capabilities
		.iter()
		.find(|Each| Each.Body.Name == "TestOnlyCapability")
		.expect("snapshot-only capability");

	assert_eq!(SnapshotOnly.Body.Value, "On");

	assert_eq!(SnapshotOnly.Body.Default, "");

	assert!(Report.Body.Counts.Body.Capabilities.Value() >= 2);
}

#[test]
fn ambiguous_selection_adds_a_warning() {
	let Report = Report::Build_With(
		&PROFILE,
		FEATURES,
		CAPABILITIES,
		"compiled-features",
		true,
		&Compiled,
	);

	assert!(
		Report.Body.Warnings.iter().any(|Each| Each.contains("more than one")),
		"missing ambiguity warning: {:?}",
		Report.Body.Warnings
	);
}

#[test]
fn missing_report_is_honest_about_no_generated_profile() {
	let Report = Report::Missing();

	assert_eq!(Report.Body.SelectedBy, "none");

	assert_eq!(Report.Body.Profile, "unknown");

	assert_eq!(Report.Body.Counts.Body.Features.Value(), 0);

	assert!(
		Report
			.Body
			.Warnings
			.iter()
			.any(|Each| Each.contains("Maintain FeatureCore"))
	);
}

#[test]
fn fallback_ledger_records_observed_notices_and_stays_bounded() {
	for _ in 0..(Fallback::Capacity + 8) {
		Fallback::Observe(
			"Test.Feature.Observed",
			Availability::Reactor,
			Availability::Legacy,
			"test fallback",
		);
	}

	let Ledger = Fallback::Ledger();

	assert_eq!(Ledger.len(), Fallback::Capacity);

	assert!(Ledger.len() <= Fallback::Capacity);

	assert!(
		Ledger.iter().any(|Each| Each.Body.Feature == "Test.Feature.Observed")
	);
}

#[test]
fn current_report_is_stable_and_select_matches_generated_profiles() {
	let First = Current::Fn();

	let Second = Current::Fn();

	assert!(std::ptr::eq(First, Second));

	assert_eq!(First.Body.Schema, "land.feature-availability/1");

	if !crate::Generated_FeatureCore::PROFILES.is_empty() {
		let Selection = Select::Fn();

		assert!(Selection.Body.Profile.is_some());

		assert!(
			Selection.Body.Source == "environment"
				|| Selection.Body.Source == "compiled-features"
		);
	}
}

#[test]
fn typed_runtime_capability_api_rejects_unknown_names_and_resolves_declared_ones()
 {
	use crate::Generated_FeatureCore::Runtime;

	assert!(Runtime::Capability::Known("WebSocket"));

	assert_eq!(Runtime::Capability::Default("WebSocket"), Some("Disabled"));

	assert_eq!(Runtime::Capability::Default("NotACapability"), None);

	assert_eq!(Runtime::Capability::Values("NotACapability"), None);

	assert!(!Runtime::Capability::Accepts("NotACapability", "Mist"));

	assert!(Runtime::Capability::Accepts("WebSocket", "Mist"));

	assert!(!Runtime::Capability::Accepts("WebSocket", "NotAValue"));

	assert_eq!(
		Runtime::Capability::Value(&PROFILE, "WebSocket"),
		Some("Disabled")
	);

	assert_eq!(Runtime::Capability::Value(&PROFILE, "NotACapability"), None);

	assert!(!Runtime::Capability::Is("NotACapability", "Mist"));

	assert_eq!(
		Runtime::Feature::Compiled("FeatureCore"),
		cfg!(feature = "FeatureCore")
	);

	assert!(!Runtime::Feature::Compiled("NotAFeature"));

	assert!(Runtime::Profile::Named("debug").is_some());

	assert!(Runtime::Kind::Known_Shell("Tauri"));

	assert!(Runtime::Flavor::Known("IWTNMMMMMM"));
}

#[test]
fn generated_compact_profiles_resolve_to_their_enabled_rows() {
	use crate::Generated_FeatureCore::{
		Defines,
		FEATURES as Registry,
		Features,
	};

	for Profile in crate::Generated_FeatureCore::PROFILES {
		let Resolved = Features(Profile);

		assert_eq!(Resolved.len(), Profile.Enabled.len());

		for (Position, &Index) in Profile.Enabled.iter().enumerate() {
			let Row = &Resolved[Position];

			let Def = &Registry[Index as usize];

			assert_eq!(Row.ID, Def.ID);

			assert_eq!(Row.Owner, Def.Owner);

			assert_eq!(Row.Strategy, Def.Strategy);

			assert_eq!(Row.Implementation, Def.Implementation);

			assert_eq!(Row.ReactorFeature, Def.ReactorFeature);

			assert_eq!(Row.NonReactorFeature, Def.NonReactorFeature);

			assert!(Row.Enabled && Row.Reachable);

			if Profile.Inactive.contains(&Index) {
				assert_eq!(Row.Availability, "Unavailable");

				assert_eq!(
					Row.Reason,
					"enabled under FeatureCore; route branch inactive for this profile flavor"
				);
			} else {
				assert_eq!(Row.Availability, Def.Availability);

				assert_eq!(Row.Reason, "enabled");
			}
		}

		let Build_Defines = Defines(Profile);

		assert_eq!(Build_Defines.len(), Profile.Capabilities.len() + 1);

		let Reactor_Define = if Profile.Reactor { "true" } else { "false" };

		assert!(Build_Defines.iter().any(|(Key, Value)| {
			Key.as_str() == "__LandReactorBackend__" && *Value == Reactor_Define
		}));
	}
}
