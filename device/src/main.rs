#![no_main]
#![no_std]

/*
NOTE: This was written from scratch without the course provided template due to missing access to
      the course git repository. Actually I didn't even realize that there should be a git repo
      until I started thinking about returning the project...

      Just to explain why some things might be done differently from the template. It is not
      necessarily an active decision to take a different approach but just a different base.

      The base template used (e.g. also bits of code returned that I didn't write, but got from
      the internet): `cargo generate --git https://github.com/esp-rs/esp-template`. The RTIC bits
      were added on top based on https://github.com/rtic-rs/rtic/tree/master/examples
*/

#[rtic::app(device = esp32c3, dispatchers=[FROM_CPU_INTR0, FROM_CPU_INTR1])]
mod app {
    use core::arch::asm;
    use esp_backtrace as _;
    use esp_hal::gpio::{AnyPin, Event, Input, Io, Level, Output, Pull};
    use esp_println::println;
    use rtic_monotonics::esp32c3::prelude::*;
    use rtic_monotonics::rtic_time::embedded_hal::digital::InputPin;
    use shared::RollingAverage;

    // Build a struct MonotonicTimer { .. } based on the ESP32-C3 SYSTIMER
    esp32c3_systimer_monotonic!(MonotonicTimer);

    // Alias some types to make them easier to use
    type Instant = <MonotonicTimer as Monotonic>::Instant;
    type Duration = <MonotonicTimer as Monotonic>::Duration;

    /// Shared variables which are used to facilitate the transfer of timing information from
    /// the input task (button reading) to the output task (LED blinking)
    #[shared]
    struct Shared {
        average_interval: Option<u64>,
        average_duration: Option<u64>,
    }

    #[local]
    struct Local {
        // Hardware for their respective tasks
        button: Input<'static, AnyPin>,
        led: Output<'static, AnyPin>,

        // Local state used to measure timing over multiple button presses
        last_button_press: Option<Instant>,
        tempo_matcher: RollingAverage<10>,
        length_matcher: RollingAverage<10>,
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        println!("init");
        let peripherals = esp_hal::init(esp_hal::Config::default());
        let io = Io::new_no_bind_interrupt(peripherals.GPIO, peripherals.IO_MUX);

        // Configure IO
        let mut button = Input::new(io.pins.gpio9, Pull::Up);
        button.listen(Event::AnyEdge);
        let led = Output::new(io.pins.gpio7, Level::Low);

        // Use the ESP32-C3 SYSTIMER for RTIC monotonics
        let timer = cx.device.SYSTIMER;
        MonotonicTimer::start(timer);

        // Start the LED blinking task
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
            },
        )
    }

    #[idle]
    fn idle(cx: idle::Context) -> ! {
        //println!("idle");
        loop {
            //println!("Sleeping");
            /// SAFETY: No memory is accessed by the WFI (wait-for-interrupt) instruction. This
            /// gates the CPU clock until an interrupt happens.
            unsafe {
                asm!("wfi")
            };
            //println!("waking");
        }
    }

    /// Lower priority task: Blink the LED and defined intervals. The timing here isn't exact, as
    /// the user is unlikely to notice a small difference in timing. The actual internal timing here
    /// uses Instant which is repeatedly offset by a given Duration which means that slightly off
    /// timing will not cause a repeating/accumulating error unlike a fixed delay would.
    ///
    /// The LED timing is based on two shared parameters, average_interval and average_duration. The
    /// interval is re-checked every 1ms in order to allow interrupting a longer blink cycle almost
    /// immediately if the user sets new timing, instead of having to wait for a slower cycle to
    /// finish
    #[task(local=[led], shared=[average_interval, average_duration], priority = 2)]
    async fn blinker(mut cx: blinker::Context) {
        let mut last_interval = None;
        let mut next_on = None;
        let mut next_off = None;

        loop {
            let now = MonotonicTimer::now();

            let interval = cx.shared.average_interval.lock(|interval| *interval);
            let duration = cx.shared.average_duration.lock(|duration| *duration);

            // If the requested interval changes, replace the current timing information with
            // new timing based on the new interval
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
                // Cycle ended, start a new cycle and update timing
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

            // Mid-cycle. Turn off the LED and wait for the next cycle to start
            if let Some(next_off_tmp) = next_off {
                if now > next_off_tmp {
                    cx.local.led.set_low();
                }
            }

            // Avoid busy-looping. 1ms should be more than enough resolution
            MonotonicTimer::delay(1.millis()).await;
        }
    }

    /// Higher priority task: Responseible for measuring the button press interval and duration.
    ///
    /// This is the more timing critical task, since even small errors in frequency will accumulate
    /// and the beat will go out of phase with the reference beat. If we are 0.1% short, after
    /// 500 blinks we would be 50% short and have a 180 degree phase difference.
    #[task(binds=GPIO, local=[button, last_button_press, tempo_matcher, length_matcher], shared=[average_interval, average_duration], priority = 3)]
    fn gpio_handler(mut cx: gpio_handler::Context) {
        cx.local.button.clear_interrupt();
        println!("button");

        let now = MonotonicTimer::now();
        let is_button_down = cx.local.button.is_low().expect("infallible");

        // Button down event, which signals a cycle start. Measure the interval
        if is_button_down {
            if let Some(last_button_down) = *cx.local.last_button_press {
                let diff = now - last_button_down;

                cx.local.tempo_matcher.insert_new(diff.ticks());
                // If we have enough values, update the shared interval variable read by blinker
                if let Some(avg) = cx.local.tempo_matcher.average() {
                    cx.shared.average_interval.lock(|interval| {
                        *interval = Some(avg);
                        println!("updated interval: {:?}", interval);
                    });
                }
            }

            *cx.local.last_button_press = Some(now);

        // Button up event, which indicates the button press duration. The program might start with
        // the button held down (or at least pressed down after the bootloader has completed and
        // before the application has fully started) so we can't assume that we know when the button
        // was pressed down in the button up event. Only thing we know for sure is that it was
        // pressed down
        } else if let Some(last_button_down) = *cx.local.last_button_press {
            let diff = now - last_button_down;

            cx.local.length_matcher.insert_new(diff.ticks());
            // If we have enough values, update the shared duration variable read by blinker
            if let Some(avg) = cx.local.length_matcher.average() {
                cx.shared.average_duration.lock(|duration| {
                    *duration = Some(avg);
                    println!("updated duration: {:?}", duration);
                });
            }
        }
    }
}
