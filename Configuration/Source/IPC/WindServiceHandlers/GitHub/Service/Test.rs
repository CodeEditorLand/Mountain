//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Test: GitHub service unit tests
//!
//! ## Contract
//!
//! - One leaf per test; each test pins one endpoint, path, header, policy,
//!   GraphQL error or rate-limit rule of the GitHub service owner.
//!
//! ## Limits
//!
//! - Pure unit tests; no network, filesystem or runtime setup.

mod EndpointsFollowTheEnterpriseRules;

mod RawContentRequiresAnImmutableCommitPath;

mod LinkParsingReadsNextPagePath;

mod RequestIDValidationMatchesTheHeaderFormat;

mod ScopesMatchCaseInsensitively;

mod GraphQLErrorsDecodeWithTheStockKinds;

mod RequestPolicyAcceptsOnlyTheUpstreamValues;

mod ManualRedirectTargetIsValidated;

mod RateLimitCooldownReadsRetryAfterAndReset;
