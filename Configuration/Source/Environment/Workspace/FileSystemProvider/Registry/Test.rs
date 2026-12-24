//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Test: tests

	/// Extracts only non-`file` URI schemes; bare paths and Windows drive
	/// paths are not schemes.
	#[test]
	fn scheme_of_extracts_only_non_file_uri_schemes() {
		assert_eq!(SchemeOf("memfs:/a/b"), Some("memfs".to_string()));

		assert_eq!(SchemeOf("  MEMFS:/a  "), Some("memfs".to_string()));

		assert_eq!(SchemeOf("a+b-c.d://host/x"), Some("a+b-c.d".to_string()));

		assert_eq!(SchemeOf("file:///tmp/a"), None);

		assert_eq!(SchemeOf("C:\\Users\\a"), None);

		assert_eq!(SchemeOf("/tmp/a"), None);

		assert_eq!(SchemeOf("plain"), None);

		assert_eq!(SchemeOf(""), None);

		assert_eq!(SchemeOf("1abc:/x"), None);
	}

	/// Register normalizes the scheme, records capability flags and the
	/// default sidecar, and rejects empty/invalid/reserved schemes.
	#[test]
	fn register_normalizes_and_validates_schemes() {
		let Entry = Register(
			"LandTest-Reg",
			101,
			CapabilityReadonly | CapabilityPathCaseSensitive,
			Some(json!({ "value": "read only" })),
			"",
		)
		.expect("valid scheme");

		assert_eq!(Entry.Scheme, "landtest-reg");

		assert_eq!(Entry.Handle, 101);

		assert_eq!(Entry.SideCarIdentifier, DefaultSideCarIdentifier);

		assert!(Entry.ReadOnly);

		assert!(Entry.CaseSensitive);

		assert!(Entry.HasCapability(CapabilityReadonly));

		assert!(!Entry.HasCapability(CapabilityTrash));

		assert!(Register("", 1, 0, None, "s").is_err());

		assert!(Register("file", 1, 0, None, "s").is_err());

		assert!(Register("bad scheme", 1, 0, None, "s").is_err());

		let _ = UnregisterByHandle(101);

		assert!(Lookup("landtest-reg").is_none());
	}

	/// Lookup, snapshot, unregister-by-handle and unregister-by-scheme keep
	/// the scheme and handle maps consistent.
	#[test]
	fn lookup_unregister_and_snapshot_stay_consistent() {
		let First = Register("landtest-lookup-a", 201, 2, None, "cocoon-a")
			.expect("first");

		let Second = Register("landtest-lookup-b", 202, 2, None, "cocoon-b")
			.expect("second");

		assert_eq!(
			Lookup("LANDTEST-LOOKUP-A").map(|Entry| Entry.Handle),
			Some(201)
		);

		assert_eq!(
			UnregisterByHandle(201).map(|Entry| Entry.Scheme),
			Some("landtest-lookup-a".to_string())
		);

		assert!(Lookup("landtest-lookup-a").is_none());

		assert_eq!(
			UnregisterByScheme("LANDTEST-LOOKUP-B").map(|Entry| Entry.Handle),
			Some(202)
		);

		assert!(Lookup("landtest-lookup-b").is_none());

		let Snapshot = Snapshot();

		assert!(!Snapshot.iter().any(|Entry| Entry.Scheme == First.Scheme));

		assert!(!Snapshot.iter().any(|Entry| Entry.Scheme == Second.Scheme));
	}

	/// Re-registering a scheme or a handle moves the reverse mapping instead
	/// of leaving a stale alias behind.
	#[test]
	fn replacing_a_scheme_or_handle_drops_stale_mappings() {
		let _ = Register("landtest-replace-a", 301, 2, None, "s").expect("a");

		let _ = Register("landtest-replace-b", 302, 2, None, "s").expect("b");

		// Same handle re-registered under a new scheme removes the old scheme.
		let _ = Register("landtest-replace-c", 301, 2, None, "s").expect("c");

		assert!(Lookup("landtest-replace-a").is_none());

		assert_eq!(
			Lookup("landtest-replace-c").map(|Entry| Entry.Handle),
			Some(301)
		);

		// Same scheme re-registered with a new handle removes the old handle.
		let _ = Register("landtest-replace-b", 303, 2, None, "s").expect("b2");

		assert_eq!(
			Lookup("landtest-replace-b").map(|Entry| Entry.Handle),
			Some(303)
		);

		assert!(UnregisterByHandle(302).is_none());

		assert_eq!(
			UnregisterByHandle(303).map(|Entry| Entry.Scheme),
			Some("landtest-replace-b".to_string())
		);

		assert_eq!(
			UnregisterByHandle(301).map(|Entry| Entry.Scheme),
			Some("landtest-replace-c".to_string())
		);
	}

	/// `Components` parses a string URI with userinfo/port/percent-decoding,
	/// keeps a raw URI object verbatim, and falls back to a manual split for
	/// unusual schemes.
	#[test]
	fn components_parse_strings_objects_and_fallback_schemes() {
		let Parsed = Components("memfs://user:pass@host:1234/a%20b?x=1#frag");

		assert_eq!(Parsed["scheme"], json!("memfs"));

		assert_eq!(Parsed["authority"], json!("user:pass@host:1234"));

		assert_eq!(Parsed["path"], json!("/a b"));

		assert_eq!(Parsed["query"], json!("x=1"));

		assert_eq!(Parsed["fragment"], json!("frag"));

		let Raw = ResourceFrom(
			Some(
				&json!({ "uri": { "fragment": "f", "path": "/raw", "query": "q", "scheme": "MEMFS" } }),
			),
			"file:///fallback",
		);

		assert_eq!(Raw["scheme"], json!("memfs"));

		assert_eq!(Raw["path"], json!("/raw"));

		assert_eq!(Raw["query"], json!("q"));

		assert_eq!(Raw["fragment"], json!("f"));

		let Fallback =
			ResourceFrom(Some(&json!({ "other": true })), "file:///tmp/a");

		assert_eq!(Fallback["scheme"], json!("file"));

		assert_eq!(Fallback["path"], json!("/tmp/a"));

		let Bare = Components("/tmp/a");

		assert_eq!(Bare["scheme"], json!(""));

		assert_eq!(Bare["path"], json!("/tmp/a"));
	}

	/// `NumberAt` accepts an object field, a positional item, a numeric string
	/// and a `{ "value": ... }` wrapper.
	#[test]
	fn number_at_reads_object_positional_string_and_wrapper() {
		assert_eq!(NumberAt(&json!({ "handle": 5 }), "handle", 0), Some(5));

		assert_eq!(NumberAt(&json!([7, 8]), "handle", 1), Some(8));

		assert_eq!(NumberAt(&json!({ "handle": "9" }), "handle", 0), Some(9));

		assert_eq!(
			NumberAt(&json!({ "handle": { "value": 10 } }), "handle", 0),
			Some(10)
		);

		assert_eq!(NumberAt(&json!({}), "handle", 0), None);
	}

	/// Legacy notification payloads populate and remove registrations.
	#[test]
	fn register_and_unregister_from_params() {
		let Entry = RegisterFromParams(&json!({
			"capabilities": 2,
			"extensionId": "publisher.ext",
			"handle": 401,
			"isCaseSensitive": true,
			"isReadonly": true,
			"scheme": "LandTest-Params",
			"sidecar": "cocoon-params"
		}))
		.expect("legacy registration");

		assert_eq!(Entry.Scheme, "landtest-params");

		assert_eq!(Entry.Handle, 401);

		assert_eq!(Entry.SideCarIdentifier, "cocoon-params");

		assert!(Entry.ReadOnly);

		assert!(Entry.CaseSensitive);

		assert_eq!(Entry.ExtensionIdentifier, Some(json!("publisher.ext")));

		let Removed = UnregisterFromParams(&json!({ "handle": 401 }));

		assert_eq!(
			Removed.map(|Entry| Entry.Scheme),
			Some("landtest-params".to_string())
		);

		let ByScheme = RegisterFromParams(&json!({
			"handle": "402",
			"scheme": "landtest-params-2"
		}))
		.expect("numeric string handle");

		assert_eq!(ByScheme.Handle, 402);

		assert_eq!(ByScheme.Capabilities, CapabilityFileReadWrite);

		assert_eq!(ByScheme.SideCarIdentifier, DefaultSideCarIdentifier);

		assert!(
			UnregisterFromParams(&json!({ "scheme": "landtest-params-2" }))
				.is_some()
		);

		assert!(
			RegisterFromParams(&json!({ "scheme": "landtest-params-3" }))
				.is_err()
		);

		assert!(
			RegisterFromParams(&json!({ "scheme": "file", "handle": 1 }))
				.is_err()
		);
	}

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use super::Constants::CapabilityFileReadWrite::Const as CapabilityFileReadWrite;
use super::Constants::CapabilityPathCaseSensitive::Const as CapabilityPathCaseSensitive;
use super::Constants::CapabilityReadonly::Const as CapabilityReadonly;
use super::Constants::CapabilityTrash::Const as CapabilityTrash;
use super::Constants::DefaultSideCarIdentifier::Const as DefaultSideCarIdentifier;
use super::Lookup::SchemeOf::Fn as SchemeOf;
use super::Lookup::Register::Fn as Register;
use super::Lookup::UnregisterByHandle::Fn as UnregisterByHandle;
use super::Lookup::UnregisterByScheme::Fn as UnregisterByScheme;
use super::Lookup::Lookup::Fn as Lookup;
use super::Lookup::Snapshot::Fn as Snapshot;
use super::Parameters::NumberAt::Fn as NumberAt;
use super::Parameters::RegisterFromParams::Fn as RegisterFromParams;
use super::Parameters::UnregisterFromParams::Fn as UnregisterFromParams;
use super::Components::Components::Fn as Components;
use super::Components::ResourceFrom::Fn as ResourceFrom;


	use super::*;
