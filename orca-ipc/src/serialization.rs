//! Serialization codecs for IPC

use crate::protocol::{Request, Response, Envelope};
use anyhow::Result;
use serde::{de::DeserializeOwned, Serialize};

/// Codec enum for pluggable serialization
#[derive(Debug, Clone, Copy)]
pub enum Codec {
    Bincode,
    Msgpack,
}

impl Codec {
    pub fn name(&self) -> &'static str {
        match self {
            Codec::Bincode => "bincode",
            Codec::Msgpack => "msgpack",
        }
    }

    pub fn encode<T: Serialize>(&self, value: &T) -> Result<Vec<u8>> {
        match self {
            Codec::Bincode => Ok(bincode::serde::encode_to_vec(value, bincode::config::standard())?),
            Codec::Msgpack => Ok(rmp_serde::to_vec(value)?),
        }
    }

    pub fn decode<T: DeserializeOwned>(&self, data: &[u8]) -> Result<T> {
        match self {
            Codec::Bincode => {
                let (value, _) = bincode::serde::decode_from_slice(data, bincode::config::standard())?;
                Ok(value)
            }
            Codec::Msgpack => Ok(rmp_serde::from_slice(data)?),
        }
    }
}

/// Framed codec for length-prefixed messages using enum Codec
pub struct FramedCodec {
    inner: Codec,
}

impl FramedCodec {
    pub fn new_bincode() -> Self {
        Self::new(Codec::Bincode)
    }

    pub fn new_msgpack() -> Self {
        Self::new(Codec::Msgpack)
    }

    fn new(codec: Codec) -> Self {
        Self { inner: codec }
    }

    /// Encode with 4-byte length prefix (big-endian)
    pub fn encode_framed<T: Serialize>(&self, value: &T) -> Result<Vec<u8>> {
        let payload = self.inner.encode(value)?;
        let mut framed = Vec::with_capacity(4 + payload.len());
        framed.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        framed.extend_from_slice(&payload);
        Ok(framed)
    }

    /// Decode from framed data, returns (decoded_value, bytes_consumed)
    pub fn decode_framed<T: DeserializeOwned>(&self, data: &[u8]) -> Result<(T, usize)> {
        if data.len() < 4 {
            return Err(anyhow::anyhow!("Incomplete frame header"));
        }
        let len = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
        if data.len() < 4 + len {
            return Err(anyhow::anyhow!("Incomplete frame body"));
        }
        let value = self.inner.decode(&data[4..4 + len])?;
        Ok((value, 4 + len))
    }
}

/// Default codec registry
pub fn default_codecs() -> Vec<Codec> {
    vec![Codec::Bincode, Codec::Msgpack]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{Request, Response};

    #[test]
    fn test_bincode_roundtrip() {
        let codec = Codec::Bincode;
        let req = Request::SystemHealth;
        let encoded = codec.encode(&req).unwrap();
        let decoded: Request = codec.decode(&encoded).unwrap();
        assert_eq!(req.method_name(), decoded.method_name());
    }

    #[test]
    fn test_msgpack_roundtrip() {
        let codec = Codec::Msgpack;
        let req = Request::SystemStatus;
        let encoded = codec.encode(&req).unwrap();
        let decoded: Request = codec.decode(&encoded).unwrap();
        assert_eq!(req.method_name(), decoded.method_name());
    }

    #[test]
    fn test_framed_codec() {
        let framed = FramedCodec::new_bincode();
        let req = Request::SystemHealth;
        let encoded = framed.encode_framed(&req).unwrap();
        let (decoded, consumed) = framed.decode_framed::<Request>(&encoded).unwrap();
        assert_eq!(req.method_name(), decoded.method_name());
        assert_eq!(consumed, encoded.len());
    }

    #[test]
    fn test_envelope_roundtrip() {
        let codec = Codec::Bincode;
        let envelope = Envelope::new(crate::protocol::RequestId(42), Request::SystemHealth);
        let encoded = codec.encode(&envelope).unwrap();
        let decoded: Envelope<Request> = codec.decode(&encoded).unwrap();
        assert_eq!(envelope.id, decoded.id);
    }
}