//! J1939-81 network-management message payloads.
//!
//! These types encode and decode data fields only. Source/destination addresses,
//! CAN identifiers, arbitration timing, and transport-protocol segmentation are
//! handled by the application.

use crate::Pgn;
use crate::name::{Name, NameError, NameFields};

/// J1939 NULL address. An Address Claimed message sent from this address means
/// the Controller Application cannot claim an address.
pub const NULL_ADDRESS: u8 = 254;
/// J1939 global destination address.
pub const GLOBAL_ADDRESS: u8 = 255;
/// Highest source address available to a Controller Application.
pub const MAX_CLAIMABLE_ADDRESS: u8 = 253;
/// First address available for an arbitrary-address-capable CA to resolve a
/// claim conflict.
pub const ARBITRARY_ADDRESS_MIN: u8 = 128;
/// Last address available for an arbitrary-address-capable CA to resolve a
/// claim conflict.
pub const ARBITRARY_ADDRESS_MAX: u8 = 247;

/// Address Claimed/Cannot Claim Address payload (PGN 60928).
///
/// The payload is always the eight little-endian bytes of a NAME. Whether this
/// is an Address Claimed or Cannot Claim Address message is determined by the
/// CAN identifier's source address: 254 indicates Cannot Claim Address; a
/// claimed address is in the range 0 through 253. Address claims are sent to
/// the global destination address (255).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct AddressClaim {
    name: Name,
}

impl AddressClaim {
    /// PGN 60928 (0x00EE00).
    pub const PGN: Pgn = Pgn::AddressClaimed;

    pub const fn new(name: Name) -> Self {
        Self { name }
    }

    pub const fn name(self) -> Name {
        self.name
    }

    /// Returns whether the source address denotes a Cannot Claim Address
    /// message rather than a successful claim.
    pub const fn cannot_claim(source_address: u8) -> bool {
        source_address == NULL_ADDRESS
    }
}

impl From<AddressClaim> for [u8; 8] {
    fn from(value: AddressClaim) -> Self {
        value.name.to_le_bytes()
    }
}

impl From<&AddressClaim> for [u8; 8] {
    fn from(value: &AddressClaim) -> Self {
        value.name.to_le_bytes()
    }
}

impl TryFrom<&[u8]> for AddressClaim {
    type Error = &'static str;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Ok(Self::new(Name::try_from(value)?))
    }
}

/// Payload of a Request (PGN 59904) asking for Address Claimed (PGN 60928).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct RequestAddressClaim;

impl RequestAddressClaim {
    /// PGN of the standard Request message carrying this payload.
    pub const PGN: Pgn = Pgn::Request;
    /// PGN requested by this payload.
    pub const REQUESTED_PGN: Pgn = Pgn::AddressClaimed;

    /// Request data: PGN 60928 in little-endian order.
    pub const fn to_bytes(self) -> [u8; 3] {
        [0x00, 0xEE, 0x00]
    }
}

impl From<RequestAddressClaim> for [u8; 3] {
    fn from(value: RequestAddressClaim) -> Self {
        value.to_bytes()
    }
}

impl TryFrom<&[u8]> for RequestAddressClaim {
    type Error = &'static str;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        if value == [0x00, 0xEE, 0x00] {
            Ok(Self)
        } else {
            Err("payload does not request PGN 60928")
        }
    }
}

/// Commanded Address message payload (PGN 65240).
///
/// This nine-byte payload is carried in the J1939-21 BAM transport protocol;
/// transport is intentionally outside this crate's message primitive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct CommandedAddress {
    target: Name,
    new_source_address: u8,
}

/// Invalid Commanded Address field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CommandedAddressError {
    #[error("new source address must be in the claimable range 0..=253")]
    InvalidSourceAddress,
}

impl CommandedAddress {
    /// PGN 65240 (0x00FED8).
    pub const PGN: Pgn = Pgn::CommandedAddress;

    /// Create a Commanded Address payload for a claimable source address.
    pub fn new(target: Name, new_source_address: u8) -> Result<Self, CommandedAddressError> {
        if new_source_address > MAX_CLAIMABLE_ADDRESS {
            return Err(CommandedAddressError::InvalidSourceAddress);
        }
        Ok(Self {
            target,
            new_source_address,
        })
    }

    /// NAME of the Controller Application being assigned an address.
    pub const fn target(self) -> Name {
        self.target
    }

    pub const fn new_source_address(self) -> u8 {
        self.new_source_address
    }
}

