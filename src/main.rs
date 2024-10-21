#![no_main]
#![no_std]
#[rtic::app(device = esp32c3, dispatchers=[FROM_CPU_INTR0, FROM_CPU_INTR1])]
mod app {
    use esp_backtrace as _;
    use esp_hal::gpio::{AnyPin, Event, Input, Io, Pull};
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
        last_button_press: Option<Instant>,
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        println!("init");
        let peripherals = esp_hal::init(esp_hal::Config::default());
        let io = Io::new_no_bind_interrupt(peripherals.GPIO, peripherals.IO_MUX);
        let mut button = Input::new(io.pins.gpio9, Pull::Up);
        button.listen(Event::FallingEdge);

        let timer = cx.device.SYSTIMER;
        Mono::start(timer);

        (
            Shared {},
            Local {
                button,
                last_button_press: None,
            },
        )
    }

    #[idle]
    fn idle(_: idle::Context) -> ! {
        println!("idle");
        loop {}
    }

    #[task(binds=GPIO, local=[button, last_button_press], priority = 3)]
    fn gpio_handler(cx: gpio_handler::Context) {
        cx.local.button.clear_interrupt();
        let now = Mono::now();
        *cx.local.last_button_press = Some(now);
    }
}
