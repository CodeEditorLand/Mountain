//! # Protocol::Source::Policy::Call: the calls whose numeric argument is a runtime policy.

/// The calls whose numeric argument is a runtime policy.
///
/// `take` is deliberately absent: `iter().take(6)` bounds a collection, not a
/// runtime policy.
pub const Const:&[&str] = &[
	"from_millis",

	"from_secs",

	"from_micros",

	"from_nanos",

	"with_capacity",

	"reserve",

	"sleep",

	"timeout",
];
