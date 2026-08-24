# Custom Volatility & Technical Indicators

This guide explains how to implement custom streaming indicators with constant $O(1)$ memory and time complexity.

---

## 1. Indicator Design Principles

1. **Stateful Streaming**: Indicators maintain running sums or moving averages rather than recomputing over full historical buffers on each tick.
2. **Zero Allocation**: Do not allocate new vectors or strings on the `update()` method.

---

## 2. Implementing a Custom Indicator

```rust
pub struct SimpleMovingAverage {
    period: usize,
    buffer: Vec<f64>,
    sum: f64,
}

impl SimpleMovingAverage {
    pub fn new(period: usize) -> Self {
        Self {
            period,
            buffer: Vec::with_capacity(period),
            sum: 0.0,
        }
    }

    pub fn update(&mut self, price: f64) -> Option<f64> {
        if self.buffer.len() == self.period {
            self.sum -= self.buffer.remove(0);
        }
        self.buffer.push(price);
        self.sum += price;

        if self.buffer.len() == self.period {
            Some(self.sum / self.period as f64)
        } else {
            None
        }
    }
}
```
