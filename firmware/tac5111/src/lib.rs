#![no_std]

// exposes i2c based interface implementation
pub mod i2c;

device_driver::compile!(
    manifest: "tac5111.ddsl",
);
