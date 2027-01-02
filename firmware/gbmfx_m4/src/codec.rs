use embassy_stm32::i2c::{Error, I2c, mode::Master};
use embassy_stm32::mode::Async;

use tac5111::Tac5111;
pub use tac5111::i2c::AddrPinSetting;
use tac5111::i2c::Interface;

pub struct Codec {
    inner: Tac5111<Interface<I2c<'static, Async, Master>>>,
}

impl Codec {
    pub fn new(i2c: I2c<'static, Async, Master>, addr_pin: AddrPinSetting) -> Self {
        Self {
            inner: Tac5111::new(Interface::new(i2c, addr_pin)),
        }
    }

    pub async fn init(&mut self) -> Result<(), Error> {
        self.inner
            .sw_reset()
            .write_async(|w| w.set_sw_reset(true))
            .await
    }
}
