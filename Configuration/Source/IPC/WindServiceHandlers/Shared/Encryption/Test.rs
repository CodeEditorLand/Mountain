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

use serde_json::json;

use super::{
	Available,
	Decrypt,
	Encrypt,
	Key,
};
