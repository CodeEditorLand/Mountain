//! # LibraryMountain::IPC::ReactorConformance::DomainCommands: behavioural conformance for the domain command slice
//!
//! ## Contract
//!
//! - With `ReactorDomainCommands`, builds one behavioural suite named
//!   `"DomainCommands::DescriptorsAndProactor"` for family `"DomainCommands"`.
//!   Every check derives its rows from the live
//!   `CommandDescriptor::All::Domain::Fn()` table and never hard-codes a row
//!   count or a wire list.
//! - `DomainCommands::Descriptors` checks that every row has non-empty wire,
//!   capability, target and result layout, the `ReactorDomainCommands` feature
//!   gate, `Fallback::Legacy`, a documented routing contract and a strict
//!   ascending unique wire order, and that each row's channel text, parsed
//!   channel and priority-derived lane agree with `Common::IPC::Channel`.
//! - `DomainCommands::Plan` checks that `Plan::Available` covers every
//!   descriptor capability exactly once, `Plan::Requirements` mirrors every
//!   row's capability and fallback, `Plan::Current` is the cached pointer and
//!   equals a fresh assembly routing every row natively, and the coverage
//!   summary agrees with the planned resolutions.
//! - `DomainCommands::Decode` checks that valid arguments decode to a typed
//!   command naming the descriptor wire, that no-argument rows ignore extra
//!   arguments, and that malformed arguments produce a structured decoder error
//!   naming the offending argument.
//! - `DomainCommands::DetachedDispatch` dispatches every `Detached` row through
//!   `Dispatch::Try`, `Dispatch::TryWithPlan` and `Dispatch::TryWithContext`
//!   with a detached context and valid minimal arguments derived from the
//!   descriptor argument specs: the three entries agree, each answers
//!   `Some(Ok(_))` or a non-empty `Some(Err(_))`, null-layout rows acknowledge
//!   `Value::Null`, and malformed arguments answer the same structured error
//!   without running the handler.
//! - `DomainCommands::ContextGate` checks the detached `ExecutionContext`
//!   satisfaction matrix and that every `Runtime`/`RuntimeAndHandle` row falls
//!   through to `None` from all detached entries (even with malformed
//!   arguments) while still decoding valid arguments; no real handler is called
//!   for those rows.
//! - `DomainCommands::PlanRouting` checks that removing one row's capability
//!   from a clone of `Plan::Available` resolves that capability to
//!   `Route::Legacy` and makes every dispatch entry return `None` before
//!   decoding, that `Unavailable`/`Degraded` plans answer their documented
//!   structured errors, and that unknown wires return `None` everywhere.
//! - `DomainCommands::Proactor` exercises `Proactor` directly and through
//!   `Reactor::Actor::spawn_proactor`: one completion fulfils its reply and
//!   emits one `Completed` event, sequentially sent completions deliver replies
//!   and events in FIFO order, concurrent completions fulfil each own reply and
//!   emit one matching event each, and concurrent detached dispatches through
//!   the process-wide proactor keep completion parity.
//! - Without `ReactorDomainCommands`, one `Unsupported` check is reported for
//!   family `"DomainCommands"` naming the missing feature.
//!
//! ## Limits
//!
//! - The suite exercises only the public descriptor, decode, plan, dispatch,
//!   context and proactor surface. It never constructs an
//!   `ExecutionContext::Struct::Create` (no Tauri `AppHandle` or
//!   `ApplicationRunTime`), so runtime-dependent handlers are never executed:
//!   their detached fall-through and decode shapes are checked instead.
//! - Detached rows are dispatched for real; non-ack rows may return either a
//!   value or a handler error depending on process state (for example an unset
//!   environment variable), so only the `null`-layout rows are pinned to
//!   `Ok(Value::Null)`.
//! - The plan checks derive their expectations from the live descriptor table
//!   and the substrate plan contract; they do not pin a volatile row count.
//! - The proactor checks use fresh local proactors and short bounded message
//!   batches; the process-wide detached dispatch check only relies on
//!   completion parity of acknowledgement rows.

use Reactor::Conformance::Suite::Suite;

/// Family name reported for every check in this suite.
pub(super) const Family: &str = "DomainCommands";

/// Builds the `DomainCommands` behavioural suite.
pub fn Fn() -> Suite {
	#[cfg(feature = "ReactorDomainCommands")]
	{
		Active::Fn()
	}

	#[cfg(not(feature = "ReactorDomainCommands"))]
	{
		super::State::Unsupported(
			"DomainCommands::DescriptorsAndProactor",
			Family,
			"ReactorDomainCommands",
		)
	}
}

#[cfg(feature = "ReactorDomainCommands")]
mod Active {
	use std::str::FromStr;

	use Common::IPC::Channel::Enum as Channel;
	use Reactor::Actor::Outbox::Outbox;
	use Reactor::Actor::Proactor::Proactor;
	use Reactor::Actor::ProactorHandle::ProactorHandle;
	use Reactor::Actor::Spawn_Proactor::spawn_proactor;
	use Reactor::Capability::Capability::Capability;
	use Reactor::Capability::Fallback::Fallback as FallbackPolicy;
	use Reactor::Capability::Plan::Plan as CapabilityPlan;
	use Reactor::Capability::Route::Route;
	use Reactor::Conformance::Check::Check as Conformance_Check;
	use Reactor::Conformance::Suite::Suite;
	use Reactor::Routing::Contract::Contract;
	use serde_json::{Map, Value, json};
	use tokio::sync::{mpsc, oneshot};

	use crate::IPC::{
		CommandDescriptor::{
			All,
			ArgKind,
			ArgSource,
			ArgSpec,
			CommandDescriptor,
			Context,
			Find,
			Lane,
			ResultKind,
		},
		CommandRuntime::{
			Decode,
			Dispatch as Command_Dispatch,
			ExecutionContext,
			Plan as CommandPlan,
			Proactor::{Completion, Event, Struct as Proactor_Struct},
			Slice,
		},
		ReactorConformance::{
			Runtime::Run as Shared_Run,
			State::Check::Fn as Verify,
		},
	};

