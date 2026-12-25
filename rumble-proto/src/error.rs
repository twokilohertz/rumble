use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("protobuf decoding failed: {0}")]
    Decode(String),

    #[error("TCP frame header is truncated: expected 6 bytes, got {actual}")]
    TcpHeaderTooShort { actual: usize },

    #[error("unknown TCP message type {0}")]
    UnknownTcpMessageType(u16),

    #[error("TCP payload length {length} exceeds the limit of {limit} bytes")]
    TcpPayloadTooLarge { length: usize, limit: usize },

    #[error("TCP frame length mismatch: expected {expected} bytes, got {actual}")]
    TcpFrameLengthMismatch { expected: usize, actual: usize },

    #[error("UDP datagram is empty")]
    UdpDatagramEmpty,

    #[error("UDP datagram length {actual} exceeds the limit of {limit} bytes")]
    UdpPacketTooLarge { actual: usize, limit: usize },

    #[error("UDP datagram has a message type but no protobuf payload")]
    UdpPayloadMissing,

    #[error("UDP ping has no fields to encode")]
    EmptyPingPayload,

    #[error("unknown UDP message type {0}")]
    UnknownUdpMessageType(u8),

    #[error("expected UDP ping, received message type {0}")]
    UnexpectedUdpMessageType(u8),

    #[error("server information requires a known Mumble version")]
    InvalidServerVersion,
}
