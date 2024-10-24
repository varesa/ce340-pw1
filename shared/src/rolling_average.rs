use crate::RingBuffer;

/// A counter to get a rolling average of a stream of values. Stores up to SIZE values which are
/// used for the average. If a new value differs too much from the previous values, the sequence
/// is automatically reset and the average cleared. This allows for a quick snap from one cluster
/// of values to another.
pub struct RollingAverage<const SIZE: usize> {
    buffer: RingBuffer<u64, SIZE>,
}

impl<const SIZE: usize> RollingAverage<SIZE> {
    /// Initialize a new counter with no values and SIZE capacity
    pub fn new() -> Self {
        Self {
            buffer: RingBuffer::<u64, SIZE>::new(),
        }
    }

    /// Insert a new value into the buffer and push out an old value if capacity is exceeded. If the
    /// value falls within the range 0.5*previous_val .. 2*previous_val, it is counted towards
    /// the current average. If the value is out of range, forget the existing values and start
    /// a new count.   
    pub fn insert_new(&mut self, value: u64) {
        if let Some(last) = self.buffer.last() {
            // If new value is less than half or more than twice the old
            if 2 * value < last || value > 2 * last {
                // Then clear the old values
                self.buffer.clear();
                return;
            }
        }
        self.buffer.push(value);
    }

    /// Return the average of counted values if values have been inserted
    pub fn average(&self) -> Option<u64> {
        let mut sum = 0;
        let mut count = 0;

        for duration in self.buffer.iter_unordered() {
            sum += duration;
            count += 1;
        }
        if count > 0 {
            let avg = sum / count;
            Some(avg)
        } else {
            None
        }
    }
}

/// Clippy thinks we should implement Default
impl<const SIZE: usize> Default for RollingAverage<SIZE> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test that getting an average correctly returns None without any values
    #[test]
    fn test_empty() {
        let matcher = RollingAverage::<5>::new();
        assert_eq!(matcher.average(), None);
    }

    /// Test that basic averaging works
    #[test]
    fn test_simple() {
        let mut matcher = RollingAverage::<5>::new();
        matcher.insert_new(100);
        matcher.insert_new(100);
        matcher.insert_new(100);
        assert_eq!(matcher.average(), Some(100));
    }

    /// Test that adding more values than the capacity works
    #[test]
    fn test_wrap() {
        let mut matcher = RollingAverage::<2>::new();
        matcher.insert_new(100);
        matcher.insert_new(200);
        matcher.insert_new(300);
        assert_eq!(matcher.average(), Some(250));
    }

    /// Test that detecting a changed period works
    #[test]
    fn test_reset() {
        let mut matcher = RollingAverage::<10>::new();
        matcher.insert_new(100);
        matcher.insert_new(100);
        matcher.insert_new(10000);
        matcher.insert_new(600);
        matcher.insert_new(700);
        assert_eq!(matcher.average(), Some(650));
    }
}
