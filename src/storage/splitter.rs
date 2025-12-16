// Split strategies - to be implemented
use std::time::{Duration, Instant};

pub trait SplitStrategy: Send + Sync {
    fn should_split(&self) -> bool;
    fn reset(&mut self);
}

pub struct TimeSplitter {
    interval: Duration,
    start_time: Instant,
}

impl TimeSplitter {
    pub fn new(interval: Duration) -> Self {
        Self {
            interval,
            start_time: Instant::now(),
        }
    }
}

impl SplitStrategy for TimeSplitter {
    fn should_split(&self) -> bool {
        self.start_time.elapsed() >= self.interval
    }

    fn reset(&mut self) {
        self.start_time = Instant::now();
    }
}

pub struct SizeSplitter {
    max_size: u64,
    current_size: u64,
}

impl SizeSplitter {
    pub fn new(max_size: u64) -> Self {
        Self {
            max_size,
            current_size: 0,
        }
    }

    pub fn add_bytes(&mut self, bytes: u64) {
        self.current_size += bytes;
    }
}

impl SplitStrategy for SizeSplitter {
    fn should_split(&self) -> bool {
        self.current_size >= self.max_size
    }

    fn reset(&mut self) {
        self.current_size = 0;
    }
}
