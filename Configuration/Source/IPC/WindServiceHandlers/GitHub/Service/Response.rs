//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Response: upstream GitHub wire response tuples and GraphQL error decoding
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one serialized
//!   response tuple, one `request` failure tuple or one GraphQL error decoder.
//! - `MUST` serialize failures in the upstream GitHub wire error shape
//!   (`request` with optional status code, status text, GraphQL errors and
//!   response metadata, `timeout` with `requestDispatched`, `rateLimit` with
//!   `retryAfterMs`, `cancelled`) so the stock renderer provider deserializes
//!   them unchanged.
//! - `MUST` decode a GraphQL response `errors` array: a non-empty array answers
//!   a `request` error carrying the `graphQLErrors`, the status code and the
//!   response metadata, with the kind chosen like the stock
//!   `getGraphQLErrorKind` (`GraphQLErrorsOf`/`GraphQLErrorKind`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each tuple and
//!   decoder.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod RequestErrorResponse;

pub mod ErrorResponse;

pub mod CancelledResponse;

pub mod TimeoutResponse;

pub mod RateLimitResponse;

pub mod RequestFailureResponse;

pub mod GraphQLErrorKind;

pub mod GraphQLErrorsOf;
