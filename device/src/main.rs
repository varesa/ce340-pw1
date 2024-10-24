#![no_main]
#![no_std]

#[rtic::app(device = esp32c3, dispatchers=[FROM_CPU_INTR0, FROM_CPU_INTR1])]
mod app {
    use core::arch::asm;
    use esp_backtrace as _;
    use esp_hal::gpio::{AnyPin, Event, Input, Io, Level, Output, Pull};
    use esp_hal::rtc_cntl::sleep::TimerWakeupSource;
    use esp_hal::rtc_cntl::Rtc;
    use esp_println::println;
    use rtic::Mutex;
    use rtic_monotonics::esp32c3::prelude::*;
    use rtic_monotonics::rtic_time::embedded_hal::digital::InputPin;
    use shared::RollingAverage;

    esp32c3_systimer_monotonic!(Mono);
    type Instant = <Mono as Monotonic>::Instant;
    type Duration = <Mono as Monotonic>::Duration;

    #[shared]
    struct Shared {
        average_interval: Option<u64>,
        average_duration: Option<u64>,
    }

    #[local]
    struct Local {
        button: Input<'static, AnyPin>,
        led: Output<'static, AnyPin>,
        last_button_press: Option<Instant>,
        tempo_matcher: RollingAverage<10>,
        length_matcher: RollingAverage<10>,
        rtc: Rtc<'static>,
        sleep_timer: TimerWakeupSource,
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        println!("init");
        let peripherals = esp_hal::init(esp_hal::Config::default());
        let io = Io::new_no_bind_interrupt(peripherals.GPIO, peripherals.IO_MUX);
        let mut rtc = Rtc::new(peripherals.LPWR);

        let mut button = Input::new(io.pins.gpio9, Pull::Up);
        button.listen(Event::AnyEdge);

        let sleep_timer = TimerWakeupSource::new(core::time::Duration::from_millis(1));

        let led = Output::new(io.pins.gpio7, Level::Low);

        let timer = cx.device.SYSTIMER;
        Mono::start(timer);

        blinker::spawn().unwrap();

        (
            Shared {
                average_interval: None,
                average_duration: None,
            },
            Local {
                button,
                led,
                last_button_press: None,
                tempo_matcher: RollingAverage::new(),
                length_matcher: RollingAverage::new(),
                sleep_timer,
                rtc,
            },
        )
    }

    #[idle(local=[sleep_timer, rtc])]
    fn idle(cx: idle::Context) -> ! {
        //println!("idle");
        loop {
            //println!("Sleeping");
            unsafe { asm!("wfi") };
            //println!("waking");
        }
    }

    #[task(local=[led], shared=[average_interval, average_duration], priority = 2)]
    async fn blinker(mut cx: blinker::Context) {
        let mut last_interval = None;
        let mut next_on = None;
        let mut next_off = None;

        loop {
            let now = Mono::now();

            let interval = cx.shared.average_interval.lock(|interval| *interval);
            let duration = cx.shared.average_duration.lock(|duration| *duration);

            if interval != last_interval {
                next_on = Some(now);
                next_off = Some(
                    now + duration
                        .map(Duration::from_ticks)
                        .unwrap_or(Duration::millis(50)),
                );
            }
            last_interval = interval;

            if let Some(next_on_tmp) = next_on {
                if now > next_on_tmp {
                    cx.local.led.set_high();
                    next_on = Some(
                        next_on_tmp
                            + interval
                                .map(Duration::from_ticks)
                                .unwrap_or(Duration::millis(50)),
                    );
                    next_off = Some(
                        next_on_tmp
                            + duration
                                .map(Duration::from_ticks)
                                .unwrap_or(Duration::millis(50)),
                    );
                }
            }

            if let Some(next_off_tmp) = next_off {
                if now > next_off_tmp {
                    cx.local.led.set_low();
                }
            }
        }
    }

    #[task(binds=GPIO, local=[button, last_button_press, tempo_matcher, length_matcher], shared=[average_interval, average_duration], priority = 3)]
    fn gpio_handler(mut cx: gpio_handler::Context) {
        cx.local.button.clear_interrupt();
        println!("button");

        let now = Mono::now();
        let is_button_down = cx.local.button.is_low().expect("infallible");

        if is_button_down {
            if let Some(last_button_down) = *cx.local.last_button_press {
                let diff = now - last_button_down;

                cx.local.tempo_matcher.insert_new(diff.ticks());
                if let Some(avg) = cx.local.tempo_matcher.average() {
                    cx.shared.average_interval.lock(|interval| {
                        *interval = Some(avg);
                        println!("updated interval: {:?}", interval);
                    });
                }
            }

            *cx.local.last_button_press = Some(now);
        } else if let Some(last_button_down) = *cx.local.last_button_press {
            // button up, with a known down press time
            let diff = now - last_button_down;

            cx.local.length_matcher.insert_new(diff.ticks());
            if let Some(avg) = cx.local.length_matcher.average() {
                cx.shared.average_duration.lock(|duration| {
                    *duration = Some(avg);
                    println!("updated duration: {:?}", duration);
                });
            }
        }
    }
}
