//! # LibraryMountain::IPC::ReactorConformance::Routing: structural route-policy conformance suite
//!
//! ## Contract
//!
//! - `Fn()` builds one `Suite` named `"Routing::Policy"` for family `"Routing"`
//!   marked `.structural()`: its checks prove routing and coverage invariants
//!   and can never grant `Exact` on their own.
//! - With `ReactorParity` compiled, checks are generated from live tables:
//!   - For every `ReactorCommands` descriptor (when compiled): strict
//!     `Policy::Parity()` resolves the wire to
//!     `Native`/`reactor-commands:native`/`Exact`; removing the descriptor's
//!     capability yields a structured gap under `Policy::Parity()` and a
//!     `Legacy`/`legacy:ipc`/`Unverified` fallback under
//!     `Policy::Compatible()`.
//!   - For every distinct endpoint of `ReactorParity::Cases::Fn()`: resolution
//!     is deterministic across repeated calls and between `Catalog::resolve`
//!     and `Catalog::plan().resolve` under `Compatible`; a chosen route is
//!     never `DiscardAck` or `Unavailable`; a decision without a route is a
//!     gap.
//!   - For every endpoint in `Catalog::summary().gaps`: resolution under
//!     `Compatible` is a structured gap with no route.
//! - Without `ReactorParity` compiled, the suite holds one `Unsupported`
//!   structural check naming the missing feature.
//! - Without `ReactorCommands` compiled, the descriptor-wire checks are absent
//!   because no descriptor rows exist to resolve; the generated case and gap
//!   checks still run.
//!
//! ## Limits
//!
//! - These are structural checks: a pass means the declared routing plan and
//!   generated coverage obey the policy, not that the routed implementation
//!   matches VS Code behaviour. Only behavioural suites can earn `Exact`.
//! - Request endpoints are only checked through the endpoints present in
//!   `ReactorParity::Cases::Fn()` and the summary gap list; the suite does not
//!   synthesize notifications or events that the generated tables do not
//!   declare.
//! - Capability removal clones the catalog's availability set; it does not
//!   mutate process-wide state.

/// Builds the structural routing conformance suite.
pub fn Fn() -> Suite {
	#[cfg(feature = "ReactorParity")]
	{
		Suite::new("Routing::Policy", "Routing", Build_Checks()).structural()
	}

	#[cfg(not(feature = "ReactorParity"))]
	{
		Suite::new(
			"Routing::Policy",
			"Routing",
			vec![Check::Unsupported(
				"routing/policy-oracle",
				"Routing",
				"Routing",
				"ReactorParity not compiled: no catalog is available to resolve",
			)],
		)
		.structural()
	}
}

