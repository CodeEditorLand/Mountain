//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Test::ScopesMatchCaseInsensitively: scopes match case insensitively

#[test]
fn Scopes_Match_Case_Insensitively() {
	assert!(ScopesMatch::Fn(&[String::from("repo")], &[String::from("REPO")]));

	assert!(!ScopesMatch::Fn(&[String::from("repo")], &[String::from("gist")]));
}

use super::super::Credential::ScopesMatch;
