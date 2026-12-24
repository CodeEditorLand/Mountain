impl Struct {

	/// Subscribe to real-time updates
	pub async fn SubscribeToUpdates(
		&self,

		Target:String,

		subscriber:String,
	) -> Result<(), String> {
		let mut updates = M!(Locked(self.real_time_updates));

		let TargetClone = Target.clone();

		updates
			.Subscribers
			.entry(TargetClone.clone())
			.or_insert_with(Vec::new)
			.push(subscriber);

		dev_log!("lifecycle", "Subscriber added for target: {}", TargetClone);

		Ok(())
	}
}

use super::*;