/// Builds every structural routing check from the live generated tables.
#[cfg(feature = "ReactorParity")]
fn Build_Checks() -> Vec<Check> {
	use Reactor::Routing::Fidelity::Fidelity;
	use Reactor::Routing::Policy::Policy;
	use Reactor::Routing::Route::Route;

	use crate::IPC::ReactorParity::{Cases, Catalog::Catalog};

	let Catalog = Catalog::Current();

	let Available = Catalog::available();

	let Compatible = Policy::Compatible();

	let Parity = Policy::Parity();

	let mut Checks: Vec<Check> = Vec::new();

	#[cfg(feature = "ReactorCommands")]
	for Descriptor in crate::IPC::CommandDescriptor::All::File::Fn() {
		let Wire = Descriptor.wire;

		let Capability = Descriptor.capability.as_str();

		let Strict_Name = format!("{Wire}/strict-parity-native-exact");

		let Strict = Catalog.plan().resolve(Wire, &Available, &Parity);

		if Strict.route == Some(Route::Native)
			&& Strict.implementation == Some("reactor-commands:native")
			&& Strict.fidelity == Fidelity::Exact
			&& Strict.is_parity()
		{
			Checks.push(Check::Passed(Strict_Name, Wire, "Routing"));
		} else {
			Checks.push(Check::Failed(
				Strict_Name,

				Wire,

				"Routing",

				format!(
					"expected Native/reactor-commands:native/Exact under Parity, got route {:?}, implementation {:?}, fidelity {}, reason {}",

					Strict.route,

					Strict.implementation,

					Strict.fidelity.as_str(),

					Strict.reason
				),
			));
		}

		let Gap_Name = format!("{Wire}/removed-capability-strict-gap");

		let Legacy_Name =
			format!("{Wire}/removed-capability-compatible-legacy");

		let mut Partial = Available.clone();

		if !Partial.remove(Descriptor.capability) {
			let Detail = format!(
				"capability {Capability} was not in the catalog availability set"
			);

			Checks.push(Check::Failed(
				Gap_Name,
				Wire,
				"Routing",
				Detail.clone(),
			));

			Checks.push(Check::Failed(Legacy_Name, Wire, "Routing", Detail));

			continue;
		}

		let Gap = Catalog.plan().resolve(Wire, &Partial, &Parity);

		if Gap.is_gap() && Gap.route.is_none() && !Gap.reason.is_empty() {
			Checks.push(Check::Passed(Gap_Name, Wire, "Routing"));
		} else {
			Checks.push(Check::Failed(
				Gap_Name,

				Wire,

				"Routing",

				format!(
					"expected structured strict gap without capability {Capability}, got route {:?}, reason {}",

					Gap.route, Gap.reason
				),
			));
		}

		let Fallback = Catalog.plan().resolve(Wire, &Partial, &Compatible);

		if Fallback.route == Some(Route::Legacy)
			&& Fallback.implementation == Some("legacy:ipc")
			&& Fallback.fidelity == Fidelity::Unverified
			&& !Fallback.is_gap()
		{
			Checks.push(Check::Passed(Legacy_Name, Wire, "Routing"));
		} else {
			Checks.push(Check::Failed(
				Legacy_Name,

				Wire,

				"Routing",

				format!(
					"expected Legacy/legacy:ipc/Unverified under Compatible without capability {Capability}, got route {:?}, implementation {:?}, fidelity {}, reason {}",

					Fallback.route,

					Fallback.implementation,

					Fallback.fidelity.as_str(),

					Fallback.reason
				),
			));
		}
	}

	let Endpoints: BBTreeSet<&'static str> =
		Cases::Fn().into_iter().map(|Case| Case.endpoint).collect();

	for Endpoint in Endpoints {
		let Name = format!("{Endpoint}/compatible-deterministic");

		let First = Catalog.resolve(Endpoint, &Compatible);

		let Second = Catalog.resolve(Endpoint, &Compatible);

		let Strict_First = Catalog.resolve(Endpoint, &Parity);

		let Strict_Second = Catalog.resolve(Endpoint, &Parity);

		let Plan_First =
			Catalog.plan().resolve(Endpoint, &Available, &Compatible);

		let mut Problems: Vec<String> = Vec::new();

		if First != Second {
			Problems.push(
				"Compatible resolution changed between repeated calls"
					.to_string(),
			);
		}

		if Strict_First != Strict_Second {
			Problems.push(
				"Parity resolution changed between repeated calls".to_string(),
			);
		}

		if First != Plan_First {
			Problems.push(
				"Catalog::resolve differs from Plan::resolve under Compatible"
					.to_string(),
			);
		}

		match First.route {
			Some(Route) => {
				if Route.is_discard() {
					Problems.push(format!(
						"Compatible chose DiscardAck for {Endpoint}"
					));
				}

				if Route.is_unavailable() {
					Problems.push(format!(
						"Compatible chose Unavailable for {Endpoint}"
					));
				}
			},

			None => {
				if !First.is_gap() {
					Problems.push(
						"resolution has no route but is not a structured gap"
							.to_string(),
					);
				}
			},
		}

		if Problems.is_empty() {
			Checks.push(Check::Passed(Name, Endpoint, "Routing"));
		} else {
			Checks.push(Check::Failed(
				Name,
				Endpoint,
				"Routing",
				Problems.join("; "),
			));
		}
	}

	for &Endpoint in &Catalog.summary().gaps {
		let Name = format!("{Endpoint}/explicit-gap");

		let Decision = Catalog.resolve(Endpoint, &Compatible);

		if Decision.is_gap()
			&& Decision.route.is_none()
			&& !Decision.reason.is_empty()
		{
			Checks.push(Check::Passed(Name, Endpoint, "Routing"));
		} else {
			Checks.push(Check::Failed(
				Name,

				Endpoint,

				"Routing",

				format!(
					"expected structured gap under Compatible, got route {:?}, fidelity {}, reason {}",

					Decision.route,

					Decision.fidelity.as_str(),

					Decision.reason
				),
			));
		}
	}

	Checks
}

use Reactor::Conformance::Check::Check;
use Reactor::Conformance::Suite::Suite;
use bbtree::unsync::BBTreeSet;
