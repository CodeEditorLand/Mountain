//! # LibraryMountain::ExtensionManagement::Gallery::Version::Candidate: version candidates
//!
//! ## Contract
//!
//! - `Version_Candidate::CandidateVersion_Candidate`: one candidate version extracted from a
//!   registry entry.
//! - `Version_Assets::Fn`: signature and translation assets of one raw row.
//! - `Push_Candidate::Fn`: adds one safe version row.
//! - `Version_Candidates::Fn`: every version candidate named by `allVersions`.
//! - `Primary_Candidate::Fn`: the candidate for an entry's primary version.
//! - `Candidate_Accepted::Fn`: pre-release and engine filter decision.
//! - `Engine_String::Fn`: `engines.vscode` string of an engines object.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each item.

/// One candidate version extracted from a registry entry.
pub mod Version_Candidate;

/// Signature and translation assets of one raw row.
pub mod Version_Assets;

/// Adds one safe version row.
pub mod Push_Candidate;

/// Every version candidate named by `allVersions`.
pub mod Version_Candidates;

/// The candidate for an entry's primary version.
pub mod Primary_Candidate;

/// Pre-release and engine filter decision.
pub mod Candidate_Accepted;

/// `engines.vscode` string of an engines object.
pub mod Engine_String;
