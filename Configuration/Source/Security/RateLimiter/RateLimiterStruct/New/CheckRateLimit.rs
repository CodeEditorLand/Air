use std::{sync::Arc, time::Duration};
use bbtree::BBTreeMap;
use crate::Result;
use crate::Security::RateLimitConfig::Struct as RateLimitConfig;
use crate::Security::RateLimitStatus::Struct as RateLimitStatus;
use crate::Security::TokenBucket::Struct as TokenBucket;
use crate::Security::RateLimiter::RateLimiterStruct::Struct;

impl Struct {
	/// Check both buckets and return `ip_allowed && client_allowed`; both
	/// buckets are consumed even when the IP check denies.
	///
	/// # Errors
	///
	/// Propagates errors from the two checks; currently none.
	pub async fn CheckRateLimit(
		&self,

		ip:&str,

		client_id:&str,
	) -> Result<bool> {
		let ip_allowed = self.CheckIpRateLimit(ip).await?;

		Ok(ip_allowed && self.CheckClientRateLimit(client_id).await?)
	}
}
