#![cfg_attr(not(test), no_std)]
#![feature(impl_trait_in_assoc_type)]
#![no_main]

use defmt::{info, unwrap};
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_nrf::gpio::{Level, Output, OutputDrive};
use embassy_nrf::interrupt::Priority;
use embassy_nrf::peripherals::RNG;
use embassy_nrf::{bind_interrupts, peripherals, rng};
use embassy_time::{Duration, Timer};
use nrf_sdc::{self as sdc, mpsl};
#[cfg(feature = "panic-probe")]
use panic_probe as _;
use static_cell::StaticCell;

mod ble;

bind_interrupts!(struct Irqs {
    RNG => rng::InterruptHandler<RNG>;
    EGU0_SWI0 => mpsl::LowPrioInterruptHandler;
    CLOCK_POWER => mpsl::ClockInterruptHandler;
    RADIO => mpsl::HighPrioInterruptHandler;
    TIMER0 => mpsl::HighPrioInterruptHandler;
    RTC0 => mpsl::HighPrioInterruptHandler;
});

#[cfg(not(feature = "panic-probe"))]
#[inline(never)]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    cortex_m::peripheral::SCB::sys_reset();
}

#[embassy_executor::task]
async fn mpsl_task(mpsl: &'static mpsl::MultiprotocolServiceLayer<'static>) -> ! {
    mpsl.run().await
}

#[embassy_executor::task]
async fn blinky_task(led1: peripherals::P0_13, led2: peripherals::P0_14) {
    let mut led1 = Output::new(led1, Level::Low, OutputDrive::Standard);
    let mut led2 = Output::new(led2, Level::Low, OutputDrive::Standard);

    info!("Starting LED blinky task");

    loop {
        led1.set_high();
        led2.set_low();
        Timer::after(Duration::from_millis(500)).await;

        led1.set_low();
        led2.set_high();
        Timer::after(Duration::from_millis(500)).await;
    }
}

fn build_sdc<'d, const N: usize>(
    p: sdc::Peripherals<'d>,
    rng: &'d mut rng::Rng<'d, RNG>,
    mpsl: &'d mpsl::MultiprotocolServiceLayer,
    mem: &'d mut sdc::Mem<N>,
) -> Result<sdc::SoftdeviceController<'d>, sdc::Error> {
    sdc::Builder::new()?
        .support_adv()?
        .support_peripheral()?
        .peripheral_count(1)?
        .buffer_cfg(
            ble::L2CAP_MTU as u8,
            ble::L2CAP_MTU as u8,
            ble::L2CAP_TXQ,
            ble::L2CAP_RXQ,
        )?
        .build(p, rng, mpsl, mem)
}

#[embassy_executor::main]
async fn main(s: Spawner) {
    let mut config = embassy_nrf::config::Config::default();
    config.gpiote_interrupt_priority = Priority::P2;
    config.time_interrupt_priority = Priority::P2;
    let p = embassy_nrf::init(config);

    info!("nRF52840 Embassy app starting...");

    let mpsl_p = mpsl::Peripherals::new(p.RTC0, p.TIMER0, p.TEMP, p.PPI_CH19, p.PPI_CH30, p.PPI_CH31);
    let lfclk_cfg = mpsl::raw::mpsl_clock_lfclk_cfg_t {
        source: mpsl::raw::MPSL_CLOCK_LF_SRC_RC as u8,
        rc_ctiv: mpsl::raw::MPSL_RECOMMENDED_RC_CTIV as u8,
        rc_temp_ctiv: mpsl::raw::MPSL_RECOMMENDED_RC_TEMP_CTIV as u8,
        accuracy_ppm: mpsl::raw::MPSL_DEFAULT_CLOCK_ACCURACY_PPM as u16,
        skip_wait_lfclk_started: mpsl::raw::MPSL_DEFAULT_SKIP_WAIT_LFCLK_STARTED != 0,
    };

    static MPSL: StaticCell<mpsl::MultiprotocolServiceLayer> = StaticCell::new();
    static SESSION_MEM: StaticCell<mpsl::SessionMem<1>> = StaticCell::new();
    let mpsl = MPSL.init(unwrap!(mpsl::MultiprotocolServiceLayer::with_timeslots(
        mpsl_p,
        Irqs,
        lfclk_cfg,
        SESSION_MEM.init(mpsl::SessionMem::new())
    )));
    s.must_spawn(mpsl_task(&*mpsl));

    info!("MPSL initialized");

    let sdc_p = sdc::Peripherals::new(
        p.PPI_CH17, p.PPI_CH18, p.PPI_CH20, p.PPI_CH21, p.PPI_CH22, p.PPI_CH23, p.PPI_CH24, p.PPI_CH25, p.PPI_CH26,
        p.PPI_CH27, p.PPI_CH28, p.PPI_CH29,
    );

    let rng = rng::Rng::new(p.RNG, Irqs);

    static SDC_MEM: StaticCell<sdc::Mem<4096>> = StaticCell::new();
    let sdc_mem = SDC_MEM.init(sdc::Mem::new());

    static RNG: StaticCell<rng::Rng<'static, RNG>> = StaticCell::new();
    let rng = RNG.init(rng);

    let sdc = unwrap!(build_sdc(sdc_p, rng, mpsl, sdc_mem));

    info!("SoftDevice Controller initialized");

    s.must_spawn(blinky_task(p.P0_13, p.P0_14));
    ble::start(s, sdc);

    info!("All tasks spawned, entering main loop");
}
