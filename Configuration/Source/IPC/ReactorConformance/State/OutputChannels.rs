//! # LibraryMountain::IPC::ReactorConformance::State::OutputChannels: output-channel reactor checks
//!
//! ## Contract
//!
//! - With `ReactorOutput`, exercises channel upsert, removal, clearing,
//!   detached reads, append/replace/clear content, visibility and reveal
//!   through the real `OutputChannels` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `OutputChannels` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorOutput")]
	{
		use crate::{
			ApplicationState::{
				DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
				State::FeatureState::Surface::OutputChannels::SurfaceOutputChannels as OutputChannels,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "OutputChannels";

		let AddOrUpdate = "OutputChannels::AddOrUpdate";

		let Remove = "OutputChannels::Remove";

		let Clear = "OutputChannels::Clear";

		let AppendContent = "OutputChannels::AppendContent";

		let ReplaceContent = "OutputChannels::ReplaceContent";

		let ClearContent = "OutputChannels::ClearContent";

		let Reveal = "OutputChannels::Reveal";

		let Channel = |Name:&str, Buffer:&str| {
			OutputChannelStateDTO {
				Name:Name.to_string(),

				Buffer:Buffer.to_string(),

				..Default::default()
			}
		};

		Suite::new(
			"State::OutputChannels",

			Family,

			vec![
				Verify(
					"upsert-and-detached-reads",

					AddOrUpdate,

					Family,

					|| {
						let State = OutputChannels::default();

						Run(async {
							State
								.AddOrUpdate(
									"alpha".to_string(),

									Channel("Alpha", "a"),
								)
								.await;

							State
								.AddOrUpdate(
									"beta".to_string(),

									Channel("Beta", "b"),
								)
								.await;

							assert_eq!(State.Count(), 2);

							assert!(State.Contains("alpha"));

							assert!(State.Contains("beta"));

							assert!(!State.Contains("missing"));

							assert_eq!(
								State.Get("beta").map(|Channel| Channel.Buffer),

								Some("b".to_string())
							);

							assert!(State.Get("missing").is_none());

							let mut Detached = State.GetAll();

							if let Some(Channel) = Detached.get_mut("alpha") {
								Channel.Buffer.push_str("mutated");
							}

							assert_eq!(
								State
									.Get("alpha")
									.map(|Channel| Channel.Buffer),

								Some("a".to_string())
							);

							State
								.AddOrUpdate(
									"alpha".to_string(),

									Channel("Alpha 2", "updated"),
								)
								.await;

							assert_eq!(State.Count(), 2);

							assert_eq!(
								State
									.Get("alpha")
									.map(|Channel| Channel.Buffer),

								Some("updated".to_string())
							);
						});
					},
				),

				Verify("remove-drops-one-channel", Remove, Family, || {
					let State = OutputChannels::default();

					Run(async {
						State
							.AddOrUpdate(
								"alpha".to_string(),

								Channel("Alpha", "a"),
							)
							.await;

						State
							.AddOrUpdate(
								"beta".to_string(),

								Channel("Beta", "b"),
							)
							.await;

						State.Remove("beta").await;

						assert_eq!(State.Count(), 1);

						assert!(!State.Contains("beta"));

						assert!(State.Get("beta").is_none());

						assert_eq!(State.GetAll().len(), 1);

						State.Remove("absent").await;

						assert_eq!(State.Count(), 1);
					});
				}),

				Verify("clear-empties-every-channel", Clear, Family, || {
					let State = OutputChannels::default();

					Run(async {
						State
							.AddOrUpdate(
								"alpha".to_string(),

								Channel("Alpha", "a"),
							)
							.await;

						State
							.AddOrUpdate(
								"beta".to_string(),

								Channel("Beta", "b"),
							)
							.await;

						State.Clear().await;

						assert_eq!(State.Count(), 0);

						assert!(State.GetAll().is_empty());
					});
				}),

				Verify("append-existing-only", AppendContent, Family, || {
					let State = OutputChannels::default();

					Run(async {
						State
							.AddOrUpdate(
								"build".to_string(),

								Channel("Build", ""),
							)
							.await;

						let Handle = &State.OutputChannels;

						assert_eq!(
							Handle.AppendContent("build", "hello").await,

							Some(())
						);

						assert_eq!(
							State.Get("build").map(|Channel| Channel.Buffer),

							Some("hello".to_string())
						);

						assert_eq!(
							Handle.AppendContent("missing", "x").await,

							None
						);

						assert!(!State.Contains("missing"));
					});
				}),

				Verify("replace-existing-only", ReplaceContent, Family, || {
					let State = OutputChannels::default();

					Run(async {
						State
							.AddOrUpdate(
								"build".to_string(),

								Channel("Build", "old"),
							)
							.await;

						let Handle = &State.OutputChannels;

						assert_eq!(
							Handle.ReplaceContent("build", "fresh").await,

							Some(())
						);

						assert_eq!(
							State.Get("build").map(|Channel| Channel.Buffer),

							Some("fresh".to_string())
						);

						assert_eq!(
							Handle.ReplaceContent("missing", "x").await,

							None
						);

						assert!(!State.Contains("missing"));
					});
				}),

				Verify("clear-existing-only", ClearContent, Family, || {
					let State = OutputChannels::default();

					Run(async {
						State
							.AddOrUpdate(
								"build".to_string(),

								Channel("Build", "old"),
							)
							.await;

						let Handle = &State.OutputChannels;

						assert_eq!(
							Handle.ClearContent("build").await,

							Some(())
						);

						assert_eq!(
							State.Get("build").map(|Channel| Channel.Buffer),

							Some(String::new())
						);

						assert_eq!(Handle.ClearContent("missing").await, None);
					});
				}),

				Verify(
					"reveals-target-and-hides-peers",

					Reveal,

					Family,

					|| {
						let State = OutputChannels::default();

						Run(async {
							State
								.AddOrUpdate(
									"build".to_string(),

									OutputChannelStateDTO {
										Name:"Build".to_string(),

										..Default::default()
									},
								)
								.await;

							State
								.AddOrUpdate(
									"other".to_string(),

									OutputChannelStateDTO {
										Name:"Other".to_string(),

										IsVisible:true,

										..Default::default()
									},
								)
								.await;

							let Handle = &State.OutputChannels;

							assert_eq!(
								Handle.SetVisibility("build", true).await,

								Some(())
							);

							assert_eq!(
								State
									.Get("build")
									.map(|Channel| Channel.IsVisible),

								Some(true)
							);

							assert_eq!(
								Handle.SetVisibility("missing", true).await,

								None
							);

							assert_eq!(Handle.Reveal("build").await, Some(()));

							assert_eq!(
								State
									.Get("other")
									.map(|Channel| Channel.IsVisible),

								Some(false)
							);

							assert_eq!(
								State
									.Get("build")
									.map(|Channel| Channel.IsVisible),

								Some(true)
							);

							// Revealing an unknown channel still hides every
							// other channel, then reports that the target was
							// absent.
							assert_eq!(Handle.Reveal("missing").await, None);

							assert_eq!(
								State
									.Get("build")
									.map(|Channel| Channel.IsVisible),

								Some(false)
							);

							assert_eq!(
								State
									.Get("other")
									.map(|Channel| Channel.IsVisible),

								Some(false)
							);
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorOutput"))]
	{
		Unsupported("State::OutputChannels", "OutputChannels", "ReactorOutput")
	}
}
