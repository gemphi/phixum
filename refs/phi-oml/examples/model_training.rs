//! Model training example.
//!
//! Demonstrates creating training tensors, building a simple neural network
//! with layers, and running a forward pass through the network.
//!
//! Requires the `training` feature: `cargo run --example model_training --features training`

#[cfg(feature = "training")]
fn main() {
    use phi_ml::training::{ActivationType, Layer, Tensor};

    println!("=== phi-ml Training Graph Example ===\n");

    // Create input tensor: batch of 2 samples, each with 4 features
    let input = Tensor::new(vec![1.0, 0.5, -0.3, 0.8, -0.2, 1.2, 0.4, -0.6], vec![2, 4])
        .expect("Failed to create input tensor");
    println!("Input tensor: shape={:?}", input.shape());
    println!("  data: {:?}\n", input.data());

    // Build a simple network: FC(4→8) → ReLU → FC(8→3) → Softmax
    let fc1 = Layer::fully_connected(4, 8).expect("Failed to create FC layer 1");
    let relu = Layer::activation(ActivationType::ReLU);
    let fc2 = Layer::fully_connected(8, 3).expect("Failed to create FC layer 2");
    let softmax = Layer::softmax(1);

    println!("Network architecture:");
    println!("  FullyConnected(4 → 8)");
    println!("  ReLU");
    println!("  FullyConnected(8 → 3)");
    println!("  Softmax(dim=1)\n");

    // Forward pass
    let h1 = fc1.forward(&input).expect("FC1 forward failed");
    println!("After FC1: shape={:?}", h1.shape());

    let h2 = relu.forward(&h1).expect("ReLU forward failed");
    println!("After ReLU: shape={:?}", h2.shape());

    let h3 = fc2.forward(&h2).expect("FC2 forward failed");
    println!("After FC2: shape={:?}", h3.shape());

    let output = softmax.forward(&h3).expect("Softmax forward failed");
    println!("After Softmax: shape={:?}", output.shape());
    println!("\nOutput probabilities:");
    for batch in 0..2 {
        let start = batch * 3;
        let probs = &output.data()[start..start + 3];
        let sum: f32 = probs.iter().sum();
        println!(
            "  Sample {}: [{:.4}, {:.4}, {:.4}] (sum={:.4})",
            batch, probs[0], probs[1], probs[2], sum
        );
    }

    // Demonstrate tensor operations
    println!("\n--- Tensor Operations ---\n");

    let a = Tensor::new(vec![1.0, 2.0, 3.0, 4.0], vec![2, 2]).expect("Failed to create tensor A");
    let b = Tensor::new(vec![5.0, 6.0, 7.0, 8.0], vec![2, 2]).expect("Failed to create tensor B");

    let sum = a.add(&b).expect("Add failed");
    println!("A + B = {:?}", sum.data());

    let product = a.matmul(&b).expect("Matmul failed");
    println!("A @ B = {:?} (shape={:?})", product.data(), product.shape());

    // Demonstrate gradient tracking
    let x = Tensor::new(vec![1.0, 2.0, 3.0], vec![3])
        .expect("Failed to create tensor")
        .with_grad();
    println!("\nGradient-tracked tensor:");
    println!("  data: {:?}", x.data());
    println!("  requires_grad: {}", x.requires_grad());
    println!("  grad: {:?}", x.grad());
}

#[cfg(not(feature = "training"))]
fn main() {
    println!("This example requires the 'training' feature.");
    println!("Run with: cargo run --example model_training --features training");
}
