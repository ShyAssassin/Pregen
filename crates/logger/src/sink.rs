use log::Level;
use std::sync::atomic::{AtomicUsize, Ordering};

static SINK_ID_COUNTER: AtomicUsize = AtomicUsize::new(1);
pub type SinkCallback = Box<dyn Fn(&log::Record) + Send + Sync>;

pub struct SinkEntry {
    minimum_level: Level,
    pub id: Option<usize>,
    callback: SinkCallback,
}

impl SinkEntry {
    pub fn new(level: Level, callback: SinkCallback) -> Self {
        let sink_id = SINK_ID_COUNTER.fetch_add(1, Ordering::Relaxed);

        Self {
            id: Some(sink_id),
            callback: callback,
            minimum_level: level,
        }
    }

    #[inline(always)]
    pub fn callback(&self, record: &log::Record) {
        if record.level() <= self.minimum_level {
            (self.callback)(record);
        }
    }
}
