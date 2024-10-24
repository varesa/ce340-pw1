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
    pub fn push(&mut self, value: T) {
        self.values[self.next_pos] = value;
        self.next_pos = (self.next_pos + 1) % SIZE;
        if self.len < SIZE {
            self.len += 1;
        }
    }

    pub fn iter_unordered(&self) -> impl Iterator<Item = &T> {
        self.values[0..self.len].iter()
    }

    pub fn last(&self) -> Option<&T> {
        if self.len == 0 {
            None
        } else {
            if self.next_pos == 0 {
                Some(&self.values[self.len - 1])
            } else {
                Some(&self.values[self.next_pos - 1])
            }
        }
    }

    pub fn clear(&mut self) {
        self.next_pos = 0;
        self.len = 0;
    }
}

impl<T, const SIZE: usize> Default for RingBuffer<T, SIZE> {
    fn default() -> Self {
        Self::new()
    }
}
