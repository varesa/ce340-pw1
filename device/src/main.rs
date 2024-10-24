#![no_main]
#![no_std]

#[rtic::app(device = esp32c3, dispatchers=[FROM_CPU_INTR0, FROM_CPU_INTR1])]
mod app {
    use core::ops::Add;
    use esp_backtrace as _;
    use esp_hal::gpio::{AnyPin, Event, Input, Io, Level, Output, Pull};
    use esp_println::println;
    use rtic::Mutex;
    use rtic_monotonics::esp32c3::prelude::*;
    use rtic_monotonics::rtic_time::embedded_hal::digital::InputPin;
    use shared::MatchTicks;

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
        tempo_matcher: MatchTicks<10>,
        length_matcher: MatchTicks<10>,
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        println!("init");
        let peripherals = esp_hal::init(esp_hal::Config::default());
        let io = Io::new_no_bind_interrupt(peripherals.GPIO, peripherals.IO_MUX);

        let mut button = Input::new(io.pins.gpio9, Pull::Up);
        button.listen(Event::AnyEdge);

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
                tempo_matcher: MatchTicks::new(),
                length_matcher: MatchTicks::new(),
            },
        )
    }

    #[idle]
    fn idle(_: idle::Context) -> ! {
        println!("idle");

        // TODO: investigate if we can sleep instead
        #[allow(clippy::empty_loop)]
        loop {}
    }

    #[task(local=[led], shared=[average_interval, average_duration], priority = 2)]
    async fn blinker(mut cx: blinker::Context) {
        let mut last_interval = None;
        let mut next_off = None;
        let mut next_on = None;

        loop {
            let interval = cx.shared.average_interval.lock(|interval| *interval);
            let duration = cx.shared.average_duration.lock(|duration| *duration);

            let now = Mono::now();

            if let (Some(cur_next_off), Some(cur_next_on), Some(interval), Some(duration)) =
                (next_off, next_on, interval, duration)
            {
                if now > cur_next_on {
                    cx.local.led.set_high();
                    next_on = Some(cur_next_on + Duration::from_ticks(interval));
                    next_off = Some(now + Duration::from_ticks(duration));
                }
                if now > cur_next_off {
                    cx.local.led.set_low();
                }
            }
            if interval != last_interval {
                println!("updating");
                cx.local.led.set_high();
                next_on = Some(now + Duration::from_ticks(interval.unwrap()));
                next_off = Some(now + Duration::from_ticks(duration.unwrap_or(500)))
            }
            last_interval = interval;
            Mono::delay(1.millis()).await;
        }
    }

    #[task(binds=GPIO, local=[button, last_button_press, tempo_matcher, length_matcher], shared=[average_interval, average_duration], priority = 3)]
    fn gpio_handler(mut cx: gpio_handler::Context) {
        cx.local.button.clear_interrupt();
        println!("button");

        let now = Mono::now();

        let is_button_down = cx.local.button.is_low().expect("infallible");
        let last_time = *cx.local.last_button_press;

        match (is_button_down, last_time) {
            (true, None) => *cx.local.last_button_press = Some(now),
            (false, None) => {}
            (true, Some(last)) => {
                let diff = now - last;

                cx.local.tempo_matcher.insert_new(diff.ticks());
                let avg = cx
                    .local
                    .tempo_matcher
                    .average()
                    .expect("Not empty due to insert above");

                cx.shared.average_interval.lock(|interval| {
                    println!("updated interval: {:?}", interval);
                    *interval = Some(avg);
                });

                *cx.local.last_button_press = Some(now);
            }
            (false, Some(last)) => {
                let diff = now - last;

                cx.local.length_matcher.insert_new(diff.ticks());
                if let Some(avg) = cx.local.tempo_matcher.average() {
                    cx.shared.average_duration.lock(|duration| {
                        println!("updated duration: {:?}", duration);
                        *duration = Some(avg);
                    });
                }
            }
        }
    }
}
