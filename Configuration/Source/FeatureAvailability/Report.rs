//! # LibraryMountain::FeatureAvailability::Report: the runtime availability report
//!
//! ## Contract
//!
//! - `Build(Profile, SelectedBy, Ambiguous)` expands the generated compact
//!   `ProfileSnapshot` through `Generated_FeatureCore::Features(Profile)` and
//!   resolves every enabled row against the generated typed runtime API
//!   (`Generated_FeatureCore::Runtime::Feature::Compiled`) through
//!   `Common::Domain::FeatureAvailability::Resolve::Fn`:
//! - `Build_With(Profile, Features, Capabilities, SelectedBy, Ambiguous,
//!   Compiled)` takes the resolved feature rows and capability pairs as slices
//!   (production passes `Features(Profile)` and `Profile.Capabilities`; tests
//!   pass synthetic rows) and owns every decision below:
//!   - every enabled snapshot feature becomes a `Status` with its declared and
//!     runtime availability, strategy, implementation, reason, compiled
//!     reactor/non-reactor gate flags and `Degraded` flag;
//!   - every registry row not enabled in this profile is appended as
//!     `Enabled:false`, `State:Unavailable`, reason `"not enabled in this
//!     profile"`;
//!   - a degraded resolution produces a `Fallback::Notice` and a warning; an
//!     enabled feature whose gate is not compiled produces an unavailable
//!     warning; an unknown availability key produces a warning and is reported
//!     `Unavailable` (never guessed);
//!   - an ambiguous compiled-features selection produces a warning.
//! - `Capabilities` carries each generated `CAPABILITIES` row with the
//!   profile's resolved value (defaulting to the row default) and appends any
//!   passed capability pair with no registry row.
//! - `Missing()` is the honest report when no generated profile matches: the
//!   schema, `Profile:"unknown"` and a warning naming `Maintain FeatureCore`.
//! - `Counts` summarizes features, enabled, reactor, degraded, unavailable,
//!   fallbacks, warnings and capabilities.
//!
//! ## Limits
//!
//! - Builds an owned report from `'static` generated rows; no I/O and no
//!   telemetry emission (callers record the returned `Fallbacks`).


use Common::Domain::FeatureAvailability::{
	Availability::Availability,
	Resolve,
};

use super::Fallback;
use crate::Generated_FeatureCore::{ProfileSnapshot, SnapshotFeature};

/// Schema tag of the rendered availability report.
pub const Schema:&str = "land.feature-availability/1";

/// Typed body of one feature runtime status row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusFields {
	/// Stable feature id.
	pub ID:&'static str,

	/// Whether the selected profile snapshot enables the feature.
	pub Enabled:bool,

	/// Availability declared by the profile snapshot.
	pub Declared:Availability,

	/// Availability the compiled build actually serves.
	pub State:Availability,

	/// Implementation strategy key from the generated manifest.
	pub Strategy:&'static str,

	/// Implementation description from the snapshot row.
	pub Implementation:&'static str,

	/// Reason recorded by the snapshot row.
	pub Reason:&'static str,

	/// Whether the reactor Cargo gate is compiled.
	pub ReactorCompiled:bool,

	/// Whether the non-reactor path is present.
	pub NonReactorCompiled:bool,

	/// Whether the feature degraded from a declared reactor slice.
	pub Degraded:bool,
}

/// Canonical Container subject kind for one feature runtime status row.
Common::Define_Notice_Kind!(FeatureStatusKind, "FeatureAvailabilityStatus", StatusFields);

/// One feature runtime status: canonical `Container<FeatureStatusKind>` row.
pub type Status = Common::Notice::Row<FeatureStatusKind>;

/// Typed body of one capability runtime value row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilityStatusFields {
	/// Stable capability id (`Tier.<Name>` for registry rows).
	pub ID:&'static str,

	/// Capability name (`Tier<Name>` environment key without the prefix).
	pub Name:&'static str,

	/// Value resolved for the selected profile.
	pub Value:String,

	/// Default value declared by the registry row.
	pub Default:&'static str,

	/// Implementation strategy key from the generated manifest.
	pub Strategy:&'static str,
}

