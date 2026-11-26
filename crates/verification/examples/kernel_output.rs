//! Print what the Rust kernel prints for a scenario file, the other half of `strata_model <file>`.
//! Run: `cargo run -p strata-verification --example kernel_output -- <scenarios file>`.

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: kernel_output <scenarios file>");
    let text = std::fs::read_to_string(&path).expect("read the scenario file");
    print!(
        "{}",
        strata_verification::lean::kernel_output(&text.replace("\r\n", "\n"))
    );
}
