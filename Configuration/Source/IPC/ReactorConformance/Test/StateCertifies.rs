//! # LibraryMountain::IPC::ReactorConformance::Test::StateCertifies: state-reactor behavioural suites certify their surfaces

use std::collections::BTreeSet;

use Reactor::{
	Conformance::{OracleKind, Suite},
	Routing::Fidelity,
};

#[test]
fn Fn() {

	let Families = crate::IPC::ReactorConformance::State::Families();

	let Suites:Vec<Suite> = crate::IPC::ReactorConformance::State::Suites();

	assert_eq!(Suites.len(), Families.len());

	assert!(Families.len() >= 6, "expected at least six state families");

	let mut All_Surfaces:BTreeSet<String> = BTreeSet::new();

	let mut Total_Checks = 0usize;

	let mut Certifying = 0usize;

	for (Suite, Family) in Suites.iter().zip(Families.iter()) {
		assert_eq!(Suite.name, format!("State::{Family}"));

		assert_eq!(Suite.family, *Family);

		assert!(Suite.is_behavioural(), "{Family} must be behavioural");

		assert_eq!(Suite.oracle(), OracleKind::Behavioural);

		assert!(!Suite.is_empty(), "{Family} must not be empty");

		Total_Checks += Suite.len();

		assert_eq!(
			Suite.failed(),

			0,

			"{Family} has failing checks: {:#?}",

			Suite
				.checks()
				.iter()
				.filter(|Check| Check.is_failed())
				.collect::<Vec<_>>()
		);

		assert_eq!(
			Suite.gaps(),

			0,

			"{Family} has gap checks: {:#?}",

			Suite
				.checks()
				.iter()
				.filter(|Check| Check.is_gap())
				.collect::<Vec<_>>()
		);

		if Suite.certifies() {
			Certifying += 1;

			assert_eq!(Suite.unsupported(), 0);

			assert_eq!(Suite.passed(), Suite.len());

			assert!(
				Suite.len() >= 4,

				"{Family} has only {} behavioural checks",

				Suite.len()
			);

			let Surfaces:BTreeSet<&str> = Suite
				.checks()
				.iter()
				.map(|Check| Check.surface.as_str())
				.collect();

			assert!(
				Surfaces.len() >= 2,

				"{Family} covers only {} surfaces",

				Surfaces.len()
			);

			for Surface in &Surfaces {
				assert!(
					Surface.starts_with(&format!("{Family}::")),

					"{Family} surface {Surface} is not namespaced by family"
				);

				assert!(
					All_Surfaces.insert((*Surface).to_string()),

					"surface {Surface} is shared between state suites"
				);
			}

			for Check in Suite.checks() {
				assert!(
					Check.name.starts_with(&format!("{}/", Check.surface)),

					"{Family} check {} is not namespaced by surface",

					Check.name
				);
			}

			let Names:BTreeSet<&str> = Suite
				.checks()
				.iter()
				.map(|Check| Check.name.as_str())
				.collect();

			assert_eq!(
				Names.len(),

				Suite.len(),

				"{Family} has duplicate check names"
			);
		} else {
			assert_eq!(
				Suite.len(),

				1,

				"{Family} must report exactly one Unsupported check when its reactor feature is off"
			);

			assert!(Suite.checks()[0].is_unsupported());

			assert_eq!(
				Suite.checks()[0].surface,

				format!("reactor:{Family}"),

				"{Family} Unsupported check must use the reactor fallback surface"
			);
		}
	}

	#[cfg(feature = "ReactorBackend")]
	{
		// Wave-5 families are registered, behavioural and certified by the
		// dynamic loop above.
		for Required in [
			"LifecyclePhase",

			"TestProviderState",

			"TreeViews",

			"Webviews",

			"ScannedExtensions",

			"ProviderRegistration",
		] {
			assert!(
				Families.contains(&Required),

				"missing wave-5 state family {Required}"
			);
		}

		// Wave-6 families are registered, behavioural and certified by the
		// dynamic loop above.
		for Required in [
			"MainThreadCore",

			"EditorState",

			"TestingState",

			"ChatState",

			"LanguageModelState",

			"NotebookState",

			"ServiceState",

			"Mementos",

			"ExtensionMetadata",
		] {
			assert!(
				Families.contains(&Required),

				"missing wave-6 state family {Required}"
			);
		}

		assert_eq!(
			Certifying,

			Families.len(),

			"every state family must certify under ReactorBackend"
		);

		assert!(
			Total_Checks >= 200,

			"expected at least 200 state behavioural checks, got {Total_Checks}"
		);

		assert!(
			All_Surfaces.len() >= 100,

			"expected at least 100 state surfaces, got {}",

			All_Surfaces.len()
		);
	}

	// State surfaces never collide with descriptor wires.
	#[cfg(feature = "ReactorCommands")]
	{
		for Descriptor in crate::IPC::ReactorCommands::Descriptor::All::Fn() {
			assert!(
				!All_Surfaces.contains(Descriptor.wire),

				"state surface collides with descriptor wire {}",

				Descriptor.wire
			);
		}
	}

	// A fresh report certifies exactly the surfaces of certifying behavioural
	// suites; unsupported state families stay Unverified.
	let Report = crate::IPC::ReactorConformance::Report::Fn();

	for Suite in &Suites {
		if Suite.certifies() {
			for Check in Suite.checks() {
				assert_eq!(
					Report.fidelity_for(&Check.surface),

					Fidelity::Exact,

					"surface {} from passing suite {} must be Exact",

					Check.surface,

					Suite.name
				);
			}
		} else {
			for Check in Suite.checks() {
				assert_eq!(
					Report.fidelity_for(&Check.surface),

					Fidelity::Unverified,

					"surface {} from unsupported suite {} must stay Unverified",

					Check.surface,

					Suite.name
				);
			}
		}
	}

	// State certificates are behavioural only and belong to state families.
	for Certificate in Report.certificates() {
		if !Families.contains(&Certificate.family.as_str()) {
			continue;
		}

		assert_eq!(Certificate.oracle, OracleKind::Behavioural);

		assert_eq!(Certificate.failed, 0);

		assert_eq!(Certificate.gaps, 0);

		if Suites
			.iter()
			.find(|Suite| Suite.family == Certificate.family)
			.expect("state suite for certificate family")
			.certifies()

		{
			assert!(Certificate.is_exact());

			assert_eq!(Certificate.fidelity(), Fidelity::Exact);

			assert_eq!(Certificate.unsupported, 0);

			assert_eq!(Certificate.passed, Certificate.checks);
		} else {
			assert!(!Certificate.is_exact());

			assert_eq!(Certificate.fidelity(), Fidelity::Unverified);

			assert_eq!(Certificate.unsupported, Certificate.checks);
		}
	}
}