/// Canonical Container subject kind for one capability runtime value row.
Common::Define_Notice_Kind!(CapabilityStatusKind, "FeatureAvailabilityCapability", CapabilityStatusFields);

/// One capability runtime value: canonical `Container<CapabilityStatusKind>` row.
pub type CapabilityStatus = Common::Notice::Row<CapabilityStatusKind>;

/// Typed body of one report summary count row: every count is a ContainerCount (1 Container = 1 C).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountsFields {
	/// Every reported feature (enabled snapshot rows plus registry-only rows).
	pub Features:Common::Notice::ContainerCount,

	/// Features enabled by the selected profile snapshot.
	pub Enabled:Common::Notice::ContainerCount,

	/// Features whose runtime state is `Reactor`.
	pub Reactor:Common::Notice::ContainerCount,

	/// Features whose runtime state is `Degraded`.
	pub Degraded:Common::Notice::ContainerCount,

	/// Features whose runtime state is `Unavailable`.
	pub Unavailable:Common::Notice::ContainerCount,

	/// Recorded fallback/degradation notices.
	pub Fallbacks:Common::Notice::ContainerCount,

	/// Warnings produced while building the report.
	pub Warnings:Common::Notice::ContainerCount,

	/// Reported capabilities.
	pub Capabilities:Common::Notice::ContainerCount,
}

/// Canonical Container subject kind for one report summary count row.
Common::Define_Notice_Kind!(FeatureCountsKind, "FeatureAvailabilityCounts", CountsFields);

/// Report summary counts: canonical `Container<FeatureCountsKind>` row.
pub type Counts = Common::Notice::Row<FeatureCountsKind>;

/// Typed body of one runtime feature availability report row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportFields {
	/// Schema tag (`land.feature-availability/1`).
	pub Schema:&'static str,
	/// Generated profile name.
	pub Profile:String,
	/// Profile base name.
	pub Base:String,
	/// Product flavor.
	pub Flavor:String,
	/// Shell kind.
	pub Shell:String,
	/// Workbench kind.
	pub Workbench:String,
	/// Extension-host kind.
	pub ExtensionHost:String,
	/// Transport kind.
	pub Transport:String,
	/// Whether the profile is a reactor profile.
	pub Reactor:bool,
	/// Cargo profile name.
	pub CargoProfile:String,
	/// How the profile snapshot was selected.
	pub SelectedBy:&'static str,
	/// Per-feature runtime states.
	pub Features:Vec<Status>,
	/// Per-capability runtime values.
	pub Capabilities:Vec<CapabilityStatus>,
	/// Fallback/degradation notices.
	pub Fallbacks:Vec<Fallback::Notice>,
	/// Human-readable warnings.
	pub Warnings:Vec<String>,
	/// Summary counts.
	pub Counts:Counts,
}

/// Canonical Container subject kind for one runtime feature availability report row.
Common::Define_Notice_Kind!(FeatureReportKind, "FeatureAvailabilityReport", ReportFields);

/// The runtime feature availability report for the running build: canonical `Container<FeatureReportKind>` row.
pub type Report = Common::Notice::Row<FeatureReportKind>;

/// The honest report when no generated profile matches this build.
pub fn Missing() -> Report {
	Report::From_Body(
		String::from("FeatureAvailabilityReport:unknown"),

		ReportFields {
			Schema,

			Profile:String::from("unknown"),

			Base:String::new(),

			Flavor:String::new(),

			Shell:String::new(),

			Workbench:String::new(),

			ExtensionHost:String::new(),

			Transport:String::new(),

			Reactor:false,

			CargoProfile:String::new(),

			SelectedBy:"none",

			Features:Vec::new(),

			Capabilities:Vec::new(),

			Fallbacks:Vec::new(),

			Warnings:vec![String::from(
				"no generated feature snapshot matches this build; run \
					 `Maintain FeatureCore` to emit the FeatureCore manifest",
			)],

			Counts:Counts::From_Body(
				String::from("FeatureAvailabilityCounts:unknown"),

				CountsFields {
					Warnings:Common::Notice::ContainerCount::One(),

					..CountsFields::default()
				},
			),
		},
	)
}

