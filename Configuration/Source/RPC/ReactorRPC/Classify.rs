//! # LibraryMountain::RPC::ReactorRPC::Classify: inbound method classification
//!
//! ## Contract
//!
//! - `Kind` names the classification of one inbound method: `Dispatched` (an
//!   explicit local route or notification handler ran), `Handler` (a generated
//!   RPC dispatch row or an `EffectClaims` domain owns the method), `Known`
//!   (compiled generated RPC method/handler rows or the canonical schema know
//!   the method but no generated/local handler owns it), `Gap` (an explicit
//!   generated RPC gap row covers the shape) or `Unknown` (no compiled fact
//!   matches).
//! - `Request(method, explicit_route)` MUST return `Dispatched` with evidence
//!   `explicit-route` when `explicit_route` is true, otherwise `Fact(method)`.
//! - `Notification(method, handled)` MUST return `Dispatched` with evidence
//!   `explicit-handler` when `handled` is true, otherwise `Fact(method)`.
//! - `Fact(method)` MUST apply this precedence: explicit generated gap row
//!   (`generated:gaps`), generated RPC dispatch row (`generated:dispatch`),
//!   generated RPC method row (`generated:dispatch` when a MainThread row has a
//!   dispatch row, else `generated:methods`), generated handler row
//!   (`generated:handlers`), `EffectClaims::Domain` claim (`effect-claims`),
//!   canonical schema lookup under `ReactorSchema` (`canonical-schema`),
//!   otherwise `Unknown`.
//! - Generated RPC matching MUST accept the exact `ExtHostRPC/<Shape>/$method`
//!   surface and the existing `<Shape>.$method`, `<Shape>:$method`, `$method`
//!   and bare method spellings; a gap row for a shape MUST win over handler
//!   rows for that shape.
//! - `MUST NOT` delegate or bounce any inbound method: classification is pure
//!   metadata lookup.
//!
//! ## Limits
//!
//! - Classification is by method name only; arguments and payload shape are
//!   never inspected.
//! - generated facts are absent without `Surface_Generated`; canonical schema
//!   lookups are absent without `ReactorSchema`. `EffectClaims` is always
//!   compiled.
//! - Gate claims (`Kind == "Gate"`) are not returned by `EffectClaims::Domain`
//!   and therefore never classify a method as `Handler`.
//! - Bare method names may match several shapes; any matching dispatch row
//!   classifies as `Handler`, otherwise the first matching method row decides.

/// How an inbound method relates to compiled RPC facts and local dispatchers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {

	/// An explicit local route or notification handler ran for the method.
	Dispatched,

	/// A generated RPC dispatch row or EffectClaims domain owns the method.
	Handler,

	/// Compiled facts know the method but no local/generated handler owns it.
	Known,

	/// A generated RPC gap row explicitly declares the shape uncovered.
	Gap,

	/// No compiled fact matches the method.
	Unknown,
}

impl Kind {

	/// Stable label for diagnostics and tests.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Dispatched => "Dispatched",

			Self::Handler => "Handler",

			Self::Known => "Known",

			Self::Gap => "Gap",

			Self::Unknown => "Unknown",
		}
	}
}

/// One classification plus the static fact label that produced it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Classification {

	/// The classification kind.
	pub kind:Kind,

	/// Static evidence label such as `generated:dispatch` or `effect-claims`.
	pub evidence:&'static str,
}

impl Classification {

	/// Build a classification from its kind and static evidence label.
	pub const fn new(kind:Kind, evidence:&'static str) -> Self {
		Self { kind, evidence }
	}

	/// Whether the method is unknown or an explicit generated gap.
	pub const fn is_unknown(&self) -> bool {
		matches!(self.kind, Kind::Unknown | Kind::Gap)
	}
}

/// Classify one inbound generic request.
pub fn Request(method:&str, explicit_route:bool) -> Classification {

	if explicit_route {
		return Classification::new(Kind::Dispatched, "explicit-route");
	}

	Fact(method)
}

/// Classify one inbound generic notification.
pub fn Notification(method:&str, handled:bool) -> Classification {

	if handled {
		return Classification::new(Kind::Dispatched, "explicit-handler");
	}

	Fact(method)
}

/// Classify a method from compiled facts alone.
pub fn Fact(method:&str) -> Classification {

	#[cfg(feature = "Surface_Generated")]
	if let Some(classification) = ClassifyGenerated(method) {
		return classification;
	}

	if ClaimDomain(method).is_some() {
		return Classification::new(Kind::Handler, "effect-claims");
	}

	#[cfg(feature = "ReactorSchema")]
	if Schema(method) {
		return Classification::new(Kind::Known, "canonical-schema");
	}

	Classification::new(Kind::Unknown, "unknown")
}

/// The EffectClaims domain claiming `command`, including the existing bare
/// `:`/`.` segment and `$`-stripped normalisations.
fn ClaimDomain(command:&str) -> Option<&'static str> {

	if let Some(domain) = crate::EffectClaims::Domain(command) {
		return Some(domain);
	}

	if let Some((_, bare)) = command.rsplit_once(':') {
		if let Some(domain) = crate::EffectClaims::Domain(bare) {
			return Some(domain);
		}
	}

	if let Some((_, bare)) = command.rsplit_once('.') {
		if let Some(domain) = crate::EffectClaims::Domain(bare) {
			return Some(domain);
		}
	}

	if let Some(stripped) = command.strip_prefix('$') {
		if let Some(domain) = crate::EffectClaims::Domain(stripped) {
			return Some(domain);
		}
	}

	None
}

