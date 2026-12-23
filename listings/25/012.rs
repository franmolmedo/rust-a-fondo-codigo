mod percentages {
    pub struct Percentage(u8);
}

fn main() {
    let p = percentages::Percentage(150);
}
// error[E0603]: tuple struct constructor `Percentage` is private