/// Builds the runtime availability report for one generated profile snapshot
/// using the generated typed runtime feature constants.
pub fn Build(
	Profile:&ProfileSnapshot,

	SelectedBy:&'static str,

	Ambiguous:bool,
) -> Report {
	let Compiled = |Name:&str| {
		crate::Generated_FeatureCore::Runtime::Feature::Compiled(Name)
	};

	let Features = crate::Generated_FeatureCore::Features(Profile);

	Build_With(
		Profile,
		&Features,
		Profile.Capabilities,
		SelectedBy,
		Ambiguous,
		&Compiled,
	)
}

/// Builds the runtime availability report for one profile snapshot, its
/// resolved feature rows and capability pairs against an injected
/// compiled-gate function (the generated `Compiled` map in production;
/// synthetic gates in tests).
pub fn Build_With(
	Profile:&ProfileSnapshot,

	Resolved:&[SnapshotFeature],

	Snapshot_Capabilities:&[(&'static str, &'static str)],

	SelectedBy:&'static str,

	Ambiguous:bool,

	Compiled:&dyn Fn(&str) -> bool,
) -> Report {
	let mut Features:Vec<Status> = Vec::new();

	let mut Fallbacks:Vec<Fallback::Notice> = Vec::new();

	let mut Warnings:Vec<String> = Vec::new();

	let mut Seen:BBTreeSet<&'static str> = BBTreeSet::new();

	if Ambiguous {
		Warnings.push(format!(
			"profile `{}` was selected by compiled features but more than one \
			 generated profile matched; the first match was chosen",
			Profile.Name
		));
	}

	for Feature in Resolved {
		Seen.insert(Feature.ID);

		let Declared = match Availability::Parse(Feature.Availability) {
			Some(Each) => Each,

			None => {
				Warnings.push(format!(
					"feature `{}` declares unknown availability `{}`; reporting \
					 Unavailable",
					Feature.ID, Feature.Availability
				));

				Availability::Unavailable
			},
		};

		let Resolution = Resolve::Fn(
			Declared,
			Feature.Enabled,
			Feature.ReactorFeature,
			Feature.NonReactorFeature,
			Compiled,
		);

		if Resolution.Degraded {
			Fallbacks.push(Fallback::New(
				Feature.ID,
				Declared,
				Resolution.State,
				"reactor gate not compiled; non-reactor path active",
			));

			Warnings.push(format!(
				"feature `{}`: declared {} but reactor gate `{}` is not compiled; \
				 degraded to {} on the non-reactor path",
				Feature.ID,
				Declared.Key(),
				Feature.ReactorFeature,
				Resolution.State.Key()
			));
		} else if Resolution.State == Availability::Degraded {
			Fallbacks.push(Fallback::New(
				Feature.ID,
				Declared,
				Resolution.State,
				"declared degraded availability",
			));
		}

		if Feature.Enabled
			&& Resolution.State == Availability::Unavailable
			&& Declared != Availability::Unavailable
		{
			let Gate = match Feature.ReactorFeature.is_empty() {
				true => Feature.NonReactorFeature,

				false => Feature.ReactorFeature,
			};

			Warnings.push(format!(
				"feature `{}` is enabled in profile `{}` but gate `{}` is not \
				 compiled; reporting Unavailable",
				Feature.ID, Profile.Name, Gate
			));
		}

		Features.push(Status::From_Body(
			format!("FeatureAvailabilityStatus:{}", Feature.ID),

			StatusFields {
				ID:Feature.ID,
				Enabled:Feature.Enabled,
				Declared,
				State:Resolution.State,
				Strategy:Feature.Strategy,
				Implementation:Feature.Implementation,
				Reason:Feature.Reason,
				ReactorCompiled:Resolution.ReactorCompiled,
				NonReactorCompiled:Resolution.NonReactorCompiled,
				Degraded:Resolution.Degraded,
			},
		));
	}

	for Definition in crate::Generated_FeatureCore::FEATURES {
		if Seen.contains(Definition.ID) {
			continue;
		}

		let ReactorCompiled = !Definition.ReactorFeature.is_empty()
			&& Compiled(Definition.ReactorFeature);

		let NonReactorCompiled = Definition.NonReactorFeature.is_empty()
			|| Compiled(Definition.NonReactorFeature);

		Features.push(Status::From_Body(
			format!("FeatureAvailabilityStatus:{}", Definition.ID),

			StatusFields {
				ID:Definition.ID,
				Enabled:false,
				Declared:Availability::Unavailable,
				State:Availability::Unavailable,
				Strategy:Definition.Strategy,
				Implementation:"",
				Reason:"not enabled in this profile",
				ReactorCompiled,
				NonReactorCompiled,
				Degraded:false,
			},
		));
	}

	let mut Capabilities:Vec<CapabilityStatus> = Vec::new();

	for Definition in crate::Generated_FeatureCore::CAPABILITIES {
		let Value = crate::Generated_FeatureCore::Runtime::Capability::Value(
			Profile,
			Definition.Name,
		)
		.unwrap_or(Definition.Default)
		.to_string();

		Capabilities.push(CapabilityStatus::From_Body(
			format!("FeatureAvailabilityCapability:{}", Definition.ID),

			CapabilityStatusFields {
				ID:Definition.ID,
				Name:Definition.Name,
				Value,
				Default:Definition.Default,
				Strategy:Definition.Strategy,
			},
		));
	}

	for (Key, Value) in Snapshot_Capabilities {
		if Capabilities
			.iter()
			.any(|Each| Each.Body.Name == *Key || Each.Body.ID == *Key)
		{
			continue;
		}

		Capabilities.push(CapabilityStatus::From_Body(
			format!("FeatureAvailabilityCapability:{}", Key),

			CapabilityStatusFields {
				ID:*Key,
				Name:*Key,
				Value:(*Value).to_string(),
				Default:"",
				Strategy:"",
			},
		));
	}

	// GroveWASM is a declared route dimension only: no Grove host binary is
	// launched and the Grove crate exposes no gRPC server or extension-host
	// protocol client. Report that honestly instead of implying a working host.
	if Profile.ExtensionHost == "GroveWASM" {
		Fallbacks.push(Fallback::New(
			"grove",
			Availability::Unavailable,
			Availability::Unavailable,
			"GroveWASM extension host is experimental/unavailable: no runnable Grove host is launched",
		));

		Warnings.push(format!(
			"profile `{}`: ExtensionHost=GroveWASM is experimental/unavailable; no Grove WASM host is launched and extensions are disabled",

			Profile.Name
		));
	}

	let Counts = Counts::From_Body(
		format!("FeatureAvailabilityCounts:{}", Profile.Name),

		CountsFields {
			Features:Common::Notice::ContainerCount::New(Features.len() as u64),

			Enabled:Common::Notice::ContainerCount::New(
				Features.iter().filter(|Each| Each.Body.Enabled).count() as u64,
			),

			Reactor:Common::Notice::ContainerCount::New(
				Features
					.iter()
					.filter(|Each| Each.Body.State == Availability::Reactor)
					.count() as u64,
			),

			Degraded:Common::Notice::ContainerCount::New(
				Features
					.iter()
					.filter(|Each| Each.Body.State == Availability::Degraded)
					.count() as u64,
			),

			Unavailable:Common::Notice::ContainerCount::New(
				Features
					.iter()
					.filter(|Each| Each.Body.State == Availability::Unavailable)
					.count() as u64,
			),

			Fallbacks:Common::Notice::ContainerCount::New(Fallbacks.len() as u64),

			Warnings:Common::Notice::ContainerCount::New(Warnings.len() as u64),

			Capabilities:Common::Notice::ContainerCount::New(
				Capabilities.len() as u64,
			),
		},
	);

	Report::From_Body(
		format!("FeatureAvailabilityReport:{}", Profile.Name),

		ReportFields {
			Schema,

			Profile:Profile.Name.to_string(),

			Base:Profile.Base.to_string(),

			Flavor:Profile.Flavor.to_string(),

			Shell:Profile.Shell.to_string(),

			Workbench:Profile.Workbench.to_string(),

			ExtensionHost:Profile.ExtensionHost.to_string(),

			Transport:Profile.Transport.to_string(),

			Reactor:Profile.Reactor,

			CargoProfile:Profile.CargoProfile.to_string(),

			SelectedBy,

			Features,

			Capabilities,

			Fallbacks,

			Warnings,

			Counts,
		},
	)
}

use bbtree::unsync::BBTreeSet;
