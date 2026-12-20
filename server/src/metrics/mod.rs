pub mod middleware;
pub mod network;
pub mod process;
pub mod sampler;

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;

use crate::clock::now_unix;
use crate::metrics::network::NetworkTraffic;

const SECONDS_PER_MINUTE: i64 = 60;
const KEPT_MINUTES: usize = 24 * 60;

#[derive(Debug, Clone, Copy, Default)]
struct MinuteBucket {
    minute: i64,
    requests: u64,
    server_errors: u64,
    latency_total_ms: u64,
    latency_max_ms: u64,
    bytes_received: u64,
    bytes_sent: u64,
    cpu_percent_total: f64,
    cpu_samples: u32,
    memory_bytes_max: u64,
    network_received_bytes: u64,
    network_sent_bytes: u64,
    network_seconds: f64,
}

pub struct CompletedRequest {
    pub latency_ms: u64,
    pub is_server_error: bool,
    pub bytes_received: u64,
    pub bytes_sent: u64,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct SeriesPoint {
    pub started_at: i64,
    pub requests: u64,
    pub server_errors: u64,
    pub average_latency_ms: Option<f64>,
    pub max_latency_ms: u64,
    pub bytes_received: u64,
    pub bytes_sent: u64,
    pub cpu_percent: Option<f64>,
    pub memory_bytes: Option<u64>,
    pub network_received_bytes: u64,
    pub network_sent_bytes: u64,
    pub network_received_per_second: Option<f64>,
    pub network_sent_per_second: Option<f64>,
}

pub struct Metrics {
    buckets: Mutex<Vec<MinuteBucket>>,
    requests_in_flight: AtomicU64,
}

impl Default for Metrics {
    fn default() -> Self {
        Self {
            buckets: Mutex::new(vec![MinuteBucket::default(); KEPT_MINUTES]),
            requests_in_flight: AtomicU64::new(0),
        }
    }
}

impl Metrics {
    pub fn request_started(&self) {
        self.requests_in_flight.fetch_add(1, Ordering::Relaxed);
    }

    pub fn request_finished(&self) {
        self.requests_in_flight.fetch_sub(1, Ordering::Relaxed);
    }

    pub fn requests_in_flight(&self) -> u64 {
        self.requests_in_flight.load(Ordering::Relaxed)
    }

    fn with_current_bucket(&self, update: impl FnOnce(&mut MinuteBucket)) {
        let minute = now_unix() / SECONDS_PER_MINUTE;
        let mut buckets = self.buckets.lock().expect("metrics lock poisoned");
        let bucket = &mut buckets[(minute as usize) % KEPT_MINUTES];
        if bucket.minute != minute {
            *bucket = MinuteBucket {
                minute,
                ..MinuteBucket::default()
            };
        }
        update(bucket);
    }

    pub fn record_request(&self, request: CompletedRequest) {
        self.with_current_bucket(|bucket| {
            bucket.requests += 1;
            bucket.server_errors += u64::from(request.is_server_error);
            bucket.latency_total_ms += request.latency_ms;
            bucket.latency_max_ms = bucket.latency_max_ms.max(request.latency_ms);
            bucket.bytes_received += request.bytes_received;
            bucket.bytes_sent += request.bytes_sent;
        });
    }

    pub fn record_sample(&self, cpu_percent: Option<f64>, memory_bytes: Option<u64>) {
        self.with_current_bucket(|bucket| {
            if let Some(cpu_percent) = cpu_percent {
                bucket.cpu_percent_total += cpu_percent;
                bucket.cpu_samples += 1;
            }
            if let Some(memory_bytes) = memory_bytes {
                bucket.memory_bytes_max = bucket.memory_bytes_max.max(memory_bytes);
            }
        });
    }

    pub fn record_network(&self, traffic: NetworkTraffic) {
        self.with_current_bucket(|bucket| {
            bucket.network_received_bytes += traffic.received_bytes;
            bucket.network_sent_bytes += traffic.sent_bytes;
            bucket.network_seconds += traffic.seconds;
        });
    }

