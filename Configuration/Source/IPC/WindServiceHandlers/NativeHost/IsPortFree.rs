//! Wire method: `nativeHost:isPortFree`.
//!
//! Checks whether a TCP port is free by attempting to bind on localhost.

use serde_json::{Value, json};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Port =
		(Arguments).get(0).and_then(::serde_json::Value::as_u64).unwrap_or(0)
			as u16;

	if Port == 0 {
		Ok(json!(false))
	} else {
		let Free = tokio::net::TcpListener::bind(std::net::SocketAddr::from((
			[127, 0, 0, 1],
			Port,
		)))
		.await
		.is_ok();

		Ok(json!(Free))
	}
}
