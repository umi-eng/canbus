//! Request (J1939-21)

use crate::id::Pgn;

/// Request (RQST) message payload.
///
/// A Request message (PGN 59904) carries the 18-bit PGN of the parameter group
/// being requested as three little-endian bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Request {
    pgn: Pgn,
}

impl Request {
    /// PGN of the Request message itself.
    pub const PGN: Pgn = Pgn::Request;

    /// Create a new Request payload for the given PGN.
    pub fn new(pgn: Pgn) -> Self {
        Self { pgn }
    }

    /// The requested PGN.
    pub fn pgn(&self) -> Pgn {
        self.pgn
    }

    /// Encode the requested PGN as the three-byte Request payload.
    ///
    /// Only the low 18 bits of the PGN are encoded.
    pub fn to_bytes(&self) -> [u8; 3] {
        let pgn = u32::from(self.pgn) & 0x3FFFF;
        let bytes = pgn.to_le_bytes();
        [bytes[0], bytes[1], bytes[2]]
    }

    /// Decode a Request payload from three little-endian bytes.
    ///
    /// Only the low 18 bits of the decoded value are used.
    pub fn from_bytes(bytes: [u8; 3]) -> Self {
        let pgn = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]) & 0x3FFFF;
        Self::new(Pgn::from(pgn))
    }
}

impl From<Pgn> for Request {
    fn from(pgn: Pgn) -> Self {
        Self::new(pgn)
    }
}

impl From<Request> for Pgn {
    fn from(request: Request) -> Self {
        request.pgn
    }
}

impl From<&Request> for [u8; 3] {
    fn from(value: &Request) -> Self {
        value.to_bytes()
    }
}

impl From<Request> for [u8; 3] {
    fn from(value: Request) -> Self {
        value.to_bytes()
    }
}

impl<'a> TryFrom<&'a [u8]> for Request {
    type Error = &'a [u8];

    fn try_from(value: &'a [u8]) -> Result<Self, Self::Error> {
        let bytes: [u8; 3] = value.try_into().map_err(|_| value)?;
        Ok(Self::from_bytes(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_serialise_layout() {
        let request = Request::new(Pgn::Request);
        let bytes: [u8; 3] = (&request).into();
        assert_eq!(bytes, [0x00, 0xEA, 0x00]);
        assert_eq!(request.to_bytes(), [0x00, 0xEA, 0x00]);
    }

    #[test]
    fn request_roundtrip() {
        for pgn in [
            Pgn::Request,
            Pgn::Acknowledgement,
            Pgn::ProprietaryA,
            Pgn::ProprietaryB(0x12),
            Pgn::ProprietaryB2(0x34),
            Pgn::Other(0x2FFAB),
            Pgn::Other(0x3FFFF),
        ] {
            let request = Request::new(pgn);
            let bytes = request.to_bytes();
            let decoded = Request::try_from(bytes.as_ref()).unwrap();
            assert_eq!(decoded, request);
            assert_eq!(decoded.pgn(), pgn);
        }
    }

    #[test]
    fn request_try_from_wrong_length() {
        assert!(Request::try_from(&[][..]).is_err());
        assert!(Request::try_from([0x00, 0xEA].as_ref()).is_err());
        assert!(Request::try_from([0x00, 0xEA, 0x00, 0x00].as_ref()).is_err());
        assert!(Request::try_from([0u8; 8].as_ref()).is_err());
    }

    #[test]
    fn request_pgn_conversions() {
        let request = Request::from(Pgn::ProprietaryA);
        assert_eq!(Pgn::from(request), Pgn::ProprietaryA);
    }

    #[test]
    fn request_masks_to_18_bits() {
        let request = Request::new(Pgn::Other(0xFFFFFF));
        assert_eq!(request.to_bytes(), [0xFF, 0xFF, 0x03]);

        let decoded = Request::from_bytes([0xFF, 0xFF, 0xFF]);
        assert_eq!(decoded.pgn(), Pgn::Other(0x3FFFF));
    }
}