    pub fn series(&self, minutes_per_point: i64, point_count: i64) -> Vec<SeriesPoint> {
        let buckets = self.buckets.lock().expect("metrics lock poisoned").clone();
        let current_minute = now_unix() / SECONDS_PER_MINUTE;
        let last_point_start = current_minute - current_minute.rem_euclid(minutes_per_point);
        let first_point_start = last_point_start - (point_count - 1) * minutes_per_point;

        (0..point_count)
            .map(|index| {
                let start_minute = first_point_start + index * minutes_per_point;
                let in_point: Vec<&MinuteBucket> = (start_minute..start_minute + minutes_per_point)
                    .map(|minute| &buckets[(minute.rem_euclid(KEPT_MINUTES as i64)) as usize])
                    .filter(|bucket| bucket.minute >= start_minute && bucket.minute < start_minute + minutes_per_point)
                    .collect();
                summarize(start_minute * SECONDS_PER_MINUTE, &in_point)
            })
            .collect()
    }
}

fn summarize(started_at: i64, buckets: &[&MinuteBucket]) -> SeriesPoint {
    let requests: u64 = buckets.iter().map(|bucket| bucket.requests).sum();
    let latency_total: u64 = buckets.iter().map(|bucket| bucket.latency_total_ms).sum();
    let cpu_samples: u32 = buckets.iter().map(|bucket| bucket.cpu_samples).sum();
    let cpu_total: f64 = buckets.iter().map(|bucket| bucket.cpu_percent_total).sum();
    let network_received_bytes: u64 = buckets.iter().map(|bucket| bucket.network_received_bytes).sum();
    let network_sent_bytes: u64 = buckets.iter().map(|bucket| bucket.network_sent_bytes).sum();
    let network_seconds: f64 = buckets.iter().map(|bucket| bucket.network_seconds).sum();
    let per_second = |bytes: u64| (network_seconds > 0.0).then(|| bytes as f64 / network_seconds);
    let memory_max = buckets.iter().map(|bucket| bucket.memory_bytes_max).max().unwrap_or(0);

    SeriesPoint {
        started_at,
        requests,
        server_errors: buckets.iter().map(|bucket| bucket.server_errors).sum(),
        average_latency_ms: (requests > 0).then(|| latency_total as f64 / requests as f64),
        max_latency_ms: buckets.iter().map(|bucket| bucket.latency_max_ms).max().unwrap_or(0),
        bytes_received: buckets.iter().map(|bucket| bucket.bytes_received).sum(),
        bytes_sent: buckets.iter().map(|bucket| bucket.bytes_sent).sum(),
        cpu_percent: (cpu_samples > 0).then(|| cpu_total / cpu_samples as f64),
        memory_bytes: (memory_max > 0).then_some(memory_max),
        network_received_bytes,
        network_sent_bytes,
        network_received_per_second: per_second(network_received_bytes),
        network_sent_per_second: per_second(network_sent_bytes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_land_in_the_latest_point() {
        let metrics = Metrics::default();
        metrics.record_request(CompletedRequest {
            latency_ms: 20,
            is_server_error: false,
            bytes_received: 10,
            bytes_sent: 100,
        });
        metrics.record_request(CompletedRequest {
            latency_ms: 40,
            is_server_error: true,
            bytes_received: 0,
            bytes_sent: 50,
        });
        metrics.record_sample(Some(12.0), Some(1024));

        let series = metrics.series(1, 60);
        let latest = series.last().unwrap();
        assert_eq!(series.len(), 60);
        assert_eq!(latest.requests, 2);
        assert_eq!(latest.server_errors, 1);
        assert_eq!(latest.average_latency_ms, Some(30.0));
        assert_eq!(latest.max_latency_ms, 40);
        assert_eq!(latest.bytes_sent, 150);
        assert_eq!(latest.cpu_percent, Some(12.0));
        assert_eq!(latest.memory_bytes, Some(1024));
        assert_eq!(series[0].requests, 0);
        assert_eq!(latest.network_sent_per_second, None);
    }

    #[test]
    fn network_speed_is_averaged_over_the_sampled_time() {
        let metrics = Metrics::default();
        for sent_bytes in [3000, 1000] {
            metrics.record_network(NetworkTraffic { received_bytes: 600, sent_bytes, seconds: 10.0 });
        }

        let series = metrics.series(5, 12);
        let total_sent: u64 = series.iter().map(|point| point.network_sent_bytes).sum();
        let latest = series.iter().rev().find(|point| point.network_sent_per_second.is_some()).unwrap();
        assert_eq!(total_sent, 4000);
        assert_eq!(latest.network_received_per_second, Some(60.0));
    }
}
