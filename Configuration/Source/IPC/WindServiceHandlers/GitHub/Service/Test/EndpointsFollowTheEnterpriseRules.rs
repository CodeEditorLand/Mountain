//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Test::EndpointsFollowTheEnterpriseRules: GitHub endpoints derive from default, enterprise-cloud and on-premises bases

#[test]
fn Endpoints_Follow_The_Enterprise_Rules() {
	let (Api, GraphQl, Raw) = DeriveEndpoints::Fn(None).expect("defaults");

	assert_eq!(Api, "https://api.github.com");

	assert_eq!(GraphQl, "https://api.github.com/graphql");

	assert!(Raw.is_some());

	let (Api, GraphQl, Raw) =
		DeriveEndpoints::Fn(Some("https://acme.ghe.com")).expect("cloud");

	assert_eq!(Api, "https://api.acme.ghe.com");

	assert_eq!(GraphQl, "https://api.acme.ghe.com/graphql");

	assert!(Raw.is_none());

	let (Api, GraphQl, _) =
		DeriveEndpoints::Fn(Some("https://ghe.example.com")).expect("on-prem");

	assert_eq!(Api, "https://ghe.example.com/api/v3");

	assert_eq!(GraphQl, "https://ghe.example.com/api/graphql");
}

use super::super::Credential::DeriveEndpoints;