	const Descriptors_Endpoint: &str = "DomainCommands::Descriptors";

	const Plan_Endpoint: &str = "DomainCommands::Plan";

	const Decode_Endpoint: &str = "DomainCommands::Decode";

	const Detached_Endpoint: &str = "DomainCommands::DetachedDispatch";

	const Context_Endpoint: &str = "DomainCommands::ContextGate";

	const Routing_Endpoint: &str = "DomainCommands::PlanRouting";

	const Proactor_Endpoint: &str = "DomainCommands::Proactor";

	/// A valid minimal value for one declared argument kind.
	fn Valid(Spec: &ArgSpec::ArgumentSpec) -> Value {
		match Spec.kind {
			ArgKind::ArgumentKind::String
			| ArgKind::ArgumentKind::Path
			| ArgKind::ArgumentKind::Content => json!("land-conformance"),

			ArgKind::ArgumentKind::JSON => {
				if Spec.required {
					json!("land-conformance")
				} else {
					Value::Null
				}
			},

			ArgKind::ArgumentKind::Bool => json!(false),

			ArgKind::ArgumentKind::Number => json!(1),
		}
	}

	/// Writes `Raw` at the positional or object slot `Spec` declares.
	fn Place(Slots: &mut Vec<Value>, Spec: &ArgSpec::ArgumentSpec, Raw: Value) {
		match Spec.source {
			ArgSource::ArgumentSource::Positional(Index) => {
				if Slots.len() <= Index {
					Slots.resize(Index + 1, Value::Null);
				}

				Slots[Index] = Raw;
			},

			ArgSource::ArgumentSource::Named(Key) => {
				if Slots.is_empty() {
					Slots.push(Value::Object(Map::new()));
				}

				if !Slots[0].is_object() {
					Slots[0] = Value::Object(Map::new());
				}

				Slots[0]
					.as_object_mut()
					.expect("argument object slot")
					.insert(Key.to_string(), Raw);
			},

			ArgSource::ArgumentSource::Field { index, key } => {
				if Slots.len() <= index {
					Slots.resize(index + 1, Value::Null);
				}

				if !Slots[index].is_object() {
					Slots[index] = Value::Object(Map::new());
				}

				Slots[index]
					.as_object_mut()
					.expect("argument object slot")
					.insert(key.to_string(), Raw);
			},
		}
	}

	/// Builds minimal valid arguments for every declared argument of
	/// `Descriptor`.
	fn Valid_Args(
		Descriptor: &CommandDescriptor::CommandDescriptor,
	) -> Vec<Value> {
		let mut Slots: Vec<Value> = Vec::new();

		for Spec in Descriptor.args {
			Place(&mut Slots, Spec, Valid(Spec));
		}

		Slots
	}

	/// Builds arguments that fail the descriptor's own decode validation and
	/// the argument-name fragment the structured error must contain.
	fn Malformed(
		Descriptor: &CommandDescriptor::CommandDescriptor,
	) -> Option<(Vec<Value>, &'static str)> {
		if let Some(Required) =
			Descriptor.args.iter().find(|Spec| Spec.required)
		{
			return Some((Vec::new(), Required.name));
		}

		let Spec = Descriptor.args.iter().find(|Spec| {
			matches!(
				Spec.kind,
				ArgKind::ArgumentKind::String | ArgKind::ArgumentKind::Number
			)
		})?;

		let Wrong = match Spec.kind {
			ArgKind::ArgumentKind::String => json!(42),

			ArgKind::ArgumentKind::Number => json!("not-a-number"),

			_ => return None,
		};

		let mut Slots: Vec<Value> = Vec::new();

		Place(&mut Slots, Spec, Wrong);

		Some((Slots, Spec.name))
	}

	/// Builds the `DomainCommands` behavioural suite from the live descriptor
	/// table.
	pub(super) fn Fn() -> Suite {
		let mut Checks: Vec<Conformance_Check> = Vec::new();

		Checks.extend(Descriptor_Checks());

		Checks.extend(Plan_Checks());

		Checks.extend(Decode_Checks());

		Checks.extend(Detached_Checks());

		Checks.extend(Context_Checks());

		Checks.extend(Routing_Checks());

		Checks.extend(Proactor_Checks());

		Suite::new(
			"DomainCommands::DescriptorsAndProactor",
			super::Family,
			Checks,
		)
	}

	/// Descriptor-table metadata and channel/lane checks.
	fn Descriptor_Checks() -> Vec<Conformance_Check> {
		vec![
			Verify(
				"metadata-complete",
				Descriptors_Endpoint,
				super::Family,
				|| {
					let Descriptors = All::Fn();

					assert!(
						!Descriptors.is_empty(),
						"descriptor table must not be empty"
					);

					for Descriptor in Descriptors {
						let Wire = Descriptor.wire;

						assert!(
							!Wire.is_empty(),
							"descriptor wire must not be empty"
						);

						assert!(
							!Descriptor.capability.as_str().is_empty(),
							"{Wire}: capability id must not be empty"
						);

						assert!(
							!Descriptor.target.is_empty(),
							"{Wire}: target must not be empty"
						);

						assert!(
							!Descriptor.result_layout.is_empty(),
							"{Wire}: result_layout must not be empty"
						);

						assert_eq!(
							Descriptor.feature_gate,
							Some("ReactorDomainCommands"),
							"{Wire}: feature gate must name ReactorDomainCommands"
						);

						assert_eq!(
							Descriptor.fallback,
							FallbackPolicy::Legacy,
							"{Wire}: fallback must be Legacy"
						);

						assert_eq!(
							Descriptor.result,
							ResultKind::ReactorDescriptorResultKind::JSON,
							"{Wire}: result encoding must be JSON"
						);

						let Declared = Descriptor.contract;

						assert!(
							Declared == Contract::ReadOnlyRequest()
								|| Declared == Contract::Request()
								|| Declared == Contract::Event()
								|| Declared == Contract::Notification(),
							"{Wire}: contract {Declared:?} is not a documented routing contract"
						);

						for Spec in Descriptor.args {
							assert!(
								!Spec.name.is_empty(),
								"{Wire}: declared argument name must not be empty"
							);
						}
					}
				},
			),
			Verify(
				"wire-order-and-channel-lane",
				Descriptors_Endpoint,
				super::Family,
				|| {
					let Descriptors = All::Fn();

					for Pair in Descriptors.windows(2) {
						assert!(
							Pair[0].wire < Pair[1].wire,
							"descriptor table is not strictly ascending by wire: {} then {}",
							Pair[0].wire,
							Pair[1].wire
						);
					}

					for Descriptor in Descriptors {
						let Wire = Descriptor.wire;

						assert_eq!(
							Descriptor.channel.AsStr(),
							Wire,
							"{Wire}: channel text must equal the wire"
						);

						assert_eq!(
							Channel::from_str(Wire)
								.expect("wire parses as a Common channel"),
							Descriptor.channel,
							"{Wire}: wire must parse to the descriptor channel"
						);

						assert_eq!(
							Descriptor.lane,
							Lane::ReactorDescriptorLaneEnum::from(
								Descriptor.channel.Priority()
							),
							"{Wire}: lane must derive from the channel priority"
						);

						let Found = Find::Fn(Wire).unwrap_or_else(|| {
							panic!("{Wire}: Find::Fn must find the table row")
						});

						assert!(
							std::ptr::eq(Found, Descriptor),
							"{Wire}: Find::Fn must return the table row"
						);
					}
				},
			),
		]
	}

