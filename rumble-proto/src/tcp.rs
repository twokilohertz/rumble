//! TCP framing and message-type identifiers.
//!
//! Generated protobuf messages are available in [`crate::raw::tcp`].

use crate::Error;

/// TCP message type IDs.
///
/// Source: Mumble's [`MUMBLE_ALL_TCP_MESSAGES`](https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/MumbleProtocol.h#L23-L50).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u16)]
pub enum TcpMessageType {
    Version = 0,
    Udptunnel = 1,
    Authenticate = 2,
    Ping = 3,
    Reject = 4,
    ServerSync = 5,
    ChannelRemove = 6,
    ChannelState = 7,
    UserRemove = 8,
    UserState = 9,
    BanList = 10,
    TextMessage = 11,
    PermissionDenied = 12,
    Acl = 13,
    QueryUsers = 14,
    CryptSetup = 15,
    ContextActionModify = 16,
    ContextAction = 17,
    UserList = 18,
    VoiceTarget = 19,
    PermissionQuery = 20,
    CodecVersion = 21,
    UserStats = 22,
    RequestBlob = 23,
    ServerConfig = 24,
    SuggestConfig = 25,
    PluginDataTransmission = 26,
}

impl TryFrom<u16> for TcpMessageType {
    type Error = Error;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Version),
            1 => Ok(Self::Udptunnel),
            2 => Ok(Self::Authenticate),
            3 => Ok(Self::Ping),
            4 => Ok(Self::Reject),
            5 => Ok(Self::ServerSync),
            6 => Ok(Self::ChannelRemove),
            7 => Ok(Self::ChannelState),
            8 => Ok(Self::UserRemove),
            9 => Ok(Self::UserState),
            10 => Ok(Self::BanList),
            11 => Ok(Self::TextMessage),
            12 => Ok(Self::PermissionDenied),
            13 => Ok(Self::Acl),
            14 => Ok(Self::QueryUsers),
            15 => Ok(Self::CryptSetup),
            16 => Ok(Self::ContextActionModify),
            17 => Ok(Self::ContextAction),
            18 => Ok(Self::UserList),
            19 => Ok(Self::VoiceTarget),
            20 => Ok(Self::PermissionQuery),
            21 => Ok(Self::CodecVersion),
            22 => Ok(Self::UserStats),
            23 => Ok(Self::RequestBlob),
            24 => Ok(Self::ServerConfig),
            25 => Ok(Self::SuggestConfig),
            26 => Ok(Self::PluginDataTransmission),
            _ => Err(Error::UnknownTcpMessageType(value)),
        }
    }
}

impl From<TcpMessageType> for u16 {
    fn from(message_type: TcpMessageType) -> Self {
        message_type as u16
    }
}

/// Size of Mumble's TCP frame header.
///
/// Source: [`Connection::socketRead` and `messageToNetwork`](https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/Connection.cpp#L120-L125).
pub const HEADER_LEN: usize = 6;

/// Maximum TCP protobuf payload accepted by Mumble.
///
/// Source: Mumble's [`0x7fffff` payload limit](https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/Connection.cpp#L131-L135).
pub const MAX_PAYLOAD_LEN: usize = 0x7f_ffff;

/// Encode an already serialized protobuf payload as a Mumble TCP frame.
///
/// The header layout follows [`Connection::messageToNetwork`](https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/Connection.cpp#L161-L176).
pub fn encode_payload(message_type: TcpMessageType, payload: &[u8]) -> Result<Vec<u8>, Error> {
    if payload.len() > MAX_PAYLOAD_LEN {
        return Err(Error::TcpPayloadTooLarge {
            length: payload.len(),
            limit: MAX_PAYLOAD_LEN,
        });
    }

    let mut frame = Vec::with_capacity(HEADER_LEN + payload.len());
    frame.extend_from_slice(&(message_type as u16).to_be_bytes());
    frame.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    frame.extend_from_slice(payload);
    Ok(frame)
}

/// Split a complete TCP frame into its message type and protobuf payload.
///
/// The header and length checks follow [`Connection::socketRead`](https://github.com/mumble-voip/mumble/blob/f9f2d1b63b15883a470d1abe184342fe509b6dfb/src/Connection.cpp#L113-L141).
pub fn decode_frame(frame: &[u8]) -> Result<(TcpMessageType, &[u8]), Error> {
    if frame.len() < HEADER_LEN {
        return Err(Error::TcpHeaderTooShort {
            actual: frame.len(),
        });
    }

    let message_type = TcpMessageType::try_from(u16::from_be_bytes([frame[0], frame[1]]))?;
    let payload_len = u32::from_be_bytes([frame[2], frame[3], frame[4], frame[5]]) as usize;
    if payload_len > MAX_PAYLOAD_LEN {
        return Err(Error::TcpPayloadTooLarge {
            length: payload_len,
            limit: MAX_PAYLOAD_LEN,
        });
    }

    let expected_len = HEADER_LEN + payload_len;
    if frame.len() != expected_len {
        return Err(Error::TcpFrameLengthMismatch {
            expected: expected_len,
            actual: frame.len(),
        });
    }

    Ok((message_type, &frame[HEADER_LEN..]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw::tcp::Ping;
    use prost::Message;

    #[test]
    fn ping_has_a_golden_frame() {
        let message = Ping {
            timestamp: Some(1),
            ..Default::default()
        };
        let frame = encode_payload(TcpMessageType::Ping, &message.encode_to_vec()).unwrap();

        assert_eq!(frame, [0, 3, 0, 0, 0, 2, 8, 1]);
        let (message_type, payload) = decode_frame(&frame).unwrap();
        let decoded = Ping::decode(payload).unwrap();
        assert_eq!(message_type, TcpMessageType::Ping);
        assert_eq!(decoded.timestamp, Some(1));
    }

    #[test]
    fn decode_rejects_invalid_frames() {
        assert!(matches!(
            decode_frame(&[0; 5]),
            Err(Error::TcpHeaderTooShort { actual: 5 })
        ));
        assert!(matches!(
            decode_frame(&[0, 3, 0, 0, 0, 1]),
            Err(Error::TcpFrameLengthMismatch {
                expected: 7,
                actual: 6
            })
        ));
        assert!(matches!(
            decode_frame(&[0, 99, 0, 0, 0, 0]),
            Err(Error::UnknownTcpMessageType(99))
        ));
        assert!(matches!(
            decode_frame(&[0, 3, 0, 0x80, 0, 0]),
            Err(Error::TcpPayloadTooLarge { .. })
        ));
    }

    #[test]
    fn encode_rejects_oversized_payloads() {
        let payload = vec![0; MAX_PAYLOAD_LEN + 1];
        assert!(matches!(
            encode_payload(TcpMessageType::Ping, &payload),
            Err(Error::TcpPayloadTooLarge { .. })
        ));
    }
}
