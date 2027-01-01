//! # LibraryMountain::IPC::ReactorConformance::VSCode::OutputChannels: VS Code output-channel oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::OutputChannels`.
//! - With `ReactorOutput`, exercises the real `OutputChannels` table and the
//!   `OutputChannelStateDTO` content methods against expectations taken from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/output/
//!   common/output.ts` (`OutputChannelRegistry` register/get/getChannels/
//!   removeChannel), `workbench/api/common/extHostOutput.ts` (`appendLine`,
//!   `append`, `clear`, `replace`) and
//!   `workbench/contrib/output/browser/outputServices.ts` (`append`, `clear`,
//!   `replace` delegate to the channel model), cited per check.
//! - Without `ReactorOutput`, the suite holds one `Unsupported` check naming
//!   the missing feature.
//!
//! ## Limits
//!
//! - VS Code's registry ignores a duplicate registration (`output.ts:289-294`);
//!   Mountain's insert-only-when-absent registration (`AddIfAbsent`, used by
//!   `OutputProvider::RegisterChannel`) is asserted to keep the existing row.
//!   The generic `AddOrUpdate` remains an explicit upsert used for state
//!   replacement after content commands.
//! - `OutputChannelStateDTO::Replace` replaces the whole buffer with the same
//!   10,000,000-byte cap as `Append`; the replace check uses it directly.
//! - VS Code emits `onDidRegisterChannel`/`onDidRemoveChannel` events and
//!   supports multi-source descriptors and log levels. Mountain's table holds
//!   only the channel DTO and has no change events, sources or log-level
//!   filtering; those behaviours live outside this suite.
//! - `GetAll` collects into a `BBTreeMap`, so checks assert membership and
//!   counts, not iteration order.
//! - Each check uses a fresh `OutputChannels::default()` and synthetic ids.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::OutputChannels` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::OutputChannels";

	#[cfg(feature = "ReactorOutput")]
	{
		use crate::{
			ApplicationState::{
				DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
				State::FeatureState::Surface::OutputChannels::SurfaceOutputChannels as OutputChannelsState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Registry = "VSCode::OutputChannels::Registry";

		let Content = "VSCode::OutputChannels::Content";

		let mut Checks:Vec<Check> = Vec::new();

		// Oracle: output.ts:289-304 (`registerChannel` stores a descriptor by
		// id, `getChannels` lists every registered descriptor and `getChannel`
		// returns the descriptor for an id or undefined).
		Checks.push(Verify(
			"register-distinct-channels",

			Registry,

			Family,

			|| {
				let State = OutputChannelsState::default();

				assert_eq!(State.Count(), 0);

				assert!(State.GetAll().is_empty());

				assert!(State.Get("out.first").is_none());

				Run(async {
					let First = OutputChannelStateDTO::Create(
						"First",

						Some("plaintext".to_string()),
					)
					.expect("create first channel");

					let Second = OutputChannelStateDTO::Create("Second", None)
						.expect("create second channel");

					State.AddOrUpdate("out.first".to_string(), First).await;

					State.AddOrUpdate("out.second".to_string(), Second).await;

					assert_eq!(State.Count(), 2);

					assert!(State.Contains("out.first"));

					assert!(State.Contains("out.second"));

					assert!(!State.Contains("out.third"));

					let Stored = State.Get("out.first").expect("first channel");

					assert_eq!(Stored.Name, "First");

					assert_eq!(
						Stored.LanguageIdentifier,

						Some("plaintext".to_string())
					);

					assert!(State.Get("out.third").is_none());

					let All = State.GetAll();

					assert_eq!(All.len(), 2);

					assert_eq!(
						All.get("out.first")
							.map(|Channel| Channel.Name.as_str()),

						Some("First")
					);

					assert_eq!(
						All.get("out.second")
							.map(|Channel| Channel.Name.as_str()),

						Some("Second")
					);
				});
			},
		));

		// Oracle: output.ts:314-320 (`removeChannel` deletes the channel for
		// the id and leaves the map intact otherwise) and
		// outputServices.test.ts:101-111 (disposing the active channel
		// preserves another open channel).
		Checks.push(Verify(
			"remove-channel-keeps-siblings",

			Registry,

			Family,

			|| {
				let State = OutputChannelsState::default();

				Run(async {
					State
						.AddOrUpdate(
							"out.first".to_string(),

							OutputChannelStateDTO::Create("First", None)
								.expect("create first channel"),
						)
						.await;

					State
						.AddOrUpdate(
							"out.second".to_string(),

							OutputChannelStateDTO::Create("Second", None)
								.expect("create second channel"),
						)
						.await;

					State.Remove("out.first").await;

					assert!(!State.Contains("out.first"));

					assert!(State.Get("out.first").is_none());

					assert_eq!(State.Count(), 1);

					assert_eq!(
						State.Get("out.second").expect("second channel").Name,

						"Second"
					);

					// Removing an absent id is a no-op for the remaining
					// channels.
					State.Remove("out.unknown").await;

					assert_eq!(State.Count(), 1);

					assert!(State.Get("out.second").is_some());
				});
			},
		));

		// Oracle: outputServices.test.ts:30-35 (each test removes every
		// registered channel before exercising the registry again) and :130-136
		// (after the service disposes its open channels,
		// `registry.getChannel(channel.id)` is undefined).
		Checks.push(Verify(
			"clear-empties-the-registry",

			Registry,

			Family,

			|| {
				let State = OutputChannelsState::default();

				Run(async {
					State
						.AddOrUpdate(
							"out.first".to_string(),

							OutputChannelStateDTO::Create("First", None)
								.expect("create first channel"),
						)
						.await;

					State
						.AddOrUpdate(
							"out.second".to_string(),

							OutputChannelStateDTO::Create("Second", None)
								.expect("create second channel"),
						)
						.await;

					assert_eq!(State.Count(), 2);

					State.Clear().await;

					assert_eq!(State.Count(), 0);

					assert!(State.GetAll().is_empty());

					assert!(!State.Contains("out.first"));

					assert!(State.Get("out.second").is_none());

					State
						.AddOrUpdate(
							"out.after".to_string(),

							OutputChannelStateDTO::Create("After", None)
								.expect("create channel after clear"),
						)
						.await;

					assert_eq!(State.Count(), 1);

					assert_eq!(
						State
							.Get("out.after")
							.expect("channel after clear")
							.Name,

						"After"
					);
				});
			},
		));

		// Oracle: output.ts:289-294 (`registerChannel` ignores a descriptor
		// when its id is already present) and outputServices.test.ts:30-35
		// (duplicate registration never replaces a live channel). Mountain's
		// insert-only-when-absent registration keeps the first row untouched
		// and reports the duplicate.
		Checks.push(Verify(
			"duplicate-registration-keeps-existing",

			Registry,

			Family,

			|| {
				let State = OutputChannelsState::default();

				Run(async {
					let First = OutputChannelStateDTO::Create(
						"First",

						Some("plaintext".to_string()),
					)
					.expect("create first channel");

					let Replacement =
						OutputChannelStateDTO::Create("Replacement", None)
							.expect("create replacement");

					assert!(
						State
							.OutputChannels
							.AddIfAbsent("out.first".to_string(), First)
							.await
					);

					assert!(
						!State
							.OutputChannels
							.AddIfAbsent(
								"out.first".to_string(),

								Replacement,
							)
							.await
					);

					assert_eq!(State.Count(), 1);

					let Stored =
						State.Get("out.first").expect("first channel");

					assert_eq!(Stored.Name, "First");

					assert_eq!(
						Stored.LanguageIdentifier,

						Some("plaintext".to_string())
					);
				});
			},
		));

		// Oracle: extHostOutput.ts:48-54 and :80-87 (`appendLine(value)`
		// appends `value + '\n'`; `append(value)` logs the value; `offset`
		// advances by the UTF-8 byte length of the appended message) and
		// outputServices.ts:75-77 (`append` forwards the output to the channel
		// model).
		Checks.push(Verify(
			"append-accumulates-in-order",

			Content,

			Family,

			|| {
				let State = OutputChannelsState::default();

				let mut Channel = OutputChannelStateDTO::Create(
					"Build",

					Some("log".to_string()),
				)
				.expect("create channel");

				assert_eq!(Channel.GetBufferSize(), 0);

				Channel.Append("hello").expect("append hello");

				Channel.Append(" ").expect("append separator");

				Channel.Append("world").expect("append world");

				Channel.Append("line\n").expect("append a line");

				Run(async {
					State.AddOrUpdate("out.build".to_string(), Channel).await;

					let Stored =
						State.Get("out.build").expect("stored channel");

					assert_eq!(Stored.Buffer, "hello worldline\n");

					assert_eq!(
						Stored.GetBufferSize(),

						"hello worldline\n".len()
					);
				});
			},
		));

		// Oracle: extHostOutput.ts:56-60 (`clear` truncates the channel buffer
		// up to the current offset) and outputServices.ts:83-85 (`clear`
		// forwards to the channel model), with later appends starting from an
		// empty buffer.
		Checks.push(Verify(
			"clear-empties-buffer-and-allows-append",

			Content,

			Family,

			|| {
				let State = OutputChannelsState::default();

				let mut Channel = OutputChannelStateDTO::Create("Build", None)
					.expect("create channel");

				Channel.Append("first").expect("append first");

				Run(async {
					State.AddOrUpdate("out.build".to_string(), Channel).await;

					let mut Stored =
						State.Get("out.build").expect("stored channel");

					Stored.Clear();

					State.AddOrUpdate("out.build".to_string(), Stored).await;

					let Cleared =
						State.Get("out.build").expect("cleared channel");

					assert_eq!(Cleared.Buffer, "");

					assert_eq!(Cleared.GetBufferSize(), 0);

					let mut Again = Cleared;

					Again.Append("second").expect("append after clear");

					State.AddOrUpdate("out.build".to_string(), Again).await;

					let Stored =
						State.Get("out.build").expect("channel after append");

					assert_eq!(Stored.Buffer, "second");

					assert_eq!(Stored.GetBufferSize(), "second".len());
				});
			},
		));

		// Oracle: extHostOutput.ts:62-68 (`replace(value)` sends the Replace
		// update for the whole buffer) and outputServices.ts:87-89 (`replace`
		// forwards the replacement to the channel model). The DTO `Replace`
		// method owns the whole-buffer replacement and the 10,000,000-byte cap.
		Checks.push(Verify(
			"replace-replaces-buffer",

			Content,

			Family,

			|| {
				let State = OutputChannelsState::default();

				let mut Channel = OutputChannelStateDTO::Create("Build", None)
					.expect("create channel");

				Channel.Append("old content").expect("append old content");

				Run(async {
					State.AddOrUpdate("out.build".to_string(), Channel).await;

					let mut Stored =
						State.Get("out.build").expect("stored channel");

					Stored.Replace("new").expect("replace buffer");

					State.AddOrUpdate("out.build".to_string(), Stored).await;

					let Replaced =
						State.Get("out.build").expect("replaced channel");

					assert_eq!(Replaced.Buffer, "new");

					assert_eq!(Replaced.GetBufferSize(), "new".len());
				});
			},
		));

		// Descriptor coverage: the canonical SurfaceDescriptor projection
		// attributes every output:* wire/handler row, the createOutputChannel
		// Surface row and the OutputChannel Service row to the OutputChannel
		// capability with the Mountain owner/native implementation; the
		// capability query projects them into canonical Container<SurfaceKind>
		// rows and their Link<Owns> ownership edges.
		Checks.push(Verify(
			"descriptor-capability-coverage",

			"VSCode::OutputChannels::Descriptor",

			Family,

			|| {
				let Rows =
					crate::Surface::Projection::Capability::Rows("OutputChannel");

				assert!(!Rows.is_empty());

				assert!(Rows.iter().any(|Row| {
					Row.Body.Family == "Service" && Row.Body.Member == "OutputChannel"
				}));

				assert!(Rows.iter().any(|Row| {
					Row.Body.Shape == "IPC" && Row.Body.Member == "output:create"
				}));

				for Row in &Rows {
					if Row.Body.Shape == "IPC" || Row.Body.Shape == "Handler" {
						assert_eq!(Row.Body.Capability, "OutputChannel");

						assert_eq!(Row.Body.Owner, "Mountain");

						assert_eq!(Row.Body.Tier, "Mountain");

						assert_eq!(
							Row.Body.Implementation,

							Common::Surface::State::Implementation::Enum::Native
						);

						assert!(
							Row.Body.State
								>= Common::Surface::State::Lifecycle::Enum::Implemented
						);
					}
				}

				let Count =
					crate::Surface::Projection::Capability::Validate(
						"OutputChannel",
					)
					.expect("capability rows validate");

				assert_eq!(Count, Rows.len());

				let Graph =
					crate::Surface::Projection::Capability::Graph("OutputChannel");

				assert_eq!(
					Graph
						.Containers
						.iter()
						.filter(|Each| matches!(
							Each,

							Common::Notice::ContainerRef::Resolved(_, TypeTag)
								if TypeTag.as_str() == "SurfaceDescriptor"
						))
						.count(),

					Rows.len()
				);

				assert!(!Graph.Links.is_empty());

				Graph.Validate().expect("capability container graph validates");

				assert!(Graph.Is_Acyclic());

				assert_eq!(
					crate::Surface::Projection::Capability::Instances(
						"OutputChannel"
					)
					.len(),

					Rows.len()
				);

				let _ =
					crate::Surface::Projection::Capability::Measurement(
						"OutputChannel",
					);
			},
		));

		Suite::new("VSCode::OutputChannels", Family, Checks)
	}

	#[cfg(not(feature = "ReactorOutput"))]
	{
		Suite::new(
			"VSCode::OutputChannels",

			Family,

			vec![Check::Unsupported(
				"VSCode::OutputChannels::Registry/feature-off",

				"VSCode::OutputChannels::Registry",

				Family,

				"ReactorOutput not compiled: no output-channel state reactor is available to exercise",
			)],
		)
	}
}
