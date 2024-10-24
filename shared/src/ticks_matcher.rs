use crate::RingBuffer;

pub struct MatchTicks<const SIZE: usize> {
    buffer: RingBuffer<u64, SIZE>,
}

impl<const SIZE: usize> MatchTicks<SIZE> {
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

impl<const SIZE: usize> Default for MatchTicks<SIZE> {
    fn default() -> Self {
        Self::new()
    }
}