impl From<CommandedAddress> for [u8; 9] {
    fn from(value: CommandedAddress) -> Self {
        let name = value.target.to_le_bytes();
        [
            name[0],
            name[1],
            name[2],
            name[3],
            name[4],
            name[5],
            name[6],
            name[7],
            value.new_source_address,
        ]
    }
}

impl From<&CommandedAddress> for [u8; 9] {
    fn from(value: &CommandedAddress) -> Self {
        let name = value.target.to_le_bytes();
        [
            name[0],
            name[1],
            name[2],
            name[3],
            name[4],
            name[5],
            name[6],
            name[7],
            value.new_source_address,
        ]
    }
}

impl TryFrom<&[u8]> for CommandedAddress {
    type Error = &'static str;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        let bytes: [u8; 9] = value
            .try_into()
            .map_err(|_| "Commanded Address payload must be 9 bytes")?;
        let name = Name::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]);
        Ok(Self {
            target: name,
            new_source_address: bytes[8],
        })
    }
}

/// NAME Management control-mode indicator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum NameManagementMode {
    SetPendingName,
    PendingName,
    CurrentName,
    NameAck,
    NameNack,
    RequestPendingName,
    RequestCurrentName,
    AdoptPendingName,
    RequestNameAddressClaim,
    Reserved(u8),
}

impl NameManagementMode {
    pub const fn from_raw(value: u8) -> Self {
        match value & 0x0F {
            0 => Self::SetPendingName,
            1 => Self::PendingName,
            2 => Self::CurrentName,
            3 => Self::NameAck,
            4 => Self::NameNack,
            5 => Self::RequestPendingName,
            6 => Self::RequestCurrentName,
            7 => Self::AdoptPendingName,
            8 => Self::RequestNameAddressClaim,
            value => Self::Reserved(value),
        }
    }

    pub const fn as_raw(self) -> u8 {
        match self {
            Self::SetPendingName => 0,
            Self::PendingName => 1,
            Self::CurrentName => 2,
            Self::NameAck => 3,
            Self::NameNack => 4,
            Self::RequestPendingName => 5,
            Self::RequestCurrentName => 6,
            Self::AdoptPendingName => 7,
            Self::RequestNameAddressClaim => 8,
            Self::Reserved(value) => value,
        }
    }
}

/// Qualifier flags in byte 2 of a NAME Management message.
///
/// A set flag (`true`) means the corresponding commanded NAME field is ignored
/// (or, for modes 0 and 4, left unchanged/cannot be changed). A clear flag
/// (`false`) means the field is used. For control modes where the flags are not
/// applicable, J1939-81 requires all eight flags to be set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct NameQualifiers {
    pub manufacturer_code: bool,
    pub ecu_instance: bool,
    pub function_instance: bool,
    pub function: bool,
    pub vehicle_system: bool,
    pub vehicle_system_instance: bool,
    pub industry_group: bool,
    pub arbitrary_address_capable: bool,
}

impl NameQualifiers {
    pub const fn all_unqualified() -> Self {
        Self {
            manufacturer_code: true,
            ecu_instance: true,
            function_instance: true,
            function: true,
            vehicle_system: true,
            vehicle_system_instance: true,
            industry_group: true,
            arbitrary_address_capable: true,
        }
    }

    const fn to_byte(self) -> u8 {
        (self.manufacturer_code as u8)
            | ((self.ecu_instance as u8) << 1)
            | ((self.function_instance as u8) << 2)
            | ((self.function as u8) << 3)
            | ((self.vehicle_system as u8) << 4)
            | ((self.vehicle_system_instance as u8) << 5)
            | ((self.industry_group as u8) << 6)
            | ((self.arbitrary_address_capable as u8) << 7)
    }

    const fn from_byte(value: u8) -> Self {
        Self {
            manufacturer_code: value & 0x01 != 0,
            ecu_instance: value & 0x02 != 0,
            function_instance: value & 0x04 != 0,
            function: value & 0x08 != 0,
            vehicle_system: value & 0x10 != 0,
            vehicle_system_instance: value & 0x20 != 0,
            industry_group: value & 0x40 != 0,
            arbitrary_address_capable: value & 0x80 != 0,
        }
    }
}

/// NAME fields carried in the NAME Management payload.
///
/// Identity Number is not part of this message; all other NAME fields are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct NameManagementFields {
    pub manufacturer_code: u16,
    pub ecu_instance: u8,
    pub function_instance: u8,
    pub function: u8,
    pub vehicle_system: u8,
    pub vehicle_system_instance: u8,
    pub industry_group: u8,
    pub arbitrary_address_capable: bool,
}

