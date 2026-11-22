use saelient::Id;
use saelient::name::{Name, NameFields};
use saelient::network_management::{AddressClaim, GLOBAL_ADDRESS};

fn main() {
    let name = match Name::new(NameFields {
        identity_number: 170_254,
        manufacturer_code: 29,
        ecu_instance: 1,
        function_instance: 3,
        function: 128,
        vehicle_system: 4,
        vehicle_system_instance: 2,
        industry_group: 3,
        arbitrary_address_capable: true,
    }) {
        Ok(name) => name,
        Err(error) => {
            eprintln!("Invalid NAME configuration: {error}");
            return;
        }
    };

    // NAME's numeric value is also its address-arbitration priority: lower wins.
    println!("NAME: 0x{:016X}", name.as_raw());
    println!("Address arbitration priority value: {}", name.as_raw());

    // The transport/device layer supplies source and destination addressing.
    // This example builds the extended identifier and the 8-byte claim payload.
    let Some(id) = Id::builder()
        .priority(6)
        .pgn(AddressClaim::PGN)
        .da(GLOBAL_ADDRESS)
        .sa(0x80)
        .build()
    else {
        eprintln!("Could not build Address Claimed identifier");
        return;
    };
    let payload: [u8; 8] = AddressClaim::new(name).into();

    println!("Address Claimed CAN ID: 0x{:08X}", id.as_raw());
    println!("Address Claimed data: {:02X?}", payload);

    // Decode the NAME bytes when an Address Claimed payload is received.
    match AddressClaim::try_from(payload.as_slice()) {
        Ok(claim) => println!("Claimed NAME: 0x{:016X}", claim.name().as_raw()),
        Err(error) => eprintln!("Invalid Address Claimed payload: {error}"),
    }
}
