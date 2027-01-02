///! AsyncRegisterInterface implementation to communicate with TAC5111 over I2C
use embedded_hal_async::i2c::{I2c, Operation};

// PAGE_CFG register address
// defined in rust since it's not used or defined in the ddsl file
const PAGE_CFG_ADDR: u8 = 0x00;

#[repr(u8)]
#[derive(Clone, Copy)]
pub enum AddrPinSetting {
    ShortToGnd = 0x50,
    PullDown4k7 = 0x51,
    PullUp22k = 0x52,
    PullUp4k7 = 0x53,
}

pub struct Interface<BUS> {
    pub bus: BUS,
    addr_pin_setting: AddrPinSetting,
    current_page: u8,
}

impl<BUS: I2c> Interface<BUS> {
    pub fn new(bus: BUS, addr_pin_setting: AddrPinSetting) -> Self {
        Self {
            addr_pin_setting,
            bus,
            current_page: 0,
        }
    }

    /// sets current register page to given page if it's not already set
    async fn set_page(&mut self, page: u8) -> Result<(), BUS::Error> {
        if self.current_page == page {
            return Ok(());
        }

        self.bus
            .write(self.addr_pin_setting as u8, &[PAGE_CFG_ADDR, page])
            .await?;

        self.current_page = page;
        Ok(())
    }
}

impl<BUS: I2c> device_driver::RegisterInterfaceBase for Interface<BUS> {
    type AddressType = u16;
    type Error = BUS::Error;
}

impl<BUS: I2c> device_driver::AsyncRegisterInterface for Interface<BUS> {
    async fn read_register(
        &mut self,
        address: Self::AddressType,
        data: &mut [u8],
        _metadata: &device_driver::FieldsetMetadata,
    ) -> Result<(), Self::Error> {
        let [page, address] = address.to_be_bytes();

        self.set_page(page).await?;

        self.bus
            .write_read(self.addr_pin_setting as u8, &[address], data)
            .await
    }

    async fn write_register(
        &mut self,
        address: Self::AddressType,
        data: &mut [u8],
        _metadata: &device_driver::FieldsetMetadata,
    ) -> Result<(), Self::Error> {
        let [page, address] = address.to_be_bytes();

        self.set_page(page).await?;

        self.bus
            .transaction(
                self.addr_pin_setting as u8,
                &mut [Operation::Write(&[address]), Operation::Write(&data)],
            )
            .await
    }
}
