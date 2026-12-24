//! Hub prices, decoded from an invented day-ahead file. Offline: `cargo run --example showcase`.

use spp::parse_lmp_csv;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let prices = parse_lmp_csv(include_bytes!("../tests/fixtures/da_lmp_by_location.csv"))?;
    println!("SPP day-ahead hub prices, $/MWh");
    println!(
        "{:<17} {:<14} {:>8} {:>10} {:>8}",
        "interval end", "hub", "LMP", "congestion", "losses"
    );
    for p in prices.iter().filter(|p| p.is_hub()).take(9) {
        println!(
            "{:<17} {:<14} {:>8.2} {:>10.2} {:>8.2}",
            p.interval_end.format("%Y-%m-%d %H:%M"),
            p.settlement_location,
            p.lmp,
            p.mcc.unwrap_or_default(),
            p.mlc.unwrap_or_default(),
        );
    }
    Ok(())
}
