//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Test::GetterParity: GetterParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = OutputChannels::default();

		let Mutations = [
			("alpha", "Alpha", "a"),
			("beta", "Beta", "b"),
			("gamma", "Gamma", "c"),
		];

		for (Identifier, Name, Buffer) in Mutations {
			State
				.AddOrUpdate(
					Identifier.to_string(),

					OutputChannelStateDTO {
						Name:Name.to_string(),
						Buffer:Buffer.to_string(),
						..Default::default()
					},
				)
				.await;
		}

		assert_eq!(State.Count(), 3);

		assert!(State.Contains("alpha"));

		assert!(State.Contains("beta"));

		assert!(State.Contains("gamma"));

		assert!(!State.Contains("missing"));

		assert_eq!(
			State.Get("beta").map(|Channel| Channel.Buffer),

			Some("b".to_string())
		);

		assert!(State.Get("missing").is_none());

		let All = State.GetAll();

		assert_eq!(All.len(), 3);

		for (Identifier, Name, Buffer) in Mutations {
			let Channel = All.get(Identifier).expect("channel in GetAll");

			assert_eq!(Channel.Name, Name);

			assert_eq!(Channel.Buffer, Buffer);

			assert_eq!(
				State.Get(Identifier).map(|Stored| Stored.Name),

				Some(Name.to_string())
			);
		}

		// `GetAll` hands out detached clones: mutating one must not touch
		// state.
		let mut Detached = State.GetAll();

		if let Some(Channel) = Detached.get_mut("alpha") {
			Channel.Buffer.push_str("mutated");
		}

		assert_eq!(
			State.Get("alpha").map(|Channel| Channel.Buffer),

			Some("a".to_string())
		);

		State.Remove("beta").await;

		assert_eq!(State.Count(), 2);

		assert!(!State.Contains("beta"));

		assert_eq!(State.GetAll().len(), 2);

		assert!(State.Get("beta").is_none());
	});
}

use crate::ApplicationState::{
	DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	State::FeatureState::Surface::OutputChannels::SurfaceOutputChannels as OutputChannels,
};
