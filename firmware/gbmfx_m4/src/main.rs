#![no_std]
#![no_main]

use core::mem::MaybeUninit;
use embassy_executor::Spawner;
use panic_rtt_target as _;
use rtt_target::{rprintln, rtt_init_print};

mod clock_config;
mod codec;
mod drivers;

#[unsafe(link_section = ".sram3.embassy_shared_data")]
static SHARED_DATA: MaybeUninit<embassy_stm32::SharedData> = MaybeUninit::uninit();

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    rtt_init_print!();

    // m4 core is the primary core, m7 is the DSP monkey
    let p = embassy_stm32::init_primary(clock_config::low_power(), &SHARED_DATA);

    // all drivers are initialized separately to keep boilerplate out of main
    let drivers::Drivers { codec } = drivers::init(p).await;
    let _ = codec;

    rprintln!("m4 init complete");
}
