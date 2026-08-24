//! Flow field visualization setup example.
//!
//! Demonstrates creating a FlowField, updating velocities at various positions,
//! and printing the classified states and colors for each cell.

use phi_ml::phifly::{FlowField, FlowVectorState};

fn main() {
    // Create a small flow field for demonstration
    let mut field = FlowField::new(8, 8);
    println!(
        "Flow field created: {}x{} ({} cells)",
        field.width,
        field.height,
        field.vectors.len()
    );

    // Simulate velocity updates across the field
    // Left side: objects moving away
    for y in 0..8 {
        field.update_velocity(0, y, -0.3);
        field.update_velocity(1, y, -0.2);
    }

    // Center: approaching objects at varying speeds
    for y in 0..8 {
        let velocity = 0.2 + (y as f32) * 0.1;
        field.update_velocity(3, y, velocity);
        field.update_velocity(4, y, velocity);
    }

    // Right side: critical zone
    for y in 0..8 {
        field.update_velocity(6, y, 0.9);
        field.update_velocity(7, y, 1.2);
    }

    // Print the flow field state
    println!("\nFlow field states (row by row):");
    println!("{:-<60}", "");
    for y in 0..field.height {
        print!("Row {}: ", y);
        for x in 0..field.width {
            let v = field.get(x, y).unwrap();
            let symbol = match v.state {
                FlowVectorState::Stationary => '.',
                FlowVectorState::MovingAway => '<',
                FlowVectorState::Approaching(_) => '>',
                FlowVectorState::Critical => '!',
                _ => '?',
            };
            print!("{} ", symbol);
        }
        println!();
    }

    println!("\nLegend: . = Stationary, < = MovingAway, > = Approaching, ! = Critical");

    // Print color values for a sample row
    println!("\nColor values for row 4:");
    for x in 0..field.width {
        let v = field.get(x, 4).unwrap();
        println!(
            "  ({}, {}): vel={:.2} state={:?} color=({:.2}, {:.2}, {:.2})",
            x, 4, v.velocity, v.state, v.color.x, v.color.y, v.color.z
        );
    }

    // Count cells by state
    let mut stationary = 0;
    let mut moving_away = 0;
    let mut approaching = 0;
    let mut critical = 0;

    for v in &field.vectors {
        match v.state {
            FlowVectorState::Stationary => stationary += 1,
            FlowVectorState::MovingAway => moving_away += 1,
            FlowVectorState::Approaching(_) => approaching += 1,
            FlowVectorState::Critical => critical += 1,
            _ => {}
        }
    }

    println!("\nField summary:");
    println!("  Stationary: {} cells", stationary);
    println!("  Moving away: {} cells", moving_away);
    println!("  Approaching: {} cells", approaching);
    println!("  Critical: {} cells", critical);
}
