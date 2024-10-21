use core::mem::MaybeUninit;

pub struct UnorderedRingBuffer<T, const SIZE: usize> {
    values: [T; SIZE],
    next_pos: usize,
    len: usize,
}

impl<T, const SIZE: usize> UnorderedRingBuffer<T, SIZE> {
    pub fn new() -> Self {
        Self {
            // https://rust-lang.github.io/rust-clippy/master/index.html#uninit_assumed_init
            #[allow(clippy::uninit_assumed_init)]
            values: unsafe { MaybeUninit::uninit().assume_init() },
            next_pos: 0,
            len: 0,
        }
    }
    pub fn add(&mut self, value: T) {
        self.values[self.next_pos] = value;
        self.next_pos = (self.next_pos + 1) % SIZE;
        if self.len < SIZE {
            self.len += 1;
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.values[0..self.len].iter()
    }
}

impl<T, const SIZE: usize> Default for UnorderedRingBuffer<T, SIZE> {
    fn default() -> Self {
        Self::new()
    }
}
