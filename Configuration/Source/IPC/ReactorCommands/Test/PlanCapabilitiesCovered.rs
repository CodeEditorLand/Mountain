//! # LibraryMountain::IPC::ReactorCommands::Test::PlanCapabilitiesCovered: descriptor capabilities, fallback policies and default coverage

#[test]
fn Fn() {

	use Reactor::Capability::{Capability, Fallback, Plan, Requirement, Route};

	use super::super::{Descriptor::All, Plan as CommandPlan};

	let Expected = [
		("file:cloneFile", "file.clone"),

		("file:copy", "file.copy"),

		("file:delete", "file.delete"),

		("file:exists", "file.exists"),

		("file:mkdir", "file.mkdir"),

		("file:move", "file.move"),

		("file:readFile", "file.read"),

		("file:readdir", "file.readdir"),

		("file:realpath", "file.realpath"),

		("file:rename", "file.rename"),

		("file:stat", "file.stat"),

		("file:writeFile", "file.write"),
	];

	let Descriptors = All::Fn();

	assert_eq!(Descriptors.len(), Expected.len());

	for (Descriptor, (Wire, CapabilityID)) in
		Descriptors.iter().zip(Expected.iter())

	{
		assert_eq!(Descriptor.wire, *Wire);

		assert_eq!(Descriptor.capability, Capability::new(CapabilityID));

		assert_eq!(Descriptor.capability.as_str(), *CapabilityID);

		assert_eq!(Descriptor.fallback, Fallback::Legacy);
	}

	let Requirements = CommandPlan::Requirements::Fn();

	assert_eq!(Requirements.len(), Expected.len());

	for (Requirement, Descriptor) in Requirements.iter().zip(Descriptors.iter())

	{
		assert_eq!(Requirement.capability, Descriptor.capability);

		assert_eq!(Requirement.fallback, Descriptor.fallback);
	}

	let Available = CommandPlan::Available::Fn();

	assert_eq!(Available.len(), Expected.len());

	for (_, CapabilityID) in Expected {
		assert!(Available.contains(Capability::new(CapabilityID)));
	}

	let Current = CommandPlan::Current::Fn();

	assert!(std::ptr::eq(Current, CommandPlan::Current::Fn()));

	assert_eq!(Current.len(), Expected.len());

	for (Wire, CapabilityID) in Expected {
		let Capability = Capability::new(CapabilityID);

		assert_eq!(Current.resolve(Capability), Some(Route::Native), "{Wire}");

		let Resolution = Current.resolution(Capability).expect("resolution");

		assert_eq!(Resolution.fallback, Fallback::Legacy);

		assert_eq!(Resolution.route, Route::Native);
	}

	let Coverage = Current.coverage();

	assert_eq!(Coverage.total, Expected.len());

	assert_eq!(Coverage.available, Expected.len());

	assert_eq!(Coverage.missing, 0);

	assert_eq!(Coverage.fallback, 0);

	assert_eq!(Coverage.legacy, 0);

	assert_eq!(Coverage.degraded, 0);

	assert_eq!(Coverage.unavailable, 0);

	assert!(Coverage.missing_capabilities.is_empty());

	assert!(Coverage.is_complete());

	// An unplanned capability has no route and is never treated as native.
	assert_eq!(Current.resolve(Capability::new("file.nonexistent")), None);

	// Assembly is deterministic and independent of requirement order.
	let mut Reversed = Requirements.clone();

	Reversed.reverse();

	assert_eq!(Plan::assemble(&Reversed, &Available), *Current);

	// The fallback policy is declared per requirement, not hardcoded per wire:
	// changing a requirement's policy keeps the native route while the
	// capability is available.
	let Overridden:Vec<Requirement> = Requirements
		.iter()
		.map(|Declared| {
			if Declared.capability == Capability::new("file.read") {
				Requirement::new(Declared.capability, Fallback::Unavailable)
			} else {
				*Declared
			}
		})
		.collect();

	let Mutated = Plan::assemble(&Overridden, &Available);

	assert_eq!(
		Mutated.resolve(Capability::new("file.read")),

		Some(Route::Native)
	);

	assert_eq!(Mutated.coverage(), Coverage);
}
