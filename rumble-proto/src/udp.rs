//! UDP datagram framing and safe ping messages.
//!
//! Generated protobuf messages are available in [`crate::raw::udp`].

use prost::Message;

use crate::{Error, Version, raw::udp as raw};

/// UDP message type IDs.
///
/// Source: Mumble's [`MUMBLE_ALL_UDP_MESSAGES`](https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/MumbleProtocol.h#L57-L59).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum UdpMessageType {
    Audio = 0,
    Ping = 1,
}

impl TryFrom<u8> for UdpMessageType {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Audio),
            1 => Ok(Self::Ping),
            _ => Err(Error::UnknownUdpMessageType(value)),
        }
    }
}

impl From<UdpMessageType> for u8 {
    fn from(message_type: UdpMessageType) -> Self {
        message_type as u8
    }
}

/// Maximum size of a Mumble UDP packet, including its type byte.
///
/// Source: Mumble's [`MAX_UDP_PACKET_SIZE`](https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/MumbleProtocol.h#L66-L67).
pub const MAX_PACKET_SIZE: usize = 1024;

fn encode<M: Message>(message_type: UdpMessageType, message: &M) -> Result<Vec<u8>, Error> {
    encode_payload(message_type, &message.encode_to_vec())
}

/// Encode an already serialized protobuf payload as a Mumble UDP datagram.
pub fn encode_payload(message_type: UdpMessageType, payload: &[u8]) -> Result<Vec<u8>, Error> {
    let packet_len = payload.len() + 1;
    if packet_len > MAX_PACKET_SIZE {
        return Err(Error::UdpPacketTooLarge {
            actual: packet_len,
            limit: MAX_PACKET_SIZE,
        });
    }

    let mut packet = Vec::with_capacity(packet_len);
    packet.push(message_type as u8);
    packet.extend_from_slice(payload);
    Ok(packet)
}

/// Split a UDP datagram into its message type and protobuf payload.
///
/// The type-byte framing and non-empty payload requirement follow Mumble's
/// [`UDP decoder`](https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/MumbleProtocol.cpp#L516-L580).
pub fn decode_packet(packet: &[u8]) -> Result<(UdpMessageType, &[u8]), Error> {
    if packet.is_empty() {
        return Err(Error::UdpDatagramEmpty);
    }
    if packet.len() > MAX_PACKET_SIZE {
        return Err(Error::UdpPacketTooLarge {
            actual: packet.len(),
            limit: MAX_PACKET_SIZE,
        });
    }
    if packet.len() == 1 {
        return Err(Error::UdpPayloadMissing);
    }

    let message_type = UdpMessageType::try_from(packet[0])?;
    Ok((message_type, &packet[1..]))
}

fn decode_raw_ping(packet: &[u8]) -> Result<raw::Ping, Error> {
    let (message_type, payload) = decode_packet(packet)?;
    if message_type != UdpMessageType::Ping {
        return Err(Error::UnexpectedUdpMessageType(message_type as u8));
    }

    raw::Ping::decode(payload).map_err(|error| Error::Decode(error.to_string()))
}

fn encode_ping(message: &raw::Ping) -> Result<Vec<u8>, Error> {
    let packet = encode(UdpMessageType::Ping, message)?;
    if packet.len() == 1 {
        Err(Error::EmptyPingPayload)
    } else {
        Ok(packet)
    }
}

/// A client-to-server UDP ping request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PingRequest {
    timestamp: u64,
    request_extended_information: bool,
}

impl PingRequest {
    pub const fn new(timestamp: u64, request_extended_information: bool) -> Self {
        Self {
            timestamp,
            request_extended_information,
        }
    }

    pub const fn timestamp(&self) -> u64 {
        self.timestamp
    }

    pub const fn request_extended_information(&self) -> bool {
        self.request_extended_information
    }

    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        encode_ping(&raw::Ping {
            timestamp: self.timestamp,
            request_extended_information: self.request_extended_information,
            ..Default::default()
        })
    }

    pub fn decode(packet: &[u8]) -> Result<Self, Error> {
        let message = decode_raw_ping(packet)?;
        Ok(Self {
            timestamp: message.timestamp,
            request_extended_information: message.request_extended_information,
        })
    }
}

/// Server information returned in response to an extended UDP ping.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ServerInfo {
    version: Version,
    user_count: u32,
    max_user_count: u32,
    max_bandwidth_per_user: u32,
}

impl ServerInfo {
    pub fn new(
        version: Version,
        user_count: u32,
        max_user_count: u32,
        max_bandwidth_per_user: u32,
    ) -> Result<Self, Error> {
        if version.is_unknown() {
            return Err(Error::InvalidServerVersion);
        }

        Ok(Self {
            version,
            user_count,
            max_user_count,
            max_bandwidth_per_user,
        })
    }

    pub const fn version(&self) -> Version {
        self.version
    }

    pub const fn user_count(&self) -> u32 {
        self.user_count
    }

