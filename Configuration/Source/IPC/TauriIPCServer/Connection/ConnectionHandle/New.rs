use super::*;

impl Struct {

	/// Creates a handle with score 100.0, zero errors and a new UUID.
	pub fn new() -> Self {
		Self {
			created_at:std::time::Instant::now(),

			error_count:0,

			health_score:100.0,

			id:uuid::Uuid::new_v4().to_string(),

			last_used:std::time::Instant::now(),
		}
	}
}
