//! # LibraryMountain::IPC::ReactorCoverage::Dispatch::Unavailable: structured gap response
//!
//! ## Contract
//!
//! - `Fn(command, classification, flags)` MUST record `(command,
//!   classification.decision(), classification.reason())` in `Gap::Ring::Fn()`
//!   and return `Err(String)`.
//! - The error text MUST name the method, final route, requested route,
//!   `fell_back` flag, reason, confidence, known/unknown channel, EffectClaims
//!   domain or `unclaimed`, protocol gap shape/reason or `none`, priority lane
//!   or `none`, flag bits and cumulative gap total.
//! - It MUST NOT panic and MUST NOT return `Ok`.
//!
//! ## Limits
//!
//! - The error is a structured string for the existing `Result<Value, String>`
//!   protocol; it adds no new wire shape.
//! - Recording is bounded by `Gap::Ring` capacity; the cumulative total still
//!   counts every unavailable call.

/// Record one unavailable classification and build its structured error.
pub fn Fn(
	command: &str,

	classification: &Classification,

	flags: Flags,
) -> Result<Value, String> {
	let route = classification.decision();

	let gaps = Gap::Ring::Fn();

	gaps.record(command, route, classification.reason());

	let channel = match Shape::Known::Fn(command) {
		Some(known) => format!("known:{:?}", known),

		None => "unknown".to_string(),
	};

	let claim = Shape::Claim::Domain(command).unwrap_or("unclaimed");

	let generated_gap = match Protocol::Gap::Fn(command) {
		Some((shape, reason)) => format!("{}:{}", shape, reason),

		None => "none".to_string(),
	};

	let priority = match Shape::Priority::Fn(command) {
		Some(lane) => format!("{:?}", lane),

		None => "none".to_string(),
	};

	Err(format!(
		"IPC coverage unavailable: method='{}' route={} requested={} fell_back={} \
		 reason='{}' confidence={} channel={} claim={} generated_gap={} priority={} \
		 flags=0x{:X} gap_total={}",
		command,
		route.as_str(),
		classification.requested().as_str(),
		classification.fell_back(),
		classification.reason(),
		classification.confidence().as_str(),
		channel,
		claim,
		generated_gap,
		priority,
		flags.bits(),
		gaps.total()
	))
}

use Reactor::Coverage::Classification::Classification;
use Reactor::Coverage::Flags::Flags;
use serde_json::Value;

use crate::IPC::ReactorCoverage::{Gap, Protocol, Shape};
