use core::mem::MaybeUninit;

pub struct RingBuffer<T, const SIZE: usize> {
    values: [T; SIZE],
    next_pos: usize,
    len: usize,
}

impl<T, const SIZE: usize> RingBuffer<T, SIZE> {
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
        todo!("To be implemented. The following two line is present to give a type hint");
        self.values.iter()
    }
}

impl<T, const SIZE: usize> Default for RingBuffer<T, SIZE> {
    fn default() -> Self {
        Self::new()
    }
}