/// Whether the canonical schema knows the method id, directly or `$`-stripped.
#[cfg(feature = "ReactorSchema")]
fn Schema(method:&str) -> bool {

	if crate::IPC::ReactorSchema::Canonical::Canonical::find(method).is_some() {
		return true;
	}

	if let Some(stripped) = method.strip_prefix('$') {
		if crate::IPC::ReactorSchema::Canonical::Canonical::find(stripped)
			.is_some()

		{
			return true;
		}
	}

	false
}

/// Classify a method against the generated RPC tables.
#[cfg(feature = "Surface_Generated")]
fn ClassifyGenerated(method:&str) -> Option<Classification> {

	use crate::Generated::RPC;

	// An explicit generated gap row always wins over handler/method rows for
	// the same shape.
	if GapRow(method).is_some() {
		return Some(Classification::new(Kind::Gap, "generated:gaps"));
	}

	if RPC::Find_Dispatch(method).is_some() {
		return Some(Classification::new(Kind::Handler, "generated:dispatch"));
	}

	if let Some(row) = RPC::Find_Method(method) {
		return Some(MethodRow(row));
	}

	if RPC::Find(method).is_some() {
		return Some(Classification::new(Kind::Known, "generated:handlers"));
	}

	for candidate in Candidates(method) {
		if RPC::Find_Gap(&candidate).is_some() {
			return Some(Classification::new(Kind::Gap, "generated:gaps"));
		}

		if RPC::Find_Dispatch(&candidate).is_some() {
			return Some(Classification::new(
				Kind::Handler,

				"generated:dispatch",
			));
		}

		if let Some(row) = RPC::Find_Method(&candidate) {
			return Some(MethodRow(row));
		}

		if RPC::Find(&candidate).is_some() {
			return Some(Classification::new(
				Kind::Known,

				"generated:handlers",
			));
		}
	}

	if method.starts_with('$') {
		if RPC::DISPATCH.iter().any(|row| row.Method == method) {
			return Some(Classification::new(
				Kind::Handler,

				"generated:dispatch",
			));
		}

		if let Some(row) = RPC::METHODS.iter().find(|row| row.Method == method)

		{
			return Some(MethodRow(row));
		}
	}

	if IsBare(method) {
		if RPC::DISPATCH.iter().any(|row| {
			row.Method == method || row.Method.strip_prefix('$') == Some(method)
		}) {
			return Some(Classification::new(
				Kind::Handler,

				"generated:dispatch",
			));
		}

		if let Some(row) = RPC::METHODS.iter().find(|row| {
			row.Method == method || row.Method.strip_prefix('$') == Some(method)
		}) {
			return Some(MethodRow(row));
		}
	}

	None
}

/// Classify a resolved generated RPC method row.
#[cfg(feature = "Surface_Generated")]
fn MethodRow(row:&'static crate::Generated::RPC::Method) -> Classification {

	if row.Side == "MainThread"
		&& crate::Generated::RPC::Dispatch_Method(row.Shape, row.Method)
			.is_some()

	{
		Classification::new(Kind::Handler, "generated:dispatch")
	} else {
		Classification::new(Kind::Known, "generated:methods")
	}
}

/// Resolve the generated gap row for an exact or shape-qualified spelling.
#[cfg(feature = "Surface_Generated")]
fn GapRow(command:&str) -> Option<&'static crate::Generated::RPC::Gap> {

	use crate::Generated::RPC;

	if let Some(gap) = RPC::Find_Gap(command) {
		return Some(gap);
	}

	if let Some(rest) = command.strip_prefix("ExtHostRPC/") {
		if let Some(gap) = RPC::Gap_Shape(
			rest.split(|character| character == '/' || character == '.')
				.next()
				.unwrap_or(rest),
		) {
			return Some(gap);
		}
	}

	for separator in ['.', ':', '/'] {
		if let Some((shape_part, _)) = command.split_once(separator) {
			let shape = shape_part
				.rsplit(|character| character == '.' || character == ':')
				.next()
				.unwrap_or(shape_part);

			if shape.ends_with("Shape") {
				if let Some(gap) = RPC::Gap_Shape(shape) {
					return Some(gap);
				}
			}
		}
	}

	RPC::Gap_Shape(command)
}

/// Candidate `ExtHostRPC/<Shape>/...` surfaces for a `<Shape>.<method>` or
/// `<Shape>:<method>` spelling.
#[cfg(feature = "Surface_Generated")]
fn Candidates(command:&str) -> Vec<String> {

	let mut candidates = Vec::new();

	if command.starts_with("ExtHostRPC/") {
		return candidates;
	}

	for separator in ['.', ':'] {
		let Some((shape_part, method)) = command.rsplit_once(separator) else {
			continue;
		};

		let shape = shape_part
			.rsplit(|character| character == '.' || character == ':')
			.next()
			.unwrap_or(shape_part);

		if !shape.ends_with("Shape") || method.is_empty() {
			continue;
		}

		if method.starts_with('$') {
			candidates.push(format!("ExtHostRPC/{}/{}", shape, method));
		} else {
			candidates.push(format!("ExtHostRPC/{}/${}", shape, method));

			candidates.push(format!("ExtHostRPC/{}/{}", shape, method));
		}
	}

	candidates
}

/// Whether a command is a bare method spelling with no separators.
#[cfg(feature = "Surface_Generated")]
fn IsBare(command:&str) -> bool {

	!command.contains(':') && !command.contains('.') && !command.contains('/')
}
