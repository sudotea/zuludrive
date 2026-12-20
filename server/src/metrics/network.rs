use std::time::Instant;

const DEVICES_PATH: &str = "/proc/net/dev";
const SENT_BYTES_FIELD: usize = 8;
const UNCOUNTED_PREFIXES: &[&str] = &["lo", "docker", "br-", "veth", "virbr", "tun", "tap", "wg", "tailscale"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NetworkTotals {
    received_bytes: u64,
    sent_bytes: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct NetworkReading {
    totals: NetworkTotals,
    taken_at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NetworkTraffic {
    pub received_bytes: u64,
    pub sent_bytes: u64,
    pub seconds: f64,
}

fn parse_totals(contents: &str) -> Option<NetworkTotals> {
    let mut totals = NetworkTotals { received_bytes: 0, sent_bytes: 0 };
    let mut found_device = false;
    for line in contents.lines() {
        let Some((name, counters)) = line.split_once(':') else {
            continue;
        };
        if UNCOUNTED_PREFIXES.iter().any(|prefix| name.trim().starts_with(prefix)) {
            continue;
        }
        let fields: Vec<&str> = counters.split_whitespace().collect();
        totals.received_bytes += fields.first()?.parse::<u64>().ok()?;
        totals.sent_bytes += fields.get(SENT_BYTES_FIELD)?.parse::<u64>().ok()?;
        found_device = true;
    }
    found_device.then_some(totals)
}

pub fn read_network() -> Option<NetworkReading> {
    let contents = std::fs::read_to_string(DEVICES_PATH).ok()?;
    Some(NetworkReading {
        totals: parse_totals(&contents)?,
        taken_at: Instant::now(),
    })
}

fn difference(earlier: NetworkTotals, later: NetworkTotals) -> Option<(u64, u64)> {
    Some((
        later.received_bytes.checked_sub(earlier.received_bytes)?,
        later.sent_bytes.checked_sub(earlier.sent_bytes)?,
    ))
}

pub fn traffic_between(earlier: NetworkReading, later: NetworkReading) -> Option<NetworkTraffic> {
    let seconds = later.taken_at.duration_since(earlier.taken_at).as_secs_f64();
    if seconds <= 0.0 {
        return None;
    }
    let (received_bytes, sent_bytes) = difference(earlier.totals, later.totals)?;
    Some(NetworkTraffic { received_bytes, sent_bytes, seconds })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "Inter-|   Receive                            |  Transmit\n \
        face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed\n    \
        lo: 9000 10 0 0 0 0 0 0 9000 10 0 0 0 0 0 0\n  \
        eth0: 1500 12 0 0 0 0 0 0 700 8 0 0 0 0 0 0\n \
        wlan0:500 4 0 0 0 0 0 0 300 2 0 0 0 0 0 0\n\
        docker0: 800 4 0 0 0 0 0 0 800 2 0 0 0 0 0 0\n";

    #[test]
    fn adds_up_real_devices_only() {
        assert_eq!(parse_totals(SAMPLE), Some(NetworkTotals { received_bytes: 2000, sent_bytes: 1000 }));
        assert_eq!(parse_totals("    lo: 9 1 0 0 0 0 0 0 9 1 0 0 0 0 0 0\n"), None);
        assert_eq!(parse_totals(""), None);
    }

    #[test]
    fn restarted_counters_are_skipped() {
        let earlier = NetworkTotals { received_bytes: 100, sent_bytes: 50 };
        let later = NetworkTotals { received_bytes: 160, sent_bytes: 70 };
        assert_eq!(difference(earlier, later), Some((60, 20)));
        assert_eq!(difference(later, earlier), None);
    }
}