	/// Plan coverage, requirements, cache stability and summary checks.
	fn Plan_Checks() -> Vec<Conformance_Check> {
		vec![
			Verify(
				"available-covers-descriptors",
				Plan_Endpoint,
				super::Family,
				|| {
					let Descriptors = All::Fn();

					let Available =
						CommandPlan::Available::Fn::<Slice::Domain>();

					let mut Distinct: BBTreeSet<Capability> = BBTreeSet::new();

					for Descriptor in Descriptors {
						assert!(
							Available.contains(Descriptor.capability),
							"{}: Available must contain capability {}",
							Descriptor.wire,
							Descriptor.capability.as_str()
						);

						Distinct.insert(Descriptor.capability);
					}

					assert_eq!(
						Available.len(),
						Distinct.len(),
						"Available must hold exactly the distinct descriptor capabilities"
					);

					let IDs: Vec<Capability> = Available.iter().collect();

					for Pair in IDs.windows(2) {
						assert!(
							Pair[0] < Pair[1],
							"Available capabilities must be sorted and unique"
						);
					}
				},
			),
			Verify(
				"requirements-match-descriptors",
				Plan_Endpoint,
				super::Family,
				|| {
					let Descriptors = All::Fn();

					let Requirements =
						CommandPlan::Requirements::Fn::<Slice::Domain>();

					assert_eq!(
						Requirements.len(),
						Descriptors.len(),
						"Requirements must hold one entry per descriptor row"
					);

					for (Entry, Descriptor) in
						Requirements.iter().zip(Descriptors.iter())
					{
						assert_eq!(
							Entry.capability, Descriptor.capability,
							"{}: requirement capability",
							Descriptor.wire
						);

						assert_eq!(
							Entry.fallback, Descriptor.fallback,
							"{}: requirement fallback",
							Descriptor.wire
						);
					}
				},
			),
			Verify(
				"current-stable-and-native",
				Plan_Endpoint,
				super::Family,
				|| {
					let Descriptors = All::Fn();

					let First = CommandPlan::Current::Fn::<Slice::Domain>();

					let Second = CommandPlan::Current::Fn::<Slice::Domain>();

					assert!(
						std::ptr::eq(First, Second),
						"Plan::Current::Fn must return the same cached plan"
					);

					let Assembled = CapabilityPlan::assemble(
						&CommandPlan::Requirements::Fn::<Slice::Domain>(),
						&CommandPlan::Available::Fn::<Slice::Domain>(),
					);

					assert_eq!(
						*First, Assembled,
						"cached plan must equal a fresh assembly"
					);

					for Descriptor in Descriptors {
						assert_eq!(
							First.resolve(Descriptor.capability),
							Some(Route::Native),
							"{}: default plan must route natively",
							Descriptor.wire
						);
					}
				},
			),
			Verify("coverage-consistent", Plan_Endpoint, super::Family, || {
				let Current = CommandPlan::Current::Fn::<Slice::Domain>();

				let Coverage = Current.coverage();

				let Resolutions = Current.resolutions();

				assert_eq!(
					Coverage.total.Value(),
					Resolutions.len() as u64,
					"coverage total must equal the planned resolutions"
				);

				assert_eq!(
					Coverage.total.Value(),
					Current.len() as u64,
					"plan len must equal the planned resolutions"
				);

				let Native = Resolutions
					.iter()
					.filter(|Entry| Entry.route == Route::Native)
					.count();

				let Legacy = Resolutions
					.iter()
					.filter(|Entry| Entry.route == Route::Legacy)
					.count();

				let Degraded = Resolutions
					.iter()
					.filter(|Entry| Entry.route == Route::Degraded)
					.count();

				let Unavailable = Resolutions
					.iter()
					.filter(|Entry| Entry.route == Route::Unavailable)
					.count();

				assert_eq!(
					Coverage.available.Value(),
					Native as u64,
					"coverage available count"
				);

				assert_eq!(
					Coverage.legacy.Value(),
					Legacy as u64,
					"coverage legacy count"
				);

				assert_eq!(
					Coverage.degraded.Value(),
					Degraded as u64,
					"coverage degraded count"
				);

				assert_eq!(
					Coverage.unavailable.Value(),
					Unavailable as u64,
					"coverage unavailable count"
				);

				assert_eq!(
					Coverage.missing.Value(),
					Coverage.total.Value() - Coverage.available.Value(),
					"coverage missing count"
				);

				assert_eq!(
					Coverage.fallback.Value(),
					Coverage.legacy.Value() + Coverage.degraded.Value(),
					"coverage fallback count"
				);

				assert!(
					Coverage
						.missing_capabilities
						.windows(2)
						.all(|Pair| Pair[0] < Pair[1]),
					"missing capabilities must be sorted and unique"
				);

				assert_eq!(
					Coverage.missing.Value(),
					0,
					"default plan must miss no descriptor capability: {:?}",
					Coverage.missing_capabilities
				);

				assert_eq!(Coverage.legacy.Value(), 0);

				assert_eq!(Coverage.degraded.Value(), 0);

				assert_eq!(Coverage.unavailable.Value(), 0);

				assert!(
					Coverage.is_complete(),
					"default plan must be complete"
				);
			}),
		]
	}

