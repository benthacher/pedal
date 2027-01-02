#![no_std]
#![no_main]

use core::mem::MaybeUninit;
use embassy_executor::Spawner;
use panic_rtt_target as _;
use rtt_target::{rprintln, rtt_init_print};

#[unsafe(link_section = ".sram3.embassy_shared_data")]
static SHARED_DATA: MaybeUninit<embassy_stm32::SharedData> = MaybeUninit::uninit();

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    rtt_init_print!();

    // m4 core is the primary core, m7 is the DSP monkey
    // wait for m4 to come up and release us to start doing DSP things
    let _p = embassy_stm32::init_secondary(&SHARED_DATA);

    rprintln!("m7 init complete");
}
