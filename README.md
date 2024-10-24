# PW1 Tap Tempo

Project ported to the [course template main branch](https://course-gitlab.tuni.fi/comp-ce-340-dependable-embedded-systems_fall2024/pw1-varemo/-/commits/main) after implementing from scratch and later gaining access to the git repo / template. Full version history is available in this branch, but the final version was ported to the main branch as well.

## Features

- In addition to frequency of button presses, the duration the button was held down is counted.

- The rate and duration of blinks is read from as little as two keypresses, but up to 10 are counted for added precision. After 10, the oldest one is overwritten.

- When idle, the MCU is put to sleep to wait for interrupts

- Unit tests are implemented for the data structures and timing computation

## Running

The original from `from-scratch` can be run using `cargo run` which uses espflash and shows log messages using esp-println. The rebased version was modified to use RTT for prints and runs using `cargo embed`.

There seem to be some issues using the RTT based console messages, which are not present with esp-println + espflash flash --monitor, but this only seems to affect the console and not the actual application itself so I did not investigate further.