	/// Decode shape checks that never execute a handler.
	fn Decode_Checks() -> Vec<Conformance_Check> {
		vec![
			Verify("valid-args-decode", Decode_Endpoint, super::Family, || {
				for Descriptor in All::Fn() {
					let Wire = Descriptor.wire;

					let Args = Valid_Args(Descriptor);

					let Decoded = Decode::Fn::Fn::<Slice::Domain>(Wire, &Args)
						.unwrap_or_else(|Error| {
							panic!(
								"{Wire}: valid arguments must decode: {Error}"
							)
						})
						.unwrap_or_else(|| {
							panic!(
								"{Wire}: descriptor row must decode to a command"
							)
						});

					assert_eq!(
						Decoded.wire(),
						Wire,
						"{Wire}: decoded command wire"
					);

					assert_eq!(
						Decoded.descriptor().wire,
						Wire,
						"{Wire}: decoded command descriptor"
					);

					if Descriptor.args.is_empty() {
						let Extra = Decode::Fn::Fn::<Slice::Domain>(
							Wire,
							&[json!({ "ignored":true }), json!(7)],
						)
						.unwrap_or_else(|Error| {
							panic!(
								"{Wire}: no-argument row must ignore extras: {Error}"
							)
						})
						.unwrap_or_else(|| {
							panic!(
								"{Wire}: no-argument row must decode with extras"
							)
						});

						assert_eq!(
							Extra.wire(),
							Wire,
							"{Wire}: no-argument row wire with extras"
						);
					}
				}
			}),
			Verify(
				"malformed-args-structured",
				Decode_Endpoint,
				super::Family,
				|| {
					for Descriptor in All::Fn() {
						let Wire = Descriptor.wire;

						let Some((Args, Name)) = Malformed(Descriptor) else {
							continue;
						};

						match Decode::Fn::Fn::<Slice::Domain>(Wire, &Args) {
							Err(Error) => {
								assert!(
									!Error.is_empty(),
									"{Wire}: decode error must not be empty"
								);

								assert!(
									Error.contains(Name),
									"{Wire}: decode error {Error:?} must name argument {Name:?}"
								);
							},

							Ok(Other) => {
								panic!(
									"{Wire}: malformed arguments must fail decode, got {Other:?}"
								)
							},
						}
					}
				},
			),
			Verify("unknown-wire-none", Decode_Endpoint, super::Family, || {
				for Wire in [
					"file:readFile",
					"bogus:wire",
					"reactor-conformance:unknown",
				] {
					assert!(
						Find::Fn(Wire).is_none(),
						"{Wire}: unknown wire must not have a descriptor"
					);

					assert_eq!(
						Decode::Fn::Fn::<Slice::Domain>(Wire, &[json!("x")]),
						Ok(None),
						"{Wire}: unknown wire must decode to Ok(None)"
					);
				}
			}),
		]
	}

