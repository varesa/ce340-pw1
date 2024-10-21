#![no_main]
#![no_std]

mod ringbuffer;

#[rtic::app(device = esp32c3, dispatchers=[FROM_CPU_INTR0, FROM_CPU_INTR1])]
mod app {
    use crate::ringbuffer::UnorderedRingBuffer;
    use esp_backtrace as _;
    use esp_hal::gpio::{AnyPin, Event, Input, Io, Level, Output, Pull};
    use esp_println::println;
    use rtic_monotonics::esp32c3::prelude::*;

    esp32c3_systimer_monotonic!(Mono);
    type Instant = <Mono as Monotonic>::Instant;
    type Duration = <Mono as Monotonic>::Duration;

    #[shared]
    struct Shared {
        average_interval: Option<u64>,
    }

    #[local]
    struct Local {
        button: Input<'static, AnyPin>,
        led: Output<'static, AnyPin>,
        last_button_press: Option<Instant>,
        intervals: UnorderedRingBuffer<Duration, 5>,
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        println!("init");
        let peripherals = esp_hal::init(esp_hal::Config::default());
        let io = Io::new_no_bind_interrupt(peripherals.GPIO, peripherals.IO_MUX);

        let mut button = Input::new(io.pins.gpio9, Pull::Up);
        button.listen(Event::FallingEdge);

        let led = Output::new(io.pins.gpio7, Level::Low);

        let timer = cx.device.SYSTIMER;
        Mono::start(timer);

        blinker::spawn().unwrap();

        (
            Shared {
                average_interval: None,
            },
            Local {
                button,
                led,
                last_button_press: None,
                intervals: UnorderedRingBuffer::<Duration, 5>::new(),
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

    #[task(local=[led], shared=[average_interval], priority = 2)]
    async fn blinker(mut cx: blinker::Context) {
        loop {
            let interval = cx.shared.average_interval.lock(|interval| *interval);
            if let Some(interval) = interval {
                Mono::delay(Duration::from_ticks(interval)).await;
            } else {
                Mono::delay(500.millis()).await;
            };
            cx.local.led.toggle();
        }
    }

    #[task(binds=GPIO, local=[button, last_button_press, intervals], shared=[average_interval], priority = 3)]
    fn gpio_handler(mut cx: gpio_handler::Context) {
        cx.local.button.clear_interrupt();

        println!("button");

        let now = Mono::now();
        if let Some(last) = *cx.local.last_button_press {
            let diff = now - last;
            cx.local.intervals.add(diff);

            let mut sum = 0;
            let mut count = 0;

            for duration in cx.local.intervals.iter() {
                sum += duration.ticks();
                count += 1;
            }

            let avg = sum / count;
            cx.shared.average_interval.lock(|interval| {
                *interval = Some(avg);
            });
        }

        *cx.local.last_button_press = Some(now);
    }
}
