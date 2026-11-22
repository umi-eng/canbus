//! Controller Application NAME (J1939-81, SPN 2848).

/// Values used to compose a 64-bit NAME.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct NameFields {
    /// Manufacturer-assigned identity number (21 bits).
    pub identity_number: u32,
    /// SAE-assigned manufacturer code (11 bits).
    pub manufacturer_code: u16,
    /// ECU instance (3 bits).
    pub ecu_instance: u8,
    /// Function instance (5 bits).
    pub function_instance: u8,
    /// Function (8 bits; 255 means not available).
    pub function: u8,
    /// Vehicle system (7 bits; 127 means not available).
    pub vehicle_system: u8,
    /// Vehicle system instance (4 bits).
    pub vehicle_system_instance: u8,
    /// Industry group (3 bits).
    pub industry_group: u8,
    /// Whether this Controller Application can select an arbitrary address.
    pub arbitrary_address_capable: bool,
}

/// Invalid value supplied for a NAME field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum NameError {
    #[error("identity number exceeds 21 bits")]
    IdentityNumberOutOfRange,
    #[error("manufacturer code exceeds 11 bits")]
    ManufacturerCodeOutOfRange,
    #[error("ECU instance exceeds 3 bits")]
    EcuInstanceOutOfRange,
    #[error("function instance exceeds 5 bits")]
    FunctionInstanceOutOfRange,
    #[error("vehicle system exceeds 7 bits")]
    VehicleSystemOutOfRange,
    #[error("vehicle system instance exceeds 4 bits")]
    VehicleSystemInstanceOutOfRange,
    #[error("industry group exceeds 3 bits")]
    IndustryGroupOutOfRange,
}

/// A J1939 64-bit NAME.
///
/// Its numeric value determines address-claim priority: the lower value wins.
/// NAME bytes on the bus are little-endian. The reserved bit is always cleared
/// when constructing a NAME from fields; [`Name::from_raw`] preserves all bits
/// when decoding received data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Name(u64);

impl Name {
    /// Compose a NAME, checking that each field fits its assigned bit width.
    pub fn new(fields: NameFields) -> Result<Self, NameError> {
        if fields.identity_number > 0x1F_FFFF {
            return Err(NameError::IdentityNumberOutOfRange);
        }
        if fields.manufacturer_code > 0x07FF {
            return Err(NameError::ManufacturerCodeOutOfRange);
        }
        if fields.ecu_instance > 0x07 {
            return Err(NameError::EcuInstanceOutOfRange);
        }
        if fields.function_instance > 0x1F {
            return Err(NameError::FunctionInstanceOutOfRange);
        }
        if fields.vehicle_system > 0x7F {
            return Err(NameError::VehicleSystemOutOfRange);
        }
        if fields.vehicle_system_instance > 0x0F {
            return Err(NameError::VehicleSystemInstanceOutOfRange);
        }
        if fields.industry_group > 0x07 {
            return Err(NameError::IndustryGroupOutOfRange);
        }

        let raw = u64::from(fields.identity_number)
            | (u64::from(fields.manufacturer_code) << 21)
            | (u64::from(fields.ecu_instance) << 32)
            | (u64::from(fields.function_instance) << 35)
            | (u64::from(fields.function) << 40)
            | (u64::from(fields.vehicle_system) << 49)
            | (u64::from(fields.vehicle_system_instance) << 56)
            | (u64::from(fields.industry_group) << 60)
            | ((if fields.arbitrary_address_capable {
                1_u64
            } else {
                0
            }) << 63);

        Ok(Self(raw))
    }

    /// Construct from the numeric 64-bit NAME value.
    ///
    /// This preserves the reserved bit as received. Applications constructing
    /// a NAME for transmission should use [`Name::new`], which clears it.
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// Construct from the eight NAME bytes in J1939 little-endian order.
    pub const fn from_le_bytes(bytes: [u8; 8]) -> Self {
        Self(u64::from_le_bytes(bytes))
    }

    /// The numeric NAME value used for arbitration.
    pub const fn as_raw(self) -> u64 {
        self.0
    }

