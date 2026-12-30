impl std::fmt::Debug for Struct {

	fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "AirClient({})", self.address)
	}
}

use crate::Client::AirClient::Struct;
