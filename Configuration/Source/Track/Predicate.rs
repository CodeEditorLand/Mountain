//! # LibraryMountain::Track::Predicate: the closed grammar a domain's `Matches` can state
//!
//! ## Contract
//!
//! - `TrackPredicateEnum`: aliases `Hosted::Predicate::TrackPredicateEnum`
//!   (`Exact`, `Prefix`, `Suffix`, `All`, `Any`, `Not`, `Unsupported`); emitted
//!   by `Lower::Track` from the dispatcher's own source.
//! - `MUST` keep `All` and `Any` structure; they accept different sets.
//! - `MUST NOT` add a default accepting variant; an unreadable condition is
//!   represented as `Unsupported`.
//!
//! ## Limits
//!
//! - Does not classify arbitrary conditions; they stay `Unsupported` with their
//!   source text.

/// One form a domain's `Matches` accepts.
pub type TrackPredicateEnum = Hosted::Predicate::HostedPredicateEnum;
