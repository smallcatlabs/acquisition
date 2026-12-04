//! Another program than `reader_a`: other code, another name, another
//! hash. Only the signing identifier is shared.

fn main() {
    let other: Vec<u64> = (1..=7).map(|n| n * 2_654_435_761).collect();
    if std::env::var_os("KCPROBE_SAY").is_some() {
        println!("reader_b is not reader_a: {other:?}");
    }
    kcprobe::run("reader_b");
}
