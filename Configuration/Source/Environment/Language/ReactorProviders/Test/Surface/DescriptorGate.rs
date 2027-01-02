//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Surface::DescriptorGate: surface_descriptor_gate_refuses_a_hand_written_bridge_row

/// Negative control: the SurfaceDescriptor gate refuses a row whose id is not
/// the canonical address or whose kind/pattern pair breaks the primitive.
#[test]
fn Fn() {

	let mut rows = crate::Generated_Transport_SurfaceDescriptor::By_Family(
		"LanguageFeaturesProvider",
	);

	let Some(first) = rows.first_mut() else {
		return;
	};

	let mut forged = first.clone();

	forged.NoticeID = format!("HandWritten:{}", forged.Body.Member);

	forged.Body.ID = forged.NoticeID.clone();

	assert!(Common::Surface::Validate::Notice_Row(&forged).is_err());

	first.Body.Codec = String::new();

	assert!(Common::Surface::Validate::Notice_Row(first).is_err());
}
