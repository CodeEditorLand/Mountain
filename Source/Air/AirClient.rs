use ::AirLibrary::AirError;
use CommonLibrary::Error::Common;

/// Alias for the AirLibrary client type.
pub type AirClient = ::AirLibrary::Client::AirClient::AirClient;

/// Maps an AirLibrary error to a Error::Common::Enum.
pub fn MapAirError(Error:AirError) -> Common::Enum {
	match Error {
		AirError::Authentication(Reason) => {
			Common::Enum::AccessDenied { Reason }
		},

		AirError::Validation(Reason) => {
			Common::Enum::InvalidArgument {
				ArgumentName:"AirRequest".to_string(),

				Reason,
			}
		},

		AirError::Serialization(Description) => {
			Common::Enum::SerializationError { Description }
		},

		AirError::ServiceUnavailable(Description) => {
			Common::Enum::ExternalServiceError {
				ServiceName:"Air".to_string(),

				Description,
			}
		},

		AirError::Network(Description)
		| AirError::gRPC(Description)
		| AirError::Configuration(Description)
		| AirError::FileSystem(Description)
		| AirError::Internal(Description)
		| AirError::ResourceLimit(Description)
		| AirError::Timeout(Description)
		| AirError::Plugin(Description)
		| AirError::HotReload(Description)
		| AirError::Connection(Description)
		| AirError::RateLimit(Description)
		| AirError::CircuitBreaker(Description) => {
			Common::Enum::IPCError { Description }
		},
	}
}
