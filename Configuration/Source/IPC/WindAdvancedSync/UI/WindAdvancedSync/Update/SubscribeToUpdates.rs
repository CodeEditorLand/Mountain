impl Struct {

	/// Subscribe to real-time updates
	pub async fn SubscribeToUpdates(
		&self,

		Target:String,

		subscriber:String,
	) -> Result<(), String> {
		#[cfg(not(feature = "ReactorWindSync"))]
		{
			let mut updates = M!(Locked(self.real_time_updates));

			let TargetClone = Target.clone();

			updates
				.Subscribers
				.entry(TargetClone.clone())
				.or_insert_with(Vec::new)
				.push(subscriber);
		}

		#[cfg(feature = "ReactorWindSync")]
		{
			self.real_time_updates
				.SubscribeToUpdates(Target.clone(), subscriber)
				.await;
		}

		dev_log!("lifecycle", "Subscriber added for target: {}", Target);

		Ok(())
	}
}

use super::*;
