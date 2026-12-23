use std::collections::BTreeMap;

use rust_appendix_lab::data::{ImportError, Limits};
use stock_perf::lines;
use stock_perf::sample::inventory;
use stock_perf::totals::{baseline, borrowed, parallel, split_lines};

type Import = fn(&str, Limits) -> Result<BTreeMap<String, u64>, ImportError>;

const LARGE: Limits = Limits {
    line_bytes: 256,
    total_bytes: 64 * 1024 * 1024,
    distinct_items: 10_000,
};

fn describe(
    result: Result<BTreeMap<String, u64>, ImportError>,
) -> Result<BTreeMap<String, u64>, String> {
    result.map_err(|error| error.to_string())
}

fn assert_equivalent(input: &str, limits: Limits) {
    let expected = describe(baseline(input, limits));
    for import in [borrowed as Import, parallel] {
        assert_eq!(describe(import(input, limits)), expected, "{:.80}", input);
    }
}

#[test]
fn valid_inputs_give_the_same_totals() {
    for input in [
        "",
        "cable,7",
        "cable,7\r\ncafé , +1\ncable,2\n",
        &inventory(20_000, 700),
    ] {
        assert!(baseline(input, LARGE).is_ok());
        assert_equivalent(input, LARGE);
    }
}

#[test]
fn invalid_inputs_give_the_same_error() {
    let mut late = inventory(5_000, 50);
    late.push_str("cable,x\n,1\n");
    let overflow = format!("cable,{}\ntuerca,1\ncable,1\n", u64::MAX);
    for input in [
        "cable",
        ",1",
        "a,1,2",
        "a\tb,1",
        "a,-1",
        "a,1\n\nb,1\n",
        &late,
        &overflow,
    ] {
        assert!(baseline(input, LARGE).is_err());
        assert_equivalent(input, LARGE);
    }
}

#[test]
fn limits_are_still_respected() {
    let input = inventory(500, 50);
    for limits in [
        Limits {
            line_bytes: 5,
            ..LARGE
        },
        Limits {
            total_bytes: 100,
            ..LARGE
        },
        Limits {
            distinct_items: 3,
            ..LARGE
        },
        Limits {
            distinct_items: 0,
            ..LARGE
        },
    ] {
        assert!(baseline(&input, limits).is_err());
        assert_equivalent(&input, limits);
    }
}

#[test]
fn pieces_end_at_line_boundaries_and_lose_nothing() {
    let input = "a,1\nbbbbbbbbbbbb,2\nñ,3\nc,4";
    for pieces in 0..40 {
        let result = split_lines(input, pieces);
        assert_eq!(result.concat(), input);
        for piece in &result[..result.len() - 1] {
            assert!(piece.ends_with('\n'));
        }
    }
}

#[test]
fn every_line_counter_agrees() {
    let text = inventory(200, 20);
    for length in 0..130 {
        let bytes = &text.as_bytes()[length / 3..length / 3 + length];
        let expected = lines::scalar(bytes);
        assert_eq!(lines::library(bytes), expected);
        assert_eq!(lines::detected(bytes), expected);
    }
}