    /// Encode this NAME in J1939 little-endian byte order.
    pub const fn to_le_bytes(self) -> [u8; 8] {
        self.0.to_le_bytes()
    }

    /// Return the fields in this NAME. The reserved bit is intentionally not
    /// represented because it shall be zero in a transmitted NAME.
    pub const fn fields(self) -> NameFields {
        NameFields {
            identity_number: (self.0 & 0x1F_FFFF) as u32,
            manufacturer_code: ((self.0 >> 21) & 0x07FF) as u16,
            ecu_instance: ((self.0 >> 32) & 0x07) as u8,
            function_instance: ((self.0 >> 35) & 0x1F) as u8,
            function: ((self.0 >> 40) & 0xFF) as u8,
            vehicle_system: ((self.0 >> 49) & 0x7F) as u8,
            vehicle_system_instance: ((self.0 >> 56) & 0x0F) as u8,
            industry_group: ((self.0 >> 60) & 0x07) as u8,
            arbitrary_address_capable: ((self.0 >> 63) & 1) != 0,
        }
    }

    /// Whether this NAME declares the CA arbitrary-address-capable.
    pub const fn arbitrary_address_capable(self) -> bool {
        (self.0 >> 63) != 0
    }

    /// Whether the reserved NAME bit (bit 49 in SAE's one-based numbering) is
    /// set. It shall be clear in a valid transmitted NAME.
    pub const fn reserved_bit(self) -> bool {
        ((self.0 >> 48) & 1) != 0
    }

    /// The low byte of the arithmetic sum of the eight NAME bytes, used by
    /// NAME Management's Set Pending NAME command.
    pub const fn checksum(self) -> u8 {
        let bytes = self.to_le_bytes();
        bytes[0]
            .wrapping_add(bytes[1])
            .wrapping_add(bytes[2])
            .wrapping_add(bytes[3])
            .wrapping_add(bytes[4])
            .wrapping_add(bytes[5])
            .wrapping_add(bytes[6])
            .wrapping_add(bytes[7])
    }
}

impl TryFrom<&[u8]> for Name {
    type Error = &'static str;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        let bytes: [u8; 8] = value.try_into().map_err(|_| "NAME must be 8 bytes")?;
        Ok(Self::from_le_bytes(bytes))
    }
}

impl From<Name> for [u8; 8] {
    fn from(value: Name) -> Self {
        value.to_le_bytes()
    }
}

impl From<Name> for u64 {
    fn from(value: Name) -> Self {
        value.as_raw()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn j1939_81_example_name_roundtrips() {
        let name = Name::new(NameFields {
            identity_number: 170_254,
            manufacturer_code: 29,
            ecu_instance: 1,
            function_instance: 3,
            function: 128,
            vehicle_system: 4,
            vehicle_system_instance: 2,
            industry_group: 3,
            arbitrary_address_capable: true,
        })
        .unwrap();

        assert_eq!(name.as_raw(), 0xB208_8019_03A2_990E);
        assert_eq!(
            name.to_le_bytes(),
            [0x0E, 0x99, 0xA2, 0x03, 0x19, 0x80, 0x08, 0xB2]
        );
        assert_eq!(Name::from_le_bytes(name.to_le_bytes()), name);
        assert_eq!(name.fields().identity_number, 170_254);
        assert_eq!(name.fields().manufacturer_code, 29);
        assert!(name.fields().arbitrary_address_capable);
        assert_eq!(name.checksum(), 0x9F);
    }

    #[test]
    fn reserved_bit_is_preserved_when_decoding() {
        let name = Name::from_raw(1 << 48);
        assert!(name.reserved_bit());
        assert!(!Name::new(name.fields()).unwrap().reserved_bit());
    }

    #[test]
    fn constructor_rejects_fields_that_do_not_fit() {
        let fields = NameFields {
            identity_number: 0x20_0000,
            manufacturer_code: 0,
            ecu_instance: 0,
            function_instance: 0,
            function: 0,
            vehicle_system: 0,
            vehicle_system_instance: 0,
            industry_group: 0,
            arbitrary_address_capable: false,
        };
        assert_eq!(Name::new(fields), Err(NameError::IdentityNumberOutOfRange));
    }
}
