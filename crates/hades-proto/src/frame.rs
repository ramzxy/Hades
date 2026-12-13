use crate::error::ProtocolError;
use serde::{Serialize, de::DeserializeOwned};
use std::io::{Read, Write};

pub const MAX_FRAME_SIZE: usize = 64 * 1024; // 64KB

pub struct Frame {
    payload: Vec<u8>,
}
impl Frame {
    pub fn encode<T: Serialize>(msg: &T) -> Result<Self, ProtocolError> {
        let payload = serde_json::to_vec(msg).map_err(ProtocolError::Encode)?;
        if payload.len() > MAX_FRAME_SIZE {
            return Err(ProtocolError::FrameTooLarge);
        }
        Ok(Self { payload })
    }

    pub fn decode<T: DeserializeOwned>(&self) -> Result<T, ProtocolError> {
        serde_json::from_slice(&self.payload).map_err(ProtocolError::Decode)
    }

    pub fn write_to<W: Write>(&self, writer: &mut W) -> Result<(), ProtocolError> {
        let len_bytes = (self.payload.len() as u32).to_be_bytes();
        writer.write_all(&len_bytes)?;
        writer.write_all(&self.payload)?;
        writer.flush()?;
        Ok(())
    }

    pub fn read_from<R: Read>(reader: &mut R) -> Result<Option<Self>, ProtocolError> {
        let mut header = [0u8; 4];

        match reader.read(&mut header[..1])? {
            0 => return Ok(None),
            _ => {}
        }

        reader.read_exact(&mut header[1..])?;
        let len = u32::from_be_bytes(header) as usize;

        if len == 0 {
            return Err(ProtocolError::EmptyFrame);
        }

        if len > MAX_FRAME_SIZE {
            return Err(ProtocolError::FrameTooLarge);
        }

        let mut payload = vec![0; len];
        reader.read_exact(&mut payload)?;
        Ok(Some(Self { payload }))
    }
}
