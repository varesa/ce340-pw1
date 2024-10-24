use core::mem::MaybeUninit;

pub struct RingBuffer<T: Copy, const SIZE: usize> {
    values: [T; SIZE],
    next_pos: usize,
    len: usize,
}

impl<T: Copy, const SIZE: usize> RingBuffer<T, SIZE> {
    pub fn new() -> Self {
        Self {
            // SAFETY: https://rust-lang.github.io/rust-clippy/master/index.html#uninit_assumed_init
            // uninit().assume_init() on an array is defined/acceptable, as long as no reads are
            // done to uninitialized cells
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

    pub fn last(&self) -> Option<T> {
        if self.len == 0 {
            None
        } else if self.next_pos == 0 {
            Some(self.values[self.len - 1])
        } else {
            Some(self.values[self.next_pos - 1])
        }
    }

    pub fn clear(&mut self) {
        self.next_pos = 0;
        self.len = 0;
    }
}

impl<T: Copy, const SIZE: usize> Default for RingBuffer<T, SIZE> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn test_empty() {
        let rb = RingBuffer::<u8, 3>::new();
        assert_eq!(rb.last(), None);
        assert_eq!(rb.iter_unordered().count(), 0);
    }

    #[test]
    fn test_push() {
        let mut rb = RingBuffer::<u8, 3>::new();
        rb.push(1);
        rb.push(2);
        rb.push(3);
        let mut iter = rb.iter_unordered();
        assert_eq!(iter.next(), Some(&1));
        assert_eq!(iter.next(), Some(&2));
        assert_eq!(iter.next(), Some(&3));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn test_wrap() {
        let mut rb = RingBuffer::<u8, 3>::new();
        rb.push(1);
        rb.push(2);
        rb.push(3);
        rb.push(4);
        let mut iter = rb.iter_unordered();
        assert_eq!(iter.next(), Some(&4));
        assert_eq!(iter.next(), Some(&2));
        assert_eq!(iter.next(), Some(&3));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn test_clear() {
        let mut rb = RingBuffer::<u8, 3>::new();
        rb.push(1);
        rb.push(2);
        rb.push(3);
        rb.clear();
        assert_eq!(rb.iter_unordered().count(), 0);
    }
}
