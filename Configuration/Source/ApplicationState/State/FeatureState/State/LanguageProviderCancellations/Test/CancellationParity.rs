//! # LibraryMountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations::Test::CancellationParity: CancellationParity

#[test]
fn Fn() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = FeatureState::default();

		let Cancellations = &State.LanguageProviderCancellations;

		let (Sender, mut Receiver) = tokio::sync::watch::channel(false);

		Cancellations.Register("req-1".to_string(), Sender).await;

		assert!(Cancellations.Contains("req-1"));

		assert_eq!(Cancellations.Len(), 1);

		// A sender read from the snapshot flips the same watch channel.
		let Cloned = Cancellations.Sender("req-1").expect("registered sender");

		Cloned.send(true).expect("send cancellation");

		Receiver.changed().await.expect("changed");

		assert!(*Receiver.borrow());

		// Taking removes the entry and returns the stored sender.
		let Taken = Cancellations
			.Take("req-1".to_string())
			.await
			.expect("taken sender");

		Taken.send(false).expect("send after take");

		Receiver.changed().await.expect("changed again");

		assert!(!*Receiver.borrow());

		assert!(!Cancellations.Contains("req-1"));

		assert!(Cancellations.IsEmpty());

		assert!(Cancellations.Take("req-1".to_string()).await.is_none());

		// Replacement overwrites in place: the map keeps one entry and the
		// previous sender is dropped.
		let (FirstSender, mut FirstReceiver) =
			tokio::sync::watch::channel(false);

		let (SecondSender, mut SecondReceiver) =
			tokio::sync::watch::channel(false);

		Cancellations.Register("req-2".to_string(), FirstSender).await;

		Cancellations.Register("req-2".to_string(), SecondSender).await;

		assert_eq!(Cancellations.Len(), 1);

		assert!(FirstReceiver.has_changed().is_err());

		let Stored = Cancellations
			.Take("req-2".to_string())
			.await
			.expect("stored sender");

		Stored.send(true).expect("send replacement");

		SecondReceiver.changed().await.expect("replacement changed");

		assert!(*SecondReceiver.borrow());
	});
}

use crate::ApplicationState::State::FeatureState::State::Struct as FeatureState;