    pub const fn max_user_count(&self) -> u32 {
        self.max_user_count
    }

    /// Maximum bandwidth per user in Mumble's raw bit/s units.
    ///
    /// Mumble divides this value by 8 when enforcing byte-rate limits; see
    /// [`Server.cpp`](https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/murmur/Server.cpp#L1153-L1161).
    pub const fn max_bandwidth_per_user(&self) -> u32 {
        self.max_bandwidth_per_user
    }
}

/// A server-to-client UDP ping response.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PingResponse {
    timestamp: u64,
    server_info: Option<ServerInfo>,
}

impl PingResponse {
    pub fn new(timestamp: u64, server_info: Option<ServerInfo>) -> Self {
        Self {
            timestamp,
            server_info,
        }
    }

    pub const fn timestamp(&self) -> u64 {
        self.timestamp
    }

    pub fn server_info(&self) -> Option<&ServerInfo> {
        self.server_info.as_ref()
    }

    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        let (server_version_v2, user_count, max_user_count, max_bandwidth_per_user) =
            match self.server_info.as_ref() {
                Some(info) => (
                    info.version.as_u64(),
                    info.user_count,
                    info.max_user_count,
                    info.max_bandwidth_per_user,
                ),
                None => (0, 0, 0, 0),
            };

        encode_ping(&raw::Ping {
            timestamp: self.timestamp,
            server_version_v2,
            user_count,
            max_user_count,
            max_bandwidth_per_user,
            ..Default::default()
        })
    }

    pub fn decode(packet: &[u8]) -> Result<Self, Error> {
        let message = decode_raw_ping(packet)?;
        // Mumble uses a nonzero server_version_v2 to indicate that optional
        // extended information is present; see MumbleProtocol.cpp lines 694-701 at
        // https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/MumbleProtocol.cpp#L694-L701.
        let server_info = if message.server_version_v2 == 0 {
            None
        } else {
            Some(ServerInfo::new(
                Version::from_u64(message.server_version_v2),
                message.user_count,
                message.max_user_count,
                message.max_bandwidth_per_user,
            )?)
        };

        Ok(Self {
            timestamp: message.timestamp,
            server_info,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_request_has_a_golden_datagram() {
        let request = PingRequest::new(1, true);
        let packet = request.encode().unwrap();

        assert_eq!(packet, [1, 8, 1, 16, 1]);
        assert_eq!(PingRequest::decode(&packet).unwrap(), request);
    }

    #[test]
    fn ping_response_round_trip() {
        let info = ServerInfo::new(Version::new(1, 5, 735), 2, 10, 128_000).unwrap();
        let response = PingResponse::new(42, Some(info));
        let packet = response.encode().unwrap();
        let decoded = PingResponse::decode(&packet).unwrap();

        assert_eq!(decoded, response);
        let info = decoded.server_info().unwrap();
        assert_eq!(info.version(), Version::new(1, 5, 735));
        assert_eq!(info.user_count(), 2);
        assert_eq!(info.max_user_count(), 10);
        assert_eq!(info.max_bandwidth_per_user(), 128_000);
    }

    #[test]
    fn ping_response_without_extended_information() {
        let response = PingResponse::new(7, None);
        let decoded = PingResponse::decode(&response.encode().unwrap()).unwrap();

        assert_eq!(decoded, response);
        assert!(decoded.server_info().is_none());
    }

    #[test]
    fn server_info_requires_a_version() {
        assert!(matches!(
            ServerInfo::new(Version::UNKNOWN, 0, 0, 0),
            Err(Error::InvalidServerVersion)
        ));
    }

    #[test]
    fn empty_ping_is_rejected() {
        assert!(matches!(
            PingRequest::new(0, false).encode(),
            Err(Error::EmptyPingPayload)
        ));
        assert!(matches!(
            PingResponse::new(0, None).encode(),
            Err(Error::EmptyPingPayload)
        ));
    }

    #[test]
    fn decode_rejects_invalid_datagrams() {
        assert!(matches!(decode_packet(&[]), Err(Error::UdpDatagramEmpty)));
        assert!(matches!(decode_packet(&[1]), Err(Error::UdpPayloadMissing)));
        assert!(matches!(
            decode_packet(&[2, 8, 1]),
            Err(Error::UnknownUdpMessageType(2))
        ));
        assert!(matches!(
            decode_packet(&vec![1; MAX_PACKET_SIZE + 1]),
            Err(Error::UdpPacketTooLarge { .. })
        ));
        assert!(matches!(
            PingResponse::decode(&[0, 8, 1]),
            Err(Error::UnexpectedUdpMessageType(0))
        ));
    }

    #[test]
    fn encode_rejects_oversized_datagrams() {
        let payload = vec![0; MAX_PACKET_SIZE];
        assert!(matches!(
            encode_payload(UdpMessageType::Audio, &payload),
            Err(Error::UdpPacketTooLarge { .. })
        ));
    }
}
