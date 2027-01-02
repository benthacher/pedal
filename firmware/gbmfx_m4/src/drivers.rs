use crate::codec::{AddrPinSetting, Codec};
use embassy_stm32::Peripherals;
use embassy_stm32::bind_interrupts;
use embassy_stm32::{dma, gpio, i2c, peripherals, time};

pub struct Drivers {
    pub codec: Codec,
}

pub async fn init(p: Peripherals) -> Drivers {
    bind_interrupts!(struct Irqs {
        I2C2_EV => i2c::EventInterruptHandler<peripherals::I2C2>;
        I2C2_ER => i2c::ErrorInterruptHandler<peripherals::I2C2>;
        DMA1_STREAM0 => dma::InterruptHandler<peripherals::DMA1_CH0>;
        DMA1_STREAM1 => dma::InterruptHandler<peripherals::DMA1_CH1>;
    });

    let mut codec_i2c_config = i2c::Config::default();
    codec_i2c_config.frequency = time::Hertz::hz(100);
    codec_i2c_config.gpio_speed = gpio::Speed::High;

    let codec_i2c = i2c::I2c::new(
        p.I2C2,
        p.PF1,
        p.PH5,
        p.DMA1_CH0,
        p.DMA1_CH1,
        Irqs,
        codec_i2c_config,
    );

    let mut codec = Codec::new(codec_i2c, AddrPinSetting::ShortToGnd);

    codec.init().await.unwrap();

    Drivers { codec }
}
