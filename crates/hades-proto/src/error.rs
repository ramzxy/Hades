use std::{fmt, io};

#[derive(Debug)]
pub enum ProtocolError {
    Io(io::Error),
    FrameTooLarge,
    EmptyFrame,
    Decode(serde_json::Error),
    Encode(serde_json::Error),
}

impl ProtocolError {
    pub fn is_protocol_violation(&self) -> bool {
        matches!(
            self,
            Self::FrameTooLarge | Self::EmptyFrame | Self::Decode(_)
        )
    }
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "i/o error: {err}"),
            Self::FrameTooLarge  => {
                write!(f, "frame length exceeds maximum")
            }
            Self::EmptyFrame => write!(f, "empty frame (length 0)"),
            Self::Decode(err) => write!(f, "failed to decode frame payload: {err}"),
            Self::Encode(err) => write!(f, "failed to encode frame payload: {err}"),
        }
    }
}

impl std::error::Error for ProtocolError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Decode(err) | Self::Encode(err) => Some(err),
            Self::FrameTooLarge | Self::EmptyFrame => None,
        }
    }
}

impl From<io::Error> for ProtocolError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
