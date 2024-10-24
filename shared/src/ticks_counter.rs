use crate::RingBuffer;

pub struct TickCounter<const SIZE: usize> {
    buffer: RingBuffer<u64, SIZE>,
}

impl<const SIZE: usize> TickCounter<SIZE> {
    pub fn new() -> Self {
        Self {
            buffer: RingBuffer::<u64, SIZE>::new(),
        }
    }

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

impl<const SIZE: usize> Default for TickCounter<SIZE> {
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
        let matcher = TickCounter::<5>::new();
        assert_eq!(matcher.average(), None);
    }

    /// Test that basic averaging works
    #[test]
    fn test_simple() {
        let mut matcher = TickCounter::<5>::new();
        matcher.insert_new(100);
        matcher.insert_new(100);
        matcher.insert_new(100);
        assert_eq!(matcher.average(), Some(100));
    }

    /// Test that adding more values than the capacity works
    #[test]
    fn test_wrap() {
        let mut matcher = TickCounter::<2>::new();
        matcher.insert_new(100);
        matcher.insert_new(200);
        matcher.insert_new(300);
        assert_eq!(matcher.average(), Some(250));
    }

    /// Test that detecting a changed period works
    #[test]
    fn test_reset() {
        let mut matcher = TickCounter::<10>::new();
        matcher.insert_new(100);
        matcher.insert_new(100);
        matcher.insert_new(600);
        matcher.insert_new(700);
        assert_eq!(matcher.average(), Some(650));
    }
}
