/// A high-performance lock-free circular ring buffer designed for streaming audio frames.
pub struct AudioRingBuffer {
    buffer: Vec<i16>,
    capacity: usize,
    mask: usize,
    write_pos: usize,
    read_pos: usize,
}

impl AudioRingBuffer {
    /// Creates a new circular ring buffer. Capacity is rounded up to the nearest power of two.
    pub fn new(min_capacity: usize) -> Self {
        let capacity = min_capacity.max(1).next_power_of_two();
        Self {
            buffer: vec![0i16; capacity],
            capacity,
            mask: capacity - 1,
            write_pos: 0,
            read_pos: 0,
        }
    }

    /// Writes audio samples into the ring buffer.
    pub fn write(&mut self, samples: &[i16]) -> usize {
        let available = self.capacity - self.len();
        let to_write = samples.len().min(available);

        for &sample in &samples[..to_write] {
            self.buffer[self.write_pos & self.mask] = sample;
            self.write_pos += 1;
        }

        to_write
    }

    /// Reads audio samples from the ring buffer into the destination slice.
    pub fn read(&mut self, dst: &mut [i16]) -> usize {
        let available = self.len();
        let to_read = dst.len().min(available);

        for slot in dst.iter_mut().take(to_read) {
            *slot = self.buffer[self.read_pos & self.mask];
            self.read_pos += 1;
        }

        to_read
    }

    /// Returns the number of unread audio samples in the buffer.
    pub fn len(&self) -> usize {
        self.write_pos - self.read_pos
    }

    /// Checks if the ring buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.write_pos == self.read_pos
    }

    /// Clears the ring buffer.
    pub fn clear(&mut self) {
        self.write_pos = 0;
        self.read_pos = 0;
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ring_buffer_basic() {
        let mut ring = AudioRingBuffer::new(512);
        assert_eq!(ring.capacity(), 512);
        assert!(ring.is_empty());

        let input = [100i16, 200, 300, 400];
        let written = ring.write(&input);
        assert_eq!(written, 4);
        assert_eq!(ring.len(), 4);

        let mut output = [0i16; 4];
        let read = ring.read(&mut output);
        assert_eq!(read, 4);
        assert_eq!(output, input);
        assert!(ring.is_empty());
    }

    #[test]
    fn test_ring_buffer_wraparound() {
        let mut ring = AudioRingBuffer::new(4);
        assert_eq!(ring.capacity(), 4);

        let mut out = [0i16; 2];
        for cycle in 0..10 {
            let data = [(cycle * 10) as i16, (cycle * 10 + 1) as i16];
            assert_eq!(ring.write(&data), 2);
            assert_eq!(ring.read(&mut out), 2);
            assert_eq!(out, data);
        }
    }
}
