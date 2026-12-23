use std::fmt::Write;

pub fn inventory(records: usize, items: usize) -> String {
    let mut text = String::new();
    let mut state = 42_u64;
    for _ in 0..records {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let item = (state >> 33) % items.max(1) as u64;
        let quantity = (state >> 20) % 1_000;
        writeln!(text, "item-{item:05},{quantity}").expect("writing to a String cannot fail");
    }
    text
}
