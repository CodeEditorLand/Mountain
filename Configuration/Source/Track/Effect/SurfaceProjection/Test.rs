//! # Track::Effect::SurfaceProjection::Test: projected effect descriptor rows validate

#[test]
fn Effect_Claims_Project_To_Unique_Valid_Surface_Descriptors() {
	let Rows = super::Fn();

	assert_eq!(Rows.len(), crate::EffectClaims::Rows.len());

	super::Validate().expect("projected effect descriptors validate");

	let MainThread = Rows.iter().filter(|Row| Row.Shape == "MainThread").count();

	assert_eq!(MainThread, 46, "MainThread effect claim rows");

	for Method in ["cancelExtensionTestRun", "startAISettingsSearch"] {
		let Row = Rows
			.iter()
			.find(|Row| Row.Member.as_str() == Method)
			.unwrap_or_else(|| panic!("missing projected row for {Method}"));

		assert_eq!(Row.Owner, "Mountain");

		assert_eq!(Row.Guard, "None");
	}
}

