//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Test::IdentifierAndRevivedParity: IdentifierAndRevivedParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TerminalState::default();

		// Identifiers start at 1 and increment by one per allocation.
		assert_eq!(State.GetNextTerminalIdentifier().await, 1);

		assert_eq!(State.GetNextTerminalIdentifier().await, 2);

		assert_eq!(State.GetNextTerminalIdentifier().await, 3);

		// Revived mappings are stored per old id and popped exactly once.
		State.InsertRevivedID(10, 3).await;

		State.InsertRevivedID(11, 4).await;

		assert_eq!(State.PopRevivedID(10).await, Some(3));

		assert_eq!(State.PopRevivedID(10).await, None);

		assert_eq!(State.PopRevivedID(11).await, Some(4));

		assert_eq!(State.PopRevivedID(11).await, None);

		assert_eq!(State.PopRevivedID(99).await, None);

		// Inserting the same old id again replaces its mapping.
		State.InsertRevivedID(10, 5).await;

		State.InsertRevivedID(10, 6).await;

		assert_eq!(State.PopRevivedID(10).await, Some(6));

		// Clearing active terminals leaves revived mappings and the identifier
		// counter untouched, matching the default `Clear`.
		State.InsertRevivedID(20, 9).await;

		State.Clear().await;

		assert_eq!(State.PopRevivedID(20).await, Some(9));

		assert_eq!(State.GetNextTerminalIdentifier().await, 4);
	});
}

use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState as TerminalState;
