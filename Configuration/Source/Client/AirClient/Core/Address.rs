use crate::Client::AirClient::Struct;

impl Struct {
	/// Address of the Air daemon.
	pub fn address(&self) -> &str { &self.address }
}
