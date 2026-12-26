//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Proxy_Bypass: proxy bypass matcher
//!
//! ## Contract
//!
//! - `Fn(Patterns, Host, Port) -> bool`: reports whether `Host` (and optional
//!   `Port`) matches any bypass pattern in `Patterns`. Patterns may be
//!   separated by `,`, `;` or whitespace (covering `NO_PROXY` and the Windows
//!   `ProxyOverride` list).
//! - Supports `*` (bypass everything), `<local>` (simple hostnames without a
//!   dot), leading-dot / `*.` domain suffixes, `*`/`?` globs, optional
//!   `scheme://` prefixes, optional `:port` suffixes and IPv4 CIDR blocks.
//! - A plain pattern matches the exact host or any subdomain of it
//!   (`example.com` bypasses `example.com` and `api.example.com`).
//!
//! ## Limits
//!
//! - Does not resolve hostnames or evaluate PAC scripts.
//! - IPv6 literals are compared literally (brackets stripped); IPv6 CIDR is not
//!   supported.

/// Reports whether `Host`/`Port` is excluded from proxying by `Patterns`.
pub(crate) fn Fn(Patterns:&str, Host:&str, Port:Option<u16>) -> bool {
	let Host = Host
		.trim()
		.trim_matches(|C:char| C == '[' || C == ']')
		.trim_end_matches('.')
		.to_ascii_lowercase();

	if Host.is_empty() {
		return false;
	}

	for Raw in
		Patterns.split(|C:char| C == ',' || C == ';' || C.is_whitespace())
	{
		let Pattern = Raw.trim();

		if Pattern.is_empty() {
			continue;
		}

		if Pattern == "*" {
			return true;
		}

		if Pattern.eq_ignore_ascii_case("<local>") {
			if !Host.contains('.') {
				return true;
			}

			continue;
		}

		// Drop an optional scheme prefix (`http://host`).
		let Without_Scheme = match Pattern.split_once("://") {
			Some((_, Rest)) => Rest,

			None => Pattern,
		};

		// Drop a trailing path unless the pattern is an IPv4 CIDR block.
		let Without_Path = match Without_Scheme.split_once('/') {
			Some((Before, After))
				if !Before.is_empty()
					&& !After.chars().all(|C| C.is_ascii_digit()) =>
			{
				Before
			},

			_ => Without_Scheme,
		};

		let Lowered = Without_Path.trim_end_matches('.').to_ascii_lowercase();

		if Lowered.is_empty() {
			continue;
		}

		if Lowered.contains('/') {
			if Cidr_Matches(&Lowered, &Host) {
				return true;
			}

			continue;
		}

		let (Pattern_Host, Pattern_Port) = Split_Port(&Lowered);

		if let (Some(Wanted), Some(Actual)) = (Pattern_Port, Port) {
			if Wanted != Actual {
				continue;
			}
		}

		if Pattern_Host.is_empty() {
			continue;
		}

		if let Some(Suffix) = Pattern_Host.strip_prefix('.') {
			if Host == Suffix || Host.ends_with(&format!(".{Suffix}")) {
				return true;
			}

			continue;
		}

		if Pattern_Host.contains('*') || Pattern_Host.contains('?') {
			if Glob_Matches(Pattern_Host, &Host) {
				return true;
			}

			continue;
		}

		if Host == Pattern_Host || Host.ends_with(&format!(".{Pattern_Host}")) {
			return true;
		}
	}

	false
}

/// Splits `host:port` (or `[v6]:port`) into the host and optional port.
fn Split_Port(Pattern:&str) -> (&str, Option<u16>) {
	if let Some(Rest) = Pattern.strip_prefix('[') {
		if let Some((Host, After)) = Rest.split_once(']') {
			let Port =
				After.strip_prefix(':').and_then(|P| P.parse::<u16>().ok());

			return (Host, Port);
		}
	}

	match Pattern.rsplit_once(':') {
		Some((Host, Port)) if !Host.contains(':') => {
			match Port.parse::<u16>() {
				Ok(Number) => (Host, Some(Number)),

				Err(_) => (Pattern, None),
			}
		},

		_ => (Pattern, None),
	}
}

