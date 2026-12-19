use std::sync::Arc;
use std::time::Duration;

use crate::metrics::Metrics;
use crate::metrics::process::{cpu_percent_between, process_memory_bytes, read_cpu};

const SAMPLE_INTERVAL: Duration = Duration::from_secs(15);

pub fn spawn_sampler(metrics: Arc<Metrics>) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(SAMPLE_INTERVAL);
        let mut previous_reading = read_cpu();
        loop {
            interval.tick().await;
            let reading = read_cpu();
            let cpu_percent = match (previous_reading, reading) {
                (Some(earlier), Some(later)) => cpu_percent_between(earlier, later),
                _ => None,
            };
            previous_reading = reading;
            metrics.record_sample(cpu_percent, process_memory_bytes());
        }
    });
}
