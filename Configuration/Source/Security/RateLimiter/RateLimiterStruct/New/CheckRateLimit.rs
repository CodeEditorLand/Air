//! # LibraryAir::Security::RateLimiter::RateLimiterStruct::New::CheckRateLimit: check both buckets and return `ip_allowed && client_allowed`; both buckets are consumed even when the IP check denies

impl RateLimiterRateLimiterStruct {
	/// Check both buckets and return `ip_allowed && client_allowed`; both
	/// buckets are consumed even when the IP check denies.
	///
	/// # Errors
	///
	/// Propagates errors from the two checks; currently none.
	pub async fn CheckRateLimit(
		&self,

		ip: &str,

		client_id: &str,
	) -> Result<bool> {
		let ip_allowed = self.CheckIPRateLimit(ip).await?;

		Ok(ip_allowed && self.CheckClientRateLimit(client_id).await?)
	}
}

use std::{sync::Arc, time::Duration};

use crate::{
	Result,
	Security::{
		RateLimitConfig::RateLimitConfiguration as RateLimitConfig,
		RateLimitStatus::SecurityRateLimitStatus as RateLimitStatus,
		RateLimiter::RateLimiterStruct::RateLimiterRateLimiterStruct,
		TokenBucket::SecurityTokenBucket as TokenBucket,
	},
};
