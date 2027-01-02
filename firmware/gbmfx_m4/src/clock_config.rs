///! Various clock configs used depending on power profiles
use embassy_stm32::rcc::*;
use embassy_stm32::time::Hertz;

/// Only enable USB stuff
pub fn low_power() -> embassy_stm32::Config {
    let mut config = embassy_stm32::Config::default();
    config.rcc.hse = Some(Hse {
        freq: Hertz::mhz(25),
        mode: HseMode::Bypass,
    });
    config.rcc.pll1 = Some(Pll {
        source: PllSource::Hse,   // 25MHz
        prediv: PllPreDiv::Div25, // 1MHz
        mul: PllMul::Mul200,      // 200MHz
        divp: Some(PllDiv::Div1), // 200MHz
        divq: None,
        divr: None,
        fracn: None,
    });
    config.rcc.sys = Sysclk::Pll1P; // 200 Mhz
    config.rcc.d1c_pre = AHBPrescaler::Div1; // 200 Mhz
    config.rcc.ahb_pre = AHBPrescaler::Div2; // 100 Mhz (M4 frequency)
    config.rcc.apb1_pre = APBPrescaler::Div1; // 100 Mhz
    config.rcc.apb2_pre = APBPrescaler::Div1; // 100 Mhz
    config.rcc.apb3_pre = APBPrescaler::Div1; // 100 Mhz
    config.rcc.apb4_pre = APBPrescaler::Div1; // 100 Mhz

    // configure pll3 for usb
    config.rcc.pll3 = Some(Pll {
        source: PllSource::Hse,   // 25MHz
        prediv: PllPreDiv::Div25, // 1MHz
        mul: PllMul::Mul192,      // 192MHz
        divp: None,
        divq: Some(PllDiv::Div4), // 48MHz
        divr: None,
        fracn: None,
    });
    config.rcc.mux.usbsel = mux::Usbsel::Pll3Q;

    config.rcc.voltage_scale = VoltageScale::Scale3; // lowest voltage scale, lowest power
    config.rcc.supply_config = SupplyConfig::SMPSLDO(SMPSSupplyVoltage::V1_8);
    config
}

/// Full clock rate, everything maxed out
pub fn high_power() -> embassy_stm32::Config {
    let mut config = embassy_stm32::Config::default();
    config.rcc.hse = Some(Hse {
        freq: Hertz::mhz(25),
        mode: HseMode::Bypass,
    });
    config.rcc.pll1 = Some(Pll {
        source: PllSource::Hse,    // 25 MHz
        prediv: PllPreDiv::Div25,  // 1 MHz
        mul: PllMul::Mul480,       // 480 MHz
        divp: Some(PllDiv::Div1),  // 480 MHz
        divq: Some(PllDiv::Div10), // 48 MHz
        divr: None,
        fracn: None,
    });
    config.rcc.sys = Sysclk::Pll1P; // 480 Mhz
    config.rcc.d1c_pre = AHBPrescaler::Div1; // 480 Mhz
    config.rcc.ahb_pre = AHBPrescaler::Div2; // 240 Mhz (M4 frequency)
    config.rcc.apb1_pre = APBPrescaler::Div2; // 120 Mhz
    config.rcc.apb2_pre = APBPrescaler::Div2; // 120 Mhz
    config.rcc.apb3_pre = APBPrescaler::Div2; // 120 Mhz
    config.rcc.apb4_pre = APBPrescaler::Div2; // 120 Mhz
    config.rcc.mux.usbsel = mux::Usbsel::Pll1Q;

    config.rcc.pll2 = Some(Pll {
        source: PllSource::Hse,   // 25 MHz
        prediv: PllPreDiv::Div25, // 1 MHz
        mul: PllMul::Mul250,      // 250 MHz
        divp: Some(PllDiv::Div2), // 125 MHz
        divq: Some(PllDiv::Div2), // 125 MHz
        divr: Some(PllDiv::Div2), // 125 MHz
        fracn: None,
    });
    config.rcc.mux.usart234578sel = mux::Usart234578sel::Pll2Q; // 125 MHz
    config.rcc.mux.spi123sel = mux::Saisel::Pll2P; // 125 MHz
    config.rcc.mux.lptim1sel = mux::Lptimsel::Pll2P; // 125 MHz

    // configure pll3 to get close to audio sample rate (48000)
    config.rcc.pll3 = Some(Pll {
        source: PllSource::Hse,   // 25 MHz
        prediv: PllPreDiv::Div24, // 1.04167 MHz
        mul: PllMul::Mul188,      // 195.83 MHz
        divp: Some(PllDiv::Div4), // 48.9583335 MHz
        divq: None,
        divr: None,
        fracn: Some(6093), // 49.152 MHz (divides nicely to 48 kHz for audio)
    });
    config.rcc.mux.i2c1235sel = mux::I2c1235sel::Pclk1; // 120 MHz
    config.rcc.mux.adcsel = mux::Adcsel::Per; // 64 MHz
    config.rcc.mux.fmcsel = mux::Fmcsel::Hclk3; // 240 MHz

    config.rcc.voltage_scale = VoltageScale::Scale0; // allows the M7 to hit 480MHz
    config.rcc.supply_config = SupplyConfig::SMPSLDO(SMPSSupplyVoltage::V1_8);
    config
}
