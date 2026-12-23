use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap};

use memchr::memchr;
use rayon::prelude::*;
use rust_appendix_lab::data::{ImportError, Limits, summarize};

type Totals<'a> = HashMap<&'a str, u64>;

pub fn borrowed(input: &str, limits: Limits) -> Result<BTreeMap<String, u64>, ImportError> {
    finish(partial(input, limits), input, limits)
}

pub fn parallel(input: &str, limits: Limits) -> Result<BTreeMap<String, u64>, ImportError> {
    let pieces = rayon::current_num_threads() * 4;
    let totals = split_lines(input, pieces)
        .into_par_iter()
        .map(|piece| partial(piece, limits))
        .reduce(|| Some(Totals::new()), merge);
    finish(totals, input, limits)
}

fn finish(
    totals: Option<Totals<'_>>,
    input: &str,
    limits: Limits,
) -> Result<BTreeMap<String, u64>, ImportError> {
    match totals {
        Some(totals) if fits(input, &totals, limits) => Ok(totals
            .into_iter()
            .map(|(name, quantity)| (name.to_owned(), quantity))
            .collect()),
        _ => summarize(input.as_bytes(), limits),
    }
}

fn fits(input: &str, totals: &Totals<'_>, limits: Limits) -> bool {
    limits.line_bytes > 0
        && limits.total_bytes > 0
        && limits.distinct_items > 0
        && u64::try_from(input.len()).is_ok_and(|bytes| bytes <= limits.total_bytes)
        && totals.len() <= limits.distinct_items
}

fn partial(input: &str, limits: Limits) -> Option<Totals<'_>> {
    let mut totals = Totals::new();
    for line in input.split_inclusive('\n') {
        if line.len() > limits.line_bytes {
            return None;
        }
        let (name, quantity) = borrowed_record(line)?;
        add(&mut totals, name, quantity)?;
    }
    Some(totals)
}

fn borrowed_record(line: &str) -> Option<(&str, u64)> {
    let line = line.strip_suffix('\n').unwrap_or(line);
    let line = line.strip_suffix('\r').unwrap_or(line);
    let comma = memchr(b',', line.as_bytes())?;
    let (name, quantity) = (line[..comma].trim(), line[comma + 1..].trim());
    if name.is_empty() || name.len() > 64 || name.chars().any(char::is_control) {
        return None;
    }
    Some((name, quantity.parse().ok()?))
}

fn add<'a>(totals: &mut Totals<'a>, name: &'a str, quantity: u64) -> Option<()> {
    match totals.entry(name) {
        Entry::Occupied(mut entry) => {
            *entry.get_mut() = entry.get().checked_add(quantity)?;
        }
        Entry::Vacant(entry) => {
            entry.insert(quantity);
        }
    }
    Some(())
}

fn merge<'a>(left: Option<Totals<'a>>, right: Option<Totals<'a>>) -> Option<Totals<'a>> {
    let (mut large, mut small) = (left?, right?);
    if large.len() < small.len() {
        std::mem::swap(&mut large, &mut small);
    }
    for (name, quantity) in small {
        add(&mut large, name, quantity)?;
    }
    Some(large)
}

pub fn split_lines(input: &str, pieces: usize) -> Vec<&str> {
    let size = input.len().div_ceil(pieces.max(1)).max(1);
    let mut result = Vec::new();
    let mut rest = input;
    while rest.len() > size {
        let Some(newline) = memchr(b'\n', &rest.as_bytes()[size - 1..]) else {
            break;
        };
        let (piece, tail) = rest.split_at(size + newline);
        result.push(piece);
        rest = tail;
    }
    if !rest.is_empty() {
        result.push(rest);
    }
    result
}

pub fn baseline(input: &str, limits: Limits) -> Result<BTreeMap<String, u64>, ImportError> {
    summarize(input.as_bytes(), limits)
}
