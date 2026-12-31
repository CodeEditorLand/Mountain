//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption::Test: encryption handler regression checks

#[test]
fn InvalidBlobsAreRefusedAndEmptyInputAnswersEmpty() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		assert!(Decrypt::Fn(vec![json!("not base64 ***")]).await.is_err());

		assert!(Decrypt::Fn(vec![json!("AAAA")]).await.is_err());

		assert_eq!(
			Decrypt::Fn(vec![json!("")])
				.await
				.expect("empty input"),
			json!("")
		);
	});
}

#[test]
fn RoundTripAndTamperedBlobAreDistinguished() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Plaintext = "land-encryption-round-trip";

		match Encrypt::Fn(vec![json!(Plaintext)]).await {
			Ok(Sealed) => {
				let SealedText =
					Sealed.as_str().expect("sealed text").to_string();

				assert_eq!(
					Decrypt::Fn(vec![json!(SealedText)])
						.await
						.expect("decrypt sealed value"),
					json!(Plaintext)
				);

				let mut Tampered = SealedText;

				let Last = Tampered.pop().expect("base64 last character");

				Tampered.push(if Last == 'A' { 'B' } else { 'A' });

				assert!(
					Decrypt::Fn(vec![json!(Tampered)]).await.is_err(),
					"tampered ciphertext must be refused, not treated as empty"
				);
			},

			Err(_) => {
				// No machine-bound seed on this host: availability must agree.
				assert!(!Available::Fn());
			},
		}

		assert_eq!(Available::Fn(), Key::Dispatch::Fn::Fn().is_ok());
	});
}

#[test]
fn DescriptorCapabilityCoverage() {
	let Rows = crate::Surface::Projection::Capability::Rows("Encryption");

	assert!(!Rows.is_empty());

	assert!(Rows
		.iter()
		.any(|Row| Row.Family == "Service" && Row.Member == "Encryption"));

	assert!(Rows
		.iter()
		.any(|Row| Row.Shape == "IPC" && Row.Member == "encryption:encrypt"));

	for Row in &Rows {
		if Row.Shape == "IPC" || Row.Shape == "Handler" {
			assert_eq!(Row.Capability, "Encryption");

			assert_eq!(Row.Owner, "Mountain");

			assert_eq!(Row.Tier, "Mountain");

			assert_eq!(
				Row.Implementation,
				Common::Surface::State::Implementation::Enum::Native
			);

			assert!(
				Row.State >= Common::Surface::State::Lifecycle::Enum::Implemented
			);
		}
	}

	let Count = crate::Surface::Projection::Capability::Validate("Encryption")
		.expect("capability rows validate");

	assert_eq!(Count, Rows.len());

	let Graph = crate::Surface::Projection::Capability::Graph("Encryption");

	assert_eq!(Graph.Nodes.len(), Rows.len());

	assert!(!Graph.Edges.is_empty());

	assert_eq!(
		crate::Surface::Projection::Capability::Instances("Encryption").len(),
		Rows.len()
	);

	let _ = crate::Surface::Projection::Capability::Measurement("Encryption");
}

use serde_json::json;

use super::{
	Available,
	Decrypt,
	Encrypt,
	Key,
};