impl NameManagementFields {
    pub const fn from_name_fields(fields: NameFields) -> Self {
        Self {
            manufacturer_code: fields.manufacturer_code,
            ecu_instance: fields.ecu_instance,
            function_instance: fields.function_instance,
            function: fields.function,
            vehicle_system: fields.vehicle_system,
            vehicle_system_instance: fields.vehicle_system_instance,
            industry_group: fields.industry_group,
            arbitrary_address_capable: fields.arbitrary_address_capable,
        }
    }

    const fn validate(self) -> Result<(), NameError> {
        if self.manufacturer_code > 0x07FF {
            return Err(NameError::ManufacturerCodeOutOfRange);
        }
        if self.ecu_instance > 0x07 {
            return Err(NameError::EcuInstanceOutOfRange);
        }
        if self.function_instance > 0x1F {
            return Err(NameError::FunctionInstanceOutOfRange);
        }
        if self.vehicle_system > 0x7F {
            return Err(NameError::VehicleSystemOutOfRange);
        }
        if self.vehicle_system_instance > 0x0F {
            return Err(NameError::VehicleSystemInstanceOutOfRange);
        }
        if self.industry_group > 0x07 {
            return Err(NameError::IndustryGroupOutOfRange);
        }
        Ok(())
    }
}

/// Invalid NAME Management control mode or field value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum NameManagementError {
    #[error("NAME Management control mode must fit in 4 bits")]
    InvalidControlMode,
    #[error(transparent)]
    InvalidNameField(#[from] NameError),
}

/// NAME Management message payload (PGN 37632).
///
/// This is an eight-byte destination-specific message. The addressing and
/// interpretation of a mode's fields are left to the caller; all control modes
/// and all bit patterns are preserved when decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct NameManagement {
    data: [u8; 8],
}

impl NameManagement {
    /// PGN 37632 (0x009300).
    pub const PGN: Pgn = Pgn::NameManagement;

    /// Encode a NAME Management message, validating its control mode and NAME
    /// field widths. Reserved bits are transmitted as zero.
    pub fn new(
        mode: NameManagementMode,
        checksum_or_error_code: u8,
        qualifiers: NameQualifiers,
        fields: NameManagementFields,
    ) -> Result<Self, NameManagementError> {
        let mode = mode.as_raw();
        if mode > 0x0F {
            return Err(NameManagementError::InvalidControlMode);
        }
        fields.validate()?;

        let manufacturer = fields.manufacturer_code;
        let data = [
            checksum_or_error_code,
            qualifiers.to_byte(),
            (mode & 0x0F) | (((manufacturer as u8) & 0x07) << 5),
            (manufacturer >> 3) as u8,
            (fields.ecu_instance & 0x07) | ((fields.function_instance & 0x1F) << 3),
            fields.function,
            (fields.vehicle_system & 0x7F) << 1,
            fields.vehicle_system_instance
                | ((fields.industry_group & 0x07) << 4)
                | ((fields.arbitrary_address_capable as u8) << 7),
        ];
        Ok(Self { data })
    }

    /// Decode an exact eight-byte NAME Management payload without rejecting
    /// reserved modes or reserved-bit values.
    pub const fn from_bytes(data: [u8; 8]) -> Self {
        Self { data }
    }

    pub const fn to_bytes(self) -> [u8; 8] {
        self.data
    }

    pub const fn mode(self) -> NameManagementMode {
        NameManagementMode::from_raw(self.data[2] & 0x0F)
    }

    pub const fn checksum_or_error_code(self) -> u8 {
        self.data[0]
    }

    pub const fn qualifiers(self) -> NameQualifiers {
        NameQualifiers::from_byte(self.data[1])
    }

    pub const fn fields(self) -> NameManagementFields {
        let manufacturer_code = ((self.data[2] >> 5) & 0x07) as u16 | ((self.data[3] as u16) << 3);
        NameManagementFields {
            manufacturer_code,
            ecu_instance: self.data[4] & 0x07,
            function_instance: (self.data[4] >> 3) & 0x1F,
            function: self.data[5],
            vehicle_system: (self.data[6] >> 1) & 0x7F,
            vehicle_system_instance: self.data[7] & 0x0F,
            industry_group: (self.data[7] >> 4) & 0x07,
            arbitrary_address_capable: self.data[7] & 0x80 != 0,
        }
    }
}

