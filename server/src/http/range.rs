use crate::storage::ByteRange;

const BYTES_PREFIX: &str = "bytes=";

#[derive(Debug, PartialEq, Eq)]
pub enum RangeRequest {
    Full,
    Partial(ByteRange),
    Unsatisfiable,
}

pub fn parse_range(header: Option<&str>, total_size: u64) -> RangeRequest {
    let Some(spec) = header.and_then(|value| value.trim().strip_prefix(BYTES_PREFIX)) else {
        return RangeRequest::Full;
    };

    if spec.contains(',') {
        return RangeRequest::Full;
    }

    let Some((start_text, end_text)) = spec.trim().split_once('-') else {
        return RangeRequest::Full;
    };

    match (start_text.trim(), end_text.trim()) {
        ("", "") => RangeRequest::Full,
        ("", suffix_text) => parse_suffix_range(suffix_text, total_size),
        (start_text, end_text) => parse_bounded_range(start_text, end_text, total_size),
    }
}

fn parse_suffix_range(suffix_text: &str, total_size: u64) -> RangeRequest {
    let Ok(suffix_length) = suffix_text.parse::<u64>() else {
        return RangeRequest::Full;
    };

    if suffix_length == 0 || total_size == 0 {
        return RangeRequest::Unsatisfiable;
    }

    RangeRequest::Partial(ByteRange {
        start: total_size.saturating_sub(suffix_length),
        end_inclusive: total_size - 1,
    })
}

fn parse_bounded_range(start_text: &str, end_text: &str, total_size: u64) -> RangeRequest {
    let Ok(start) = start_text.parse::<u64>() else {
        return RangeRequest::Full;
    };

    if start >= total_size {
        return RangeRequest::Unsatisfiable;
    }

    let last_byte = total_size - 1;
    let end_inclusive = if end_text.is_empty() {
        last_byte
    } else {
        match end_text.parse::<u64>() {
            Ok(end) if end >= start => end.min(last_byte),
            _ => return RangeRequest::Full,
        }
    };

    RangeRequest::Partial(ByteRange { start, end_inclusive })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn partial(start: u64, end_inclusive: u64) -> RangeRequest {
        RangeRequest::Partial(ByteRange { start, end_inclusive })
    }

    #[test]
    fn missing_or_malformed_headers_mean_full() {
        assert_eq!(parse_range(None, 100), RangeRequest::Full);
        assert_eq!(parse_range(Some("items=0-5"), 100), RangeRequest::Full);
        assert_eq!(parse_range(Some("bytes=abc-5"), 100), RangeRequest::Full);
        assert_eq!(parse_range(Some("bytes=0-1,5-6"), 100), RangeRequest::Full);
        assert_eq!(parse_range(Some("bytes=9-3"), 100), RangeRequest::Full);
    }

    #[test]
    fn bounded_and_open_ranges() {
        assert_eq!(parse_range(Some("bytes=0-9"), 100), partial(0, 9));
        assert_eq!(parse_range(Some("bytes=90-"), 100), partial(90, 99));
        assert_eq!(parse_range(Some("bytes=50-500"), 100), partial(50, 99));
    }

    #[test]
    fn suffix_ranges() {
        assert_eq!(parse_range(Some("bytes=-10"), 100), partial(90, 99));
        assert_eq!(parse_range(Some("bytes=-500"), 100), partial(0, 99));
    }

    #[test]
    fn unsatisfiable_ranges() {
        assert_eq!(parse_range(Some("bytes=100-"), 100), RangeRequest::Unsatisfiable);
        assert_eq!(parse_range(Some("bytes=-0"), 100), RangeRequest::Unsatisfiable);
        assert_eq!(parse_range(Some("bytes=0-"), 0), RangeRequest::Unsatisfiable);
    }
}