	/// Detached-row dispatch and acknowledgement checks.
	fn Detached_Checks() -> Vec<Conformance_Check> {
		vec![
			Verify("dispatch-parity", Detached_Endpoint, super::Family, || {
				let Cases: Vec<(&'static str, Vec<Value>, &'static str)> =
					All::Fn()
						.iter()
						.filter(|Descriptor| {
							Descriptor.context
								== Context::CommandDescriptorContext::Detached
						})
						.map(|Descriptor| {
							(
								Descriptor.wire,
								Valid_Args(Descriptor),
								Descriptor.result_layout,
							)
						})
						.collect();

				assert!(
					!Cases.is_empty(),
					"at least one Detached descriptor row must exist"
				);

				Shared_Run(async {
					let Plan = CommandPlan::Current::Fn::<Slice::Domain>();

					let Detached = ExecutionContext::Struct::Detached();

					for (Wire, Args, Layout) in &Cases {
						let Wire: &str = Wire;

						let Direct =
							Command_Dispatch::Try::Fn::<Slice::Domain>(
								Wire, Args,
							)
							.await;

						let WithPlan =
							Command_Dispatch::TryWithPlan::Fn::<Slice::Domain>(
								Wire, Args, Plan,
							)
							.await;

						let WithContext = Command_Dispatch::TryWithContext::Fn::<Slice::Domain>(
							Wire, Args, Plan, &Detached,
						)
						.await;

						// Process memory counters move between calls, so
						// byte-equality across three dispatches is not a
						// valid oracle for that wire; its shape and keys are
						// compared instead.
						if Wire == "process:getMemoryInfo" {
							for (Label, Outcome) in [
								("Try", &Direct),
								("TryWithPlan", &WithPlan),
								("TryWithContext", &WithContext),
							] {
								let Some(Ok(Value::Object(Map))) = Outcome
								else {
									panic!(
										"{Wire}: {Label} must return a memory object"
									)
								};

								for Key in [
									"workingSetSize",
									"peakWorkingSetSize",
									"privateBytes",
									"sharedBytes",
								] {
									assert!(
										Map.get(Key)
											.is_some_and(Value::is_number),
										"{Wire}: {Label} missing numeric {Key}"
									);
								}
							}
						} else {
							assert_eq!(
								Direct, WithPlan,
								"{Wire}: Try must agree with TryWithPlan"
							);

							assert_eq!(
								Direct, WithContext,
								"{Wire}: TryWithContext(detached) must agree with Try"
							);
						}

						match &Direct {
							Some(Ok(_)) => {},

							Some(Err(Error)) => {
								assert!(
									!Error.is_empty(),
									"{Wire}: structured error must not be empty"
								)
							},

							None => {
								panic!(
									"{Wire}: detached row must not fall through to the legacy dispatcher"
								)
							},
						}

						if *Layout == "null" {
							assert_eq!(
								Direct,
								Some(Ok(Value::Null)),
								"{Wire}: null-layout detached row must acknowledge null"
							);
						}
					}
				});
			}),
			Verify(
				"malformed-args-structured-error",
				Detached_Endpoint,
				super::Family,
				|| {
					let Cases: Vec<(&'static str, Vec<Value>, String)> =
						All::Fn()
							.iter()
							.filter(|Descriptor| {
								Descriptor.context == Context::CommandDescriptorContext::Detached
							})
							.filter_map(|Descriptor| {
								Malformed(Descriptor).map(|(Args, Name)| {
									let Wire = Descriptor.wire;

									let Error =
										match Decode::Fn::Fn::<Slice::Domain>(
											Wire, &Args,
										) {
											Err(Error) => Error,

											Ok(Other) => {
												panic!(
													"{Wire}: malformed arguments must fail decode, got {Other:?}"
												)
											},
										};

									assert!(
										Error.contains(Name),
										"{Wire}: decode error {Error:?} must name argument {Name:?}"
									);

									(Wire, Args, Error)
								})
							})
							.collect();

					Shared_Run(async {
						let Plan = CommandPlan::Current::Fn::<Slice::Domain>();

						let Detached = ExecutionContext::Struct::Detached();

						for (Wire, Args, Error) in &Cases {
							let Wire: &str = Wire;

							let Expected = Some(Err(Error.clone()));

							assert_eq!(
								Command_Dispatch::Try::Fn::<Slice::Domain>(
									Wire, Args
								)
								.await,
								Expected,
								"{Wire}: malformed arguments must answer the decode error from Try"
							);

							assert_eq!(
								Command_Dispatch::TryWithPlan::Fn::<
									Slice::Domain,
								>(
									Wire, Args, Plan
								)
								.await,
								Expected,
								"{Wire}: malformed arguments must answer the decode error from TryWithPlan"
							);

							assert_eq!(
								Command_Dispatch::TryWithContext::Fn::<
									Slice::Domain,
								>(
									Wire, Args, Plan, &Detached
								)
								.await,
								Expected,
								"{Wire}: malformed arguments must answer the decode error via TryWithContext"
							);
						}
					});
				},
			),
		]
	}

	/// Detached context satisfaction and runtime-row gate checks.
	fn Context_Checks() -> Vec<Conformance_Check> {
		vec![
			Verify(
				"detached-satisfaction-matrix",
				Context_Endpoint,
				super::Family,
				|| {
					let Detached = ExecutionContext::Struct::Detached();

					assert!(
						Detached.RunTime().is_none(),
						"detached context carries no runtime"
					);

					assert!(
						Detached.ApplicationHandle().is_none(),
						"detached context carries no application handle"
					);

					assert!(
						Detached.Satisfies(
							Context::CommandDescriptorContext::Detached
						),
						"detached satisfies detached rows"
					);

					assert!(
						!Detached.Satisfies(
							Context::CommandDescriptorContext::Runtime
						),
						"detached does not satisfy runtime rows"
					);

					assert!(
						!Detached.Satisfies(
							Context::CommandDescriptorContext::RuntimeAndHandle
						),
						"detached does not satisfy runtime-and-handle rows"
					);
				},
			),
			Verify(
				"runtime-rows-fall-through",
				Context_Endpoint,
				super::Family,
				|| {
					let Cases: Vec<(
						&'static str,
						Vec<Value>,
						Option<(Vec<Value>, &'static str)>,
					)> = All::Fn()
						.iter()
						.filter(|Descriptor| {
							Descriptor.context
								!= Context::CommandDescriptorContext::Detached
						})
						.map(|Descriptor| {
							(
								Descriptor.wire,
								Valid_Args(Descriptor),
								Malformed(Descriptor),
							)
						})
						.collect();

					Shared_Run(async {
						let Plan = CommandPlan::Current::Fn::<Slice::Domain>();

						let Detached = ExecutionContext::Struct::Detached();

						for (Wire, Args, Malformed_Case) in &Cases {
							let Wire: &str = Wire;

							let Decoded =
								Decode::Fn::Fn::<Slice::Domain>(Wire, Args)
									.unwrap_or_else(|Error| {
										panic!(
											"{Wire}: valid arguments must decode: {Error}"
										)
									})
									.unwrap_or_else(|| {
										panic!(
											"{Wire}: descriptor row must decode to a command"
										)
									});

							assert_eq!(Decoded.wire(), Wire);

							assert_eq!(Decoded.descriptor().wire, Wire);

							assert_eq!(
								Command_Dispatch::Try::Fn::<Slice::Domain>(
									Wire, Args
								)
								.await,
								None,
								"{Wire}: Try must fall through for a runtime row"
							);

							assert_eq!(
								Command_Dispatch::TryWithPlan::Fn::<
									Slice::Domain,
								>(
									Wire, Args, Plan
								)
								.await,
								None,
								"{Wire}: TryWithPlan must fall through for a runtime row"
							);

							assert_eq!(
								Command_Dispatch::TryWithContext::Fn::<
									Slice::Domain,
								>(
									Wire, Args, Plan, &Detached
								)
								.await,
								None,
								"{Wire}: detached TryWithContext must fall through for a runtime row"
							);

							assert_eq!(
								Command_Dispatch::Try::Fn::<Slice::Domain>(
									Wire,
									&[]
								)
								.await,
								None,
								"{Wire}: empty arguments must also fall through before decode"
							);

							assert_eq!(
								Command_Dispatch::TryWithContext::Fn::<
									Slice::Domain,
								>(
									Wire, &[], Plan, &Detached
								)
								.await,
								None,
								"{Wire}: detached context must gate before decoding"
							);

							if let Some((Bad, Name)) = Malformed_Case {
								let Error = match Decode::Fn::Fn::<Slice::Domain>(
									Wire, Bad,
								) {
									Err(Error) => Error,

									Ok(Other) => {
										panic!(
											"{Wire}: malformed arguments must fail decode, got {Other:?}"
										)
									},
								};

								assert!(
									Error.contains(*Name),
									"{Wire}: decode error {Error:?} must name argument {Name:?}"
								);

								assert_eq!(
									Command_Dispatch::TryWithPlan::Fn::<
										Slice::Domain,
									>(
										Wire, Bad, Plan
									)
									.await,
									None,
									"{Wire}: the context gate must run before decode"
								);

								assert_eq!(
									Command_Dispatch::TryWithContext::Fn::<
										Slice::Domain,
									>(
										Wire, Bad, Plan, &Detached
									)
									.await,
									None,
									"{Wire}: detached context must gate before decoding malformed arguments"
								);
							}
						}
					});
				},
			),
		]
	}

	/// Legacy, Unavailable, Degraded and unknown-wire plan routing checks.
	fn Routing_Checks() -> Vec<Conformance_Check> {
		vec![
			Verify(
				"legacy-fallthrough",
				Routing_Endpoint,
				super::Family,
				|| {
					Shared_Run(async {
						let Descriptors = All::Fn();

						let Requirements =
							CommandPlan::Requirements::Fn::<Slice::Domain>();

						let Detached = ExecutionContext::Struct::Detached();

						for Descriptor in Descriptors {
							let Wire = Descriptor.wire;

							let Capability = Descriptor.capability;

							let Args = Valid_Args(Descriptor);

							let mut Available =
								CommandPlan::Available::Fn::<Slice::Domain>();

							assert!(
								Available.remove(Capability),
								"{Wire}: capability {} must be present in Available",
								Capability.as_str()
							);

							let Adjusted = CapabilityPlan::assemble(
								&Requirements,
								&Available,
							);

							assert_eq!(
								Adjusted.resolve(Capability),
								Some(Route::Legacy),
								"{Wire}: missing capability with Legacy fallback must resolve to Legacy"
							);

							for Other in Descriptors {
								let Expected = if Other.capability == Capability
								{
									Some(Route::Legacy)
								} else {
									Some(Route::Native)
								};

								assert_eq!(
									Adjusted.resolve(Other.capability),
									Expected,
									"{}: route under a plan missing {}",
									Other.wire,
									Capability.as_str()
								);
							}

							let Coverage = Adjusted.coverage();

							assert_eq!(
								Coverage.total.Value(),
								Adjusted.len() as u64
							);

							assert_eq!(
								Coverage.missing.Value(),
								1,
								"{Wire}: exactly one distinct capability is missing"
							);

							assert_eq!(Coverage.legacy.Value(), 1);

							assert_eq!(Coverage.fallback.Value(), 1);

							assert_eq!(Coverage.degraded.Value(), 0);

							assert_eq!(Coverage.unavailable.Value(), 0);

							assert_eq!(
								Coverage.missing_capabilities,
								vec![Capability]
							);

							assert_eq!(
								Command_Dispatch::TryWithPlan::Fn::<
									Slice::Domain,
								>(
									Wire, &[], &Adjusted
								)
								.await,
								None,
								"{Wire}: Legacy fallback must return None before decoding empty arguments"
							);

							assert_eq!(
								Command_Dispatch::TryWithPlan::Fn::<
									Slice::Domain,
								>(
									Wire, &Args, &Adjusted
								)
								.await,
								None,
								"{Wire}: Legacy fallback must return None with valid arguments"
							);

							assert_eq!(
								Command_Dispatch::TryWithContext::Fn::<
									Slice::Domain,
								>(
									Wire, &Args, &Adjusted, &Detached
								)
								.await,
								None,
								"{Wire}: Legacy fallback must return None through the context entry"
							);
						}
					});
				},
			),
			Verify(
				"unavailable-structured-error",
				Routing_Endpoint,
				super::Family,
				|| {
					Shared_Run(async {
						let Descriptors = All::Fn();

						let Requirements =
							CommandPlan::Requirements::Fn::<Slice::Domain>();

						let Detached = ExecutionContext::Struct::Detached();

						for Descriptor in Descriptors {
							let Wire = Descriptor.wire;

							let Capability = Descriptor.capability;

							let Args = Valid_Args(Descriptor);

							let mut Available =
								CommandPlan::Available::Fn::<Slice::Domain>();

							assert!(
								Available.remove(Capability),
								"{Wire}: capability must be available before removal"
							);

							let mut Adjusted_Requirements =
								Requirements.clone();

							let mut Found = false;

							for Entry in &mut Adjusted_Requirements {
								if Entry.capability == Capability {
									Entry.fallback =
										FallbackPolicy::Unavailable;

									Found = true;
								}
							}

							assert!(
								Found,
								"{Wire}: requirements must contain the descriptor capability"
							);

							let Plan = CapabilityPlan::assemble(
								&Adjusted_Requirements,
								&Available,
							);

							assert_eq!(
								Plan.resolve(Capability),
								Some(Route::Unavailable),
								"{Wire}: missing Unavailable requirement must resolve to Unavailable"
							);

							let Expected = Some(Err(format!(
								"{}: capability {} unavailable in the current reactor plan",
								Wire,
								Capability.as_str()
							)));

							assert_eq!(
								Command_Dispatch::TryWithPlan::Fn::<
									Slice::Domain,
								>(
									Wire, &Args, &Plan
								)
								.await,
								Expected,
								"{Wire}: unavailable error with valid arguments"
							);

							assert_eq!(
								Command_Dispatch::TryWithPlan::Fn::<
									Slice::Domain,
								>(
									Wire, &[], &Plan
								)
								.await,
								Expected,
								"{Wire}: unavailable error before decode"
							);

							assert_eq!(
								Command_Dispatch::TryWithContext::Fn::<
									Slice::Domain,
								>(
									Wire, &Args, &Plan, &Detached
								)
								.await,
								Expected,
								"{Wire}: unavailable error via the context entry"
							);

							for Other in Descriptors {
								if Other.capability != Capability {
									assert_eq!(
										Plan.resolve(Other.capability),
										Some(Route::Native),
										"{}: unaffected capability under a plan unavailable for {}",
										Other.wire,
										Capability.as_str()
									);
								}
							}
						}
					});
				},
			),
			Verify(
				"degraded-structured-error",
				Routing_Endpoint,
				super::Family,
				|| {
					Shared_Run(async {
						let Descriptors = All::Fn();

						let Requirements =
							CommandPlan::Requirements::Fn::<Slice::Domain>();

						let Detached = ExecutionContext::Struct::Detached();

						for Descriptor in Descriptors {
							let Wire = Descriptor.wire;

							let Capability = Descriptor.capability;

							let Args = Valid_Args(Descriptor);

							let mut Available =
								CommandPlan::Available::Fn::<Slice::Domain>();

							assert!(
								Available.remove(Capability),
								"{Wire}: capability must be available before removal"
							);

							let mut Adjusted_Requirements =
								Requirements.clone();

							let mut Found = false;

							for Entry in &mut Adjusted_Requirements {
								if Entry.capability == Capability {
									Entry.fallback = FallbackPolicy::Degraded;

									Found = true;
								}
							}

							assert!(
								Found,
								"{Wire}: requirements must contain the descriptor capability"
							);

							let Plan = CapabilityPlan::assemble(
								&Adjusted_Requirements,
								&Available,
							);

							assert_eq!(
								Plan.resolve(Capability),
								Some(Route::Degraded),
								"{Wire}: missing Degraded requirement must resolve to Degraded"
							);

							let Expected = Some(Err(format!(
								"{}: degraded fallback for capability {} is not registered",
								Wire,
								Capability.as_str()
							)));

							assert_eq!(
								Command_Dispatch::TryWithPlan::Fn::<
									Slice::Domain,
								>(
									Wire, &Args, &Plan
								)
								.await,
								Expected,
								"{Wire}: degraded error with valid arguments"
							);

							assert_eq!(
								Command_Dispatch::TryWithPlan::Fn::<
									Slice::Domain,
								>(
									Wire, &[], &Plan
								)
								.await,
								Expected,
								"{Wire}: degraded error before decode"
							);

							assert_eq!(
								Command_Dispatch::TryWithContext::Fn::<
									Slice::Domain,
								>(
									Wire, &Args, &Plan, &Detached
								)
								.await,
								Expected,
								"{Wire}: degraded error via the context entry"
							);

							for Other in Descriptors {
								if Other.capability != Capability {
									assert_eq!(
										Plan.resolve(Other.capability),
										Some(Route::Native),
										"{}: unaffected capability under a plan degraded for {}",
										Other.wire,
										Capability.as_str()
									);
								}
							}
						}
					});
				},
			),
			Verify(
				"unknown-wire-falls-through",
				Routing_Endpoint,
				super::Family,
				|| {
					let Detached = ExecutionContext::Struct::Detached();

					Shared_Run(async {
						let Plan = CommandPlan::Current::Fn::<Slice::Domain>();

						for Wire in [
							"file:readFile",
							"bogus:wire",
							"reactor-conformance:unknown",
						] {
							assert!(
								Find::Fn(Wire).is_none(),
								"{Wire}: unknown wire must not have a descriptor"
							);

							assert_eq!(
								Command_Dispatch::Try::Fn::<Slice::Domain>(
									Wire,
									&[json!("x")]
								)
								.await,
								None,
								"{Wire}: unknown wire must fall through Try"
							);

							assert_eq!(
								Command_Dispatch::TryWithPlan::Fn::<
									Slice::Domain,
								>(
									Wire, &[json!("x")], Plan
								)
								.await,
								None,
								"{Wire}: unknown wire must fall through TryWithPlan"
							);

							assert_eq!(
								Command_Dispatch::TryWithContext::Fn::<
									Slice::Domain,
								>(
									Wire, &[json!("x")], Plan, &Detached
								)
								.await,
								None,
								"{Wire}: unknown wire must fall through TryWithContext"
							);
						}
					});
				},
			),
		]
	}

	/// Completion proactor ordering, concurrency and dispatch-parity checks.
	fn Proactor_Checks() -> Vec<Conformance_Check> {
		vec![
			Verify(
				"completion-reply-and-event",
				Proactor_Endpoint,
				super::Family,
				|| {
					Shared_Run(async {
						let Wire = All::Fn()
							.first()
							.map(|Descriptor| Descriptor.wire)
							.expect(
								"at least one descriptor wire for proactor checks",
							);

						let mut Instance = Proactor_Struct;

						let Cases: Vec<(Result<Value, String>, bool)> = vec![
							(Ok(json!({ "closed":true })), true),
							(Err("boom".to_string()), false),
						];

						for (Outcome, Expected_Ok) in Cases {
							let (Reply, Response) =
								oneshot::channel::<Result<Value, String>>();

							let mut Out = Outbox::<Event::Enum>::new();

							Instance.completed(
								Completion::Struct {
									wire: Wire,
									outcome: Outcome.clone(),
									reply: Reply,
								},
								&mut Out,
							);

							let Received = Response
								.await
								.expect("reply fulfilled by proactor");

							assert_eq!(
								Received, Outcome,
								"reply must carry the exact outcome"
							);

							let Events: Vec<Event::Enum> =
								Out.into_iter().collect();

							assert_eq!(
								Events.len(),
								1,
								"one completion emits one event"
							);

							match &Events[0] {
								Event::Enum::Completed { wire, ok } => {
									assert_eq!(*wire, Wire);

									assert_eq!(*ok, Expected_Ok);
								},
							}
						}
					});
				},
			),
			Verify(
				"fifo-completion-order",
				Proactor_Endpoint,
				super::Family,
				|| {
					Shared_Run(async {
						let Wires: Vec<&'static str> = All::Fn()
							.iter()
							.map(|Descriptor| Descriptor.wire)
							.collect();

						assert!(
							!Wires.is_empty(),
							"at least one descriptor wire for proactor ordering"
						);

						let (EventSender, mut EventReceiver) =
							mpsc::unbounded_channel::<Event::Enum>();

						let (Handle, Task): (
							ProactorHandle<Completion::Struct>,
							_,
						) = spawn_proactor(Proactor_Struct, 16, move |Event| {
							let _ = EventSender.send(Event);
						});

						let Count = 12usize;

						let mut Replies = Vec::new();

						for Index in 0..Count {
							let Wire = Wires[Index % Wires.len()];

							let Outcome: Result<Value, String> =
								if Index % 3 == 1 {
									Err(format!("boom-{Index}"))
								} else {
									Ok(json!({ "index":Index }))
								};

							let (Reply, Response) =
								oneshot::channel::<Result<Value, String>>();

							Handle
								.send(Completion::Struct {
									wire: Wire,
									outcome: Outcome.clone(),
									reply: Reply,
								})
								.await
								.expect("enqueue completion");

							Replies.push((Index, Wire, Outcome, Response));
						}

						for (Index, Wire, Outcome, Response) in Replies {
							let Received = Response
								.await
								.expect("reply fulfilled by proactor");

							assert_eq!(
								Received, Outcome,
								"reply {Index} for {Wire}"
							);
						}

						drop(Handle);

						Task.await
							.expect("proactor task ends after handles drop");

						let mut Events = Vec::new();

						while let Some(Event) = EventReceiver.recv().await {
							Events.push(Event);
						}

						assert_eq!(
							Events.len(),
							Count,
							"one event per completion"
						);

						for (Index, Event) in Events.iter().enumerate() {
							match Event {
								Event::Enum::Completed { wire, ok } => {
									assert_eq!(
										*wire,
										Wires[Index % Wires.len()],
										"event {Index} wire order"
									);

									assert_eq!(
										*ok,
										Index % 3 != 1,
										"event {Index} ok flag"
									);
								},
							}
						}
					});
				},
			),
			Verify(
				"concurrent-reply-isolation",
				Proactor_Endpoint,
				super::Family,
				|| {
					Shared_Run(async {
						let Wires: Vec<&'static str> = All::Fn()
							.iter()
							.map(|Descriptor| Descriptor.wire)
							.collect();

						assert!(
							!Wires.is_empty(),
							"at least one descriptor wire for concurrent completions"
						);

						let (EventSender, mut EventReceiver) =
							mpsc::unbounded_channel::<Event::Enum>();

						let (Handle, Task): (
							ProactorHandle<Completion::Struct>,
							_,
						) = spawn_proactor(Proactor_Struct, 32, move |Event| {
							let _ = EventSender.send(Event);
						});

						let Count = 16usize;

						let mut Tasks = Vec::new();

						for Index in 0..Count {
							let Wire = Wires[Index % Wires.len()];

							let Outcome: Result<Value, String> =
								if Index % 4 == 2 {
									Err(format!("boom-{Index}"))
								} else {
									Ok(json!({ "index":Index }))
								};

							let Expected = Outcome.clone();

							let Handle = Handle.clone();

							Tasks.push(Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
								let (Reply, Response) =
									oneshot::channel::<Result<Value, String>>();

								Handle
									.send(Completion::Struct {
										wire:Wire,
										outcome:Outcome,
										reply:Reply,
									})
									.await
									.expect("send concurrent completion");

								let Received = Response
									.await
									.expect("concurrent reply fulfilled");

								assert_eq!(
									Received, Expected,

									"completion {Index} for {Wire}"
								);

								(Wire, Expected.is_ok())
							}).expect("Hosted::Execution spawn requires a Tokio runtime"));
						}

						drop(Handle);

						let mut Expected_Events = Vec::new();

						for Task in Tasks {
							Expected_Events.push(
								Task.await.expect("completion task joins"),
							);
						}

						Task.await
							.expect("proactor task ends after tasks join");

						let mut Events = Vec::new();

						while let Some(Event) = EventReceiver.recv().await {
							Events.push(Event);
						}

						assert_eq!(
							Events.len(),
							Count,
							"one event per concurrent completion"
						);

						let mut Actual: Vec<(&'static str, bool)> = Events
							.iter()
							.map(|Event| {
								match Event {
									Event::Enum::Completed { wire, ok } => {
										(*wire, *ok)
									},
								}
							})
							.collect();

						Actual.sort();

						Expected_Events.sort();

						assert_eq!(
							Actual, Expected_Events,
							"each concurrent completion emits its own event"
						);
					});
				},
			),
			Verify(
				"detached-dispatch-completion-parity",
				Proactor_Endpoint,
				super::Family,
				|| {
					Shared_Run(async {
						let Acks: Vec<&'static str> = All::Fn()
							.iter()
							.filter(|Descriptor| {
								Descriptor.context == Context::CommandDescriptorContext::Detached
									&& Descriptor.result_layout == "null"
							})
							.map(|Descriptor| Descriptor.wire)
							.collect();

						assert!(
							!Acks.is_empty(),
							"at least one detached acknowledgement row"
						);

						let mut Tasks = Vec::new();

						for Index in 0..8usize {
							let Wire = Acks[Index % Acks.len()];

							Tasks.push(Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
								let Outcome =
									Command_Dispatch::Try::Fn::<Slice::Domain>(Wire, &[]).await;

								(Wire, Outcome)
							}).expect("Hosted::Execution spawn requires a Tokio runtime"));
						}

						for (Index, Task) in Tasks.into_iter().enumerate() {
							let (Wire, Outcome) = Task
								.await
								.expect("detached dispatch task joins");

							assert_eq!(
								Outcome,
								Some(Ok(Value::Null)),
								"concurrent detached ack {Index} for {Wire}"
							);
						}
					});
				},
			),
		]
	}
}

use bbtree::unsync::BBTreeSet;