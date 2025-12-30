#![deny(unsafe_code)]
#![no_main]
#![no_std]


// Print panic message to probe console
use panic_rtt_target as _;


use cortex_m_rt::entry;
use stm32f4xx_hal::{
    pac,
    prelude::*,
};

mod rtt_logger;

use log::{info, warn, error};

#[allow(clippy::empty_loop)]
#[entry]
fn main() -> ! {
    rtt_logger::init(log::LevelFilter::Debug);
    let dp = pac::Peripherals::take().unwrap();
    let cp = cortex_m::Peripherals::take().unwrap();
    let mut rcc = dp.RCC.constrain();
    let gpioe = dp.GPIOE.split(&mut rcc);
    let mut led1 = gpioe.pe0.into_push_pull_output();
    led1.set_high();
    let mut delay = cp.SYST.delay(&rcc.clocks);
    loop {
        led1.toggle();
        delay.delay_ms(500_u32);
        log::info!("LED toggled");
    }
}
