#![no_main]
#![no_std]

mod ringbuffer;

#[rtic::app(device = esp32c3, dispatchers=[FROM_CPU_INTR0, FROM_CPU_INTR1])]
mod app {
    use crate::ringbuffer::RingBuffer;
    use esp_backtrace as _;
    use esp_hal::gpio::{AnyPin, Event, Input, Io, Level, Output, Pull};
    use esp_println::println;
    use rtic_monotonics::esp32c3::prelude::*;

    esp32c3_systimer_monotonic!(Mono);
    type Instant = <Mono as Monotonic>::Instant;
    type Duration = <Mono as Monotonic>::Duration;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        button: Input<'static, AnyPin>,
        led: Output<'static, AnyPin>,
        last_button_press: Option<Instant>,
        intervals: RingBuffer<Duration, 5>,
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
            Shared {},
            Local {
                button,
                led,
                last_button_press: None,
                intervals: RingBuffer::<Duration, 5>::new(),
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

    #[task(local=[led], priority = 2)]
    async fn blinker(cx: blinker::Context) {
        loop {
            Mono::delay(500.millis()).await;
            cx.local.led.toggle();
        }
    }

    #[task(binds=GPIO, local=[button, last_button_press, intervals], priority = 3)]
    fn gpio_handler(cx: gpio_handler::Context) {
        cx.local.button.clear_interrupt();

        let now = Mono::now();
        if let Some(last) = *cx.local.last_button_press {
            let diff = now - last;
            cx.local.intervals.add(diff);
        }

        *cx.local.last_button_press = Some(now);
    }
}
