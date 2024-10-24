#![no_std]
extern crate alloc;

mod ringbuffer;
mod ticks_matcher;

pub use ringbuffer::RingBuffer;
pub use ticks_matcher::MatchTicks;