/// Matches an IPv4 `a.b.c.d/len` CIDR block against a literal IPv4 host.
fn Cidr_Matches(Pattern:&str, Host:&str) -> bool {
	let Some((Network, Bits)) = Pattern.split_once('/') else {
		return false;
	};

	let Ok(Bits) = Bits.parse::<u32>() else {
		return false;
	};

	let (Some(Network), Some(Address)) = (Ipv4(Network), Ipv4(Host)) else {
		return false;
	};

	if Bits > 32 {
		return false;
	}

	let Mask = match Bits {
		0 => 0u32,

		Other => u32::MAX << (32 - Other),
	};

	(Network & Mask) == (Address & Mask)
}

/// Parses a dotted IPv4 literal into its network-order `u32` value.
fn Ipv4(Text:&str) -> Option<u32> {
	let Parts:Vec<&str> = Text.split('.').collect();

	if Parts.len() != 4 {
		return None;
	}

	let mut Value_ = 0u32;

	for Part in Parts {
		if Part.is_empty() || !Part.bytes().all(|Byte| Byte.is_ascii_digit()) {
			return None;
		}

		let Octet = Part.parse::<u8>().ok()?;

		Value_ = (Value_ << 8) | u32::from(Octet);
	}

	Some(Value_)
}

/// Iterative glob match supporting `*` (any run) and `?` (one character).
fn Glob_Matches(Pattern:&str, Text:&str) -> bool {
	let Pattern:Vec<char> = Pattern.chars().collect();

	let Text:Vec<char> = Text.chars().collect();

	let (mut Pattern_Index, mut Text_Index) = (0usize, 0usize);

	let (mut Star, mut Mark) = (usize::MAX, 0usize);

	while Text_Index < Text.len() {
		if Pattern_Index < Pattern.len()
			&& (Pattern[Pattern_Index] == '?'
				|| Pattern[Pattern_Index] == Text[Text_Index])
		{
			Pattern_Index += 1;

			Text_Index += 1;
		} else if Pattern_Index < Pattern.len() && Pattern[Pattern_Index] == '*'
		{
			Star = Pattern_Index;

			Mark = Text_Index;

			Pattern_Index += 1;
		} else if Star != usize::MAX {
			Pattern_Index = Star + 1;

			Mark += 1;

			Text_Index = Mark;
		} else {
			return false;
		}
	}

	while Pattern_Index < Pattern.len() && Pattern[Pattern_Index] == '*' {
		Pattern_Index += 1;
	}

	Pattern_Index == Pattern.len()
}

#[cfg(test)]
mod Test {
	use super::Fn as Bypass;

	#[test]
	fn Wildcard_Bypasses_Everything() {
		assert!(Bypass("*", "example.com", Some(443)));
	}

	#[test]
	fn Local_Bypasses_Simple_Hostnames_Only() {
		assert!(Bypass("<local>", "intranet", Some(80)));

		assert!(!Bypass("<local>", "intranet.example.com", Some(80)));
	}

	#[test]
	fn Suffix_And_Leading_Dot_Match_Subdomains() {
		assert!(Bypass("example.com", "api.example.com", Some(443)));

		assert!(Bypass(".example.com", "example.com", Some(443)));

		assert!(Bypass("*.example.com", "a.b.example.com", Some(443)));

		assert!(!Bypass("*.example.com", "example.com", Some(443)));

		assert!(!Bypass("example.com", "notexample.com", Some(443)));
	}

	#[test]
	fn Port_Scoped_Pattern_Only_Matches_That_Port() {
		assert!(Bypass("example.com:8080", "example.com", Some(8080)));

		assert!(!Bypass("example.com:8080", "example.com", Some(443)));

		assert!(Bypass("example.com:8080", "example.com", None));
	}

	#[test]
	fn Cidr_Matches_Ipv4_Block() {
		assert!(Bypass("10.0.0.0/8", "10.20.30.40", Some(80)));

		assert!(!Bypass("10.0.0.0/8", "11.0.0.1", Some(80)));

		assert!(!Bypass("10.0.0.0/33", "10.0.0.1", Some(80)));
	}

	#[test]
	fn Semicolon_And_Comma_Lists_Are_Split() {
		assert!(Bypass(
			"localhost;127.*;*.local,corp.example",
			"printer.local",
			Some(80)
		));

		assert!(Bypass(
			"localhost;127.*;*.local,corp.example",
			"corp.example",
			Some(80)
		));

		assert!(!Bypass("localhost;127.*", "example.com", Some(443)));
	}

	#[test]
	fn Scheme_Prefixed_Pattern_Matches_Host() {
		assert!(Bypass("http://bypass.internal", "bypass.internal", Some(80)));
	}
}
