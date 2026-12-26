//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::JsNumber: JavaScript number coercion helpers

/// JavaScript `parseFloat(Text)`: parses the longest numeric prefix after
/// leading whitespace; `None` means `NaN`.
pub(crate) fn ParseFloat(Text:&str) -> Option<f64> {
	let Trimmed = Text.trim_start();

	let Bytes = Trimmed.as_bytes();

	if Bytes.is_empty() {
		return None;
	}

	let (Sign, Rest) = match Bytes[0] {
		b'+' => (1.0, &Trimmed[1..]),

		b'-' => (-1.0, &Trimmed[1..]),

		_ => (1.0, Trimmed),
	};

	if Rest.starts_with("Infinity") {
		return Some(Sign * f64::INFINITY);
	}

	let RestBytes = Rest.as_bytes();

	let mut Index = 0usize;

	let mut SawDigit = false;

	while Index < RestBytes.len() && RestBytes[Index].is_ascii_digit() {
		Index += 1;

		SawDigit = true;
	}

	if Index < RestBytes.len() && RestBytes[Index] == b'.' {
		Index += 1;

		while Index < RestBytes.len() && RestBytes[Index].is_ascii_digit() {
			Index += 1;

			SawDigit = true;
		}
	}

	if !SawDigit {
		return None;
	}

	if Index < RestBytes.len()
		&& (RestBytes[Index] == b'e' || RestBytes[Index] == b'E')
	{
		let mut ExponentEnd = Index + 1;

		if ExponentEnd < RestBytes.len()
			&& (RestBytes[ExponentEnd] == b'+'
				|| RestBytes[ExponentEnd] == b'-')
		{
			ExponentEnd += 1;
		}

		let DigitsStart = ExponentEnd;

		while ExponentEnd < RestBytes.len()
			&& RestBytes[ExponentEnd].is_ascii_digit()
		{
			ExponentEnd += 1;
		}

		// An incomplete exponent is not part of the parsed prefix.
		if ExponentEnd > DigitsStart {
			Index = ExponentEnd;
		}
	}

	let mut Normalized = Rest[..Index].to_string();

	if Normalized.starts_with('.') {
		Normalized.insert(0, '0');
	}

	if Normalized.ends_with('.') {
		Normalized.push('0');
	}

	let Number = Normalized.parse::<f64>().ok()?;

	Some(Sign * Number)
}

/// JavaScript `Number(Text)`: the whole trimmed string must be numeric;
/// `None` means `NaN`.
pub(crate) fn ToNumber(Text:&str) -> Option<f64> {
	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return Some(0.0);
	}

	for (Prefix, Radix) in
		[("0x", 16), ("0X", 16), ("0b", 2), ("0B", 2), ("0o", 8), ("0O", 8)]
	{
		if let Some(Digits) = Trimmed.strip_prefix(Prefix) {
			return u128::from_str_radix(Digits, Radix)
				.ok()
				.map(|Value| Value as f64);
		}
	}

	match Trimmed {
		"Infinity" | "+Infinity" => return Some(f64::INFINITY),

		"-Infinity" => return Some(f64::NEG_INFINITY),

		_ => {},
	}

	let Bytes = Trimmed.as_bytes();

	let mut Index = 0usize;

	if Bytes[Index] == b'+' || Bytes[Index] == b'-' {
		Index += 1;
	}

	let mut SawDigit = false;

	while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
		Index += 1;

		SawDigit = true;
	}

	if Index < Bytes.len() && Bytes[Index] == b'.' {
		Index += 1;

		while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
			Index += 1;

			SawDigit = true;
		}
	}

	if !SawDigit {
		return None;
	}

	if Index < Bytes.len() && (Bytes[Index] == b'e' || Bytes[Index] == b'E') {
		Index += 1;

		if Index < Bytes.len() && (Bytes[Index] == b'+' || Bytes[Index] == b'-')
		{
			Index += 1;
		}

		let DigitsStart = Index;

		while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
			Index += 1;
		}

		if Index == DigitsStart {
			return None;
		}
	}

	if Index != Bytes.len() {
		return None;
	}

	let mut Normalized = Trimmed.to_string();

	if Normalized.starts_with('+') {
		Normalized.remove(0);
	}

	if Normalized.starts_with('.') {
		Normalized.insert(0, '0');
	}

	if Normalized.starts_with("-.") {
		Normalized.insert(1, '0');
	}

	if Normalized.ends_with('.') {
		Normalized.push('0');
	}

	Normalized.parse::<f64>().ok()
}

/// JavaScript `String(Number)` for a JSON number.
pub(crate) fn NumberToString(Number:&serde_json::Number) -> String {
	if let Some(Integer) = Number.as_i64() {
		return Integer.to_string();
	}

	if let Some(Integer) = Number.as_u64() {
		return Integer.to_string();
	}

	let Float = Number.as_f64().unwrap_or(0.0);

	if Float == 0.0 {
		return "0".to_string();
	}

	if Float.is_finite() && Float.fract() == 0.0 && Float.abs() < 1e21 {
		return format!("{:.0}", Float);
	}

	format!("{}", Float)
}
