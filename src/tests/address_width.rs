//! Tests for automatic interface address width

use crate::file_formats::mdf;
use crate::utils;

fn interface_with_address(address: u128) -> mdf::Interface {
    let mut interface = mdf::Interface::new();
    let mut register = mdf::Register::new();
    register.address.value = Some(utils::VectorValue {
        value: address,
        radix: utils::RadixType::Decimal,
    });
    interface.registers.push(register);
    interface
}

#[test]
fn single_register_at_zero_still_needs_one_address_bit() {
    let interface = interface_with_address(0);
    assert_eq!(interface.get_address_width(), Some(1));
}

#[test]
fn highest_address_sets_the_bit_width() {
    assert_eq!(interface_with_address(1).get_address_width(), Some(1));
    assert_eq!(interface_with_address(2).get_address_width(), Some(2));
    assert_eq!(interface_with_address(3).get_address_width(), Some(2));
}
