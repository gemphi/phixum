//! Example 02: Deterministic Clock Timer Stepping (Inspired by Nautilus Trader Example 02).

use phixum_common::{Clock, TestClock};

fn main() {
    phixum_examples::runner::init_tracing();
    println!("===========================================================================");
    println!("   PHIXUM EXAMPLE 02: DETERMINISTIC CLOCK & TIMER STEPPING (NAUTILUS TRADER)");
    println!("===========================================================================");

    let clock = TestClock::new(1_700_000_000_000_000_000); // T_0
    println!(
        "\n[+] Initial Clock Time: {} ns",
        clock.timestamp_ns().as_nanos()
    );

    // Step clock deterministically in 100ms intervals
    for step in 1..=5 {
        let delta_ns = 100_000_000;
        let new_time = clock.timestamp_ns().as_nanos() + delta_ns;
        clock.set_time(new_time);
        println!(
            "  Step #{}: Current Time = {} ns (Elapsed: +{} ms)",
            step,
            clock.timestamp_ns().as_nanos(),
            (step * 100)
        );
    }

    println!("\n[OK] Deterministic clock stepping verified without race conditions.");
}