impl From<NameManagement> for [u8; 8] {
    fn from(value: NameManagement) -> Self {
        value.to_bytes()
    }
}

impl From<&NameManagement> for [u8; 8] {
    fn from(value: &NameManagement) -> Self {
        value.to_bytes()
    }
}

impl TryFrom<&[u8]> for NameManagement {
    type Error = &'static str;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        let data: [u8; 8] = value
            .try_into()
            .map_err(|_| "NAME Management payload must be 8 bytes")?;
        Ok(Self::from_bytes(data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_name() -> Name {
        Name::from_raw(0xB208_8019_03A2_990E)
    }

    #[test]
    fn address_claim_roundtrip_uses_little_endian_name() {
        let claim = AddressClaim::new(example_name());
        let bytes: [u8; 8] = claim.into();
        assert_eq!(bytes, [0x0E, 0x99, 0xA2, 0x03, 0x19, 0x80, 0x08, 0xB2]);
        assert_eq!(AddressClaim::try_from(bytes.as_slice()).unwrap(), claim);
        assert!(AddressClaim::cannot_claim(NULL_ADDRESS));
        assert!(!AddressClaim::cannot_claim(0x80));
    }

    #[test]
    fn request_address_claim_has_requested_pgn_little_endian() {
        let request = RequestAddressClaim;
        let bytes: [u8; 3] = request.into();
        assert_eq!(bytes, [0x00, 0xEE, 0x00]);
        assert_eq!(
            RequestAddressClaim::try_from(bytes.as_slice()).unwrap(),
            request
        );
        assert!(RequestAddressClaim::try_from([0x01, 0xEE, 0x00].as_slice()).is_err());
    }

    #[test]
    fn commanded_address_is_nine_byte_name_and_address() {
        let commanded = CommandedAddress::new(example_name(), 0x80).unwrap();
        let bytes: [u8; 9] = commanded.into();
        assert_eq!(
            bytes,
            [0x0E, 0x99, 0xA2, 0x03, 0x19, 0x80, 0x08, 0xB2, 0x80]
        );
        assert_eq!(
            CommandedAddress::try_from(bytes.as_slice()).unwrap(),
            commanded
        );
        assert_eq!(
            CommandedAddress::new(example_name(), NULL_ADDRESS),
            Err(CommandedAddressError::InvalidSourceAddress)
        );
    }

    #[test]
    fn name_management_fields_and_qualifiers_roundtrip() {
        let fields = NameManagementFields {
            manufacturer_code: 0x05AB,
            ecu_instance: 5,
            function_instance: 17,
            function: 0xD2,
            vehicle_system: 0x53,
            vehicle_system_instance: 9,
            industry_group: 6,
            arbitrary_address_capable: true,
        };
        let qualifiers = NameQualifiers {
            manufacturer_code: false,
            ecu_instance: true,
            function_instance: false,
            function: true,
            vehicle_system: false,
            vehicle_system_instance: true,
            industry_group: false,
            arbitrary_address_capable: true,
        };
        let message =
            NameManagement::new(NameManagementMode::SetPendingName, 0xA5, qualifiers, fields)
                .unwrap();
        let bytes: [u8; 8] = message.into();
        assert_eq!(bytes[0], 0xA5);
        assert_eq!(bytes[1], 0b1010_1010);
        assert_eq!(bytes[2], 0x60);
        assert_eq!(bytes[3], 0xB5);
        assert_eq!(bytes[4], 5 | (17 << 3));
        assert_eq!(bytes[5], 0xD2);
        assert_eq!(bytes[6], 0x53 << 1);
        assert_eq!(bytes[7], 9 | (6 << 4) | 0x80);
        let decoded = NameManagement::try_from(bytes.as_slice()).unwrap();
        assert_eq!(decoded.mode(), NameManagementMode::SetPendingName);
        assert_eq!(decoded.checksum_or_error_code(), 0xA5);
        assert_eq!(decoded.qualifiers(), qualifiers);
        assert_eq!(decoded.fields(), fields);
    }

    #[test]
    fn name_management_preserves_reserved_and_unknown_mode_bits() {
        let data = [0xFF, 0xFF, 0x1F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
        let message = NameManagement::from_bytes(data);
        assert_eq!(message.mode(), NameManagementMode::Reserved(15));
        assert_eq!(message.to_bytes(), data);
    }
}
