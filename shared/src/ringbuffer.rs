use core::mem::MaybeUninit;

/// A ring buffer for storing a sequence of values up to SIZE. When capacity is exceeded, older values
/// will be overwritten.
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
            // done to uninitialized cells.
            //
            // Alternatives would be:
            // - Initialize with default values, but this would require adding Default trait bound to T
            // - Making every cell Option<T>, but this would make usage of the buffer a lot harder
            //
            // This unsafe (un)initialization allows a much more flexible/simple public interface
            // while still remaining sound
            #[allow(clippy::uninit_assumed_init)]
            values: unsafe { MaybeUninit::uninit().assume_init() },
            next_pos: 0,
            len: 0,
        }
    }

    /// Push a new value onto the buffer. If capacity is exceeded, start overwriting from the
    /// oldest value inserted.
    pub fn push(&mut self, value: T) {
        self.values[self.next_pos] = value;
        self.next_pos = (self.next_pos + 1) % SIZE;
        if self.len < SIZE {
            self.len += 1;
        }
    }

    /// Return an iterator on the values. The order is the raw storage layout and not the
    /// insertion order. This is simpler for use cases where all the values are for example summed
    /// together and order doesn't matter.
    ///
    /// An ordered version of this could be fairly simply created by handling two cases:
    /// - if len < SIZE or len == size && next_pos == 0: Just return a simple iterator like now
    /// - if len == size && next_pos != 0: Return an iterator from next_pos to end chained with a
    ///   second iterator from the start to next_pos-1
    pub fn iter_unordered(&self) -> impl Iterator<Item = &T> {
        // CAUTION: Some memory may be uninitialized. Only reading up to `len` elements is allowed
        self.values[0..self.len].iter()
    }

    /// Get the last element inserted, if present
    pub fn last(&self) -> Option<T> {
        if self.len == 0 {
            None
        } else if self.next_pos == 0 {
            Some(self.values[self.len - 1])
        } else {
            Some(self.values[self.next_pos - 1])
        }
    }

    /// Mark the buffer as empty. Does not actually deallocate memory/overwrite old entires, but
    /// marks them as unused.
    pub fn clear(&mut self) {
        self.next_pos = 0;
        self.len = 0;
    }
}

/// Clippy thinks we should also implement Default
impl<T: Copy, const SIZE: usize> Default for RingBuffer<T, SIZE> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    /// Test that reading from an empty buffer works as expected
    #[test]
    fn test_empty() {
        let rb = RingBuffer::<u8, 3>::new();
        assert_eq!(rb.last(), None);
        assert_eq!(rb.iter_unordered().count(), 0);
    }

    /// Test that basic values can be inserted up to capacity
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

    /// Test that inserting more values than capacity works as intended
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

    /// Test that clearing the buffer works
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
