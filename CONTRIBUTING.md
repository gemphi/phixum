# Contributing to phixum

Thank you for your interest in contributing to phixum! This document provides guidelines and standards for contributing to the project.

## Development Setup

```bash
# Clone the repository
git clone https://github.com/phixum/phixum.git
cd phixum

# Install Rust (if not already installed)
rustup install stable
rustup component add rustfmt clippy

# Install cargo tools
cargo install cargo-tarpaulin  # For coverage
cargo install cargo-audit      # For security audit

# Build the project
cargo build --release

# Run tests
cargo test --workspace
```

## Code Standards

### File Size

**All files must be under 200 lines of code.** This keeps modules focused and reviewable.

```bash
# Check file sizes
find crates -name "*.rs" -exec wc -l {} + | sort -n | tail -20
```

### Formatting

All code must pass `cargo fmt`:

```bash
cargo fmt --all -- --check
```

### Linting

All code must pass `cargo clippy` with zero warnings:

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

### Documentation

Every public function and type must have a doc comment:

```rust
/// Computes Black-Scholes Greeks for an option.
///
/// # Arguments
/// * `s` - Spot price
/// * `k` - Strike price
/// * `t` - Time to expiry in years
/// * `r` - Risk-free rate
/// * `b` - Cost of carry
/// * `vol` - Implied volatility
/// * `is_call` - true for call, false for put
///
/// # Returns
/// `BlackScholesGreeksResult` containing price and all Greeks
///
/// # Examples
/// ```
/// let result = compute_greeks(100.0, 100.0, 1.0, 0.05, 0.02, 0.20, true);
/// assert!(result.price > 0.0);
/// ```
pub fn compute_greeks(s: f64, k: f64, t: f64, r: f64, b: f64, vol: f64, is_call: bool) -> BlackScholesGreeksResult {
    // ...
}
```

### Design Comments

Every non-obvious design decision must have an inline comment:

```rust
// f32 hot-path: 4x faster than f64 per nautilus benchmark,
// <1e-4 error acceptable for quoting but not for risk
let result = compute_greeks::<f32>(...);
```

### Testing

#### Unit Tests

Place tests inline at the bottom of each file:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_greeks_call() {
        let result = compute_greeks(100.0, 100.0, 1.0, 0.05, 0.0, 0.20, true);
        assert!(result.price > 0.0);
        assert!(result.delta > 0.0 && result.delta < 1.0);
    }
}
```

#### Property-Based Tests

Use `proptest` for algebraic properties:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_greeks_add_commutative(a in greeks_strategy(), b in greeks_strategy()) {
        prop_assert_eq!(a + b, b + a);
    }
}
```

#### Coverage

Aim for 80%+ line coverage per crate:

```bash
cargo tarpaulin --workspace --out Html
open tarpaulin-report.html
```

## Commit Messages

Follow conventional commits:

```
<type>(<scope>): <description>

[optional body]

[optional footer]
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation only
- `style`: Formatting, no code change
- `refactor`: Code restructuring
- `test`: Adding tests
- `chore`: Maintenance tasks

Examples:
```
feat(pricing): add f32 fast path for Greeks computation

fix(risk): prevent double-spend in collateral check

docs(architecture): document ArcSwap concurrency model
```

## Pull Request Process

1. **Create a branch**: `git checkout -b feature/your-feature-name`
2. **Make changes**: Follow code standards above
3. **Run checks**: `cargo fmt && cargo clippy && cargo test`
4. **Update docs**: If changing public API, update ARCHITECTURE.md
5. **Push and PR**: Create PR with description of changes
6. **CI must pass**: GitHub Actions will run full test suite
7. **Code review**: At least one maintainer approval required

## Architecture Decisions

Before making significant architectural changes:

1. Open an issue describing the problem and proposed solution
2. Reference the `.kiro/specs/phixum/design.md` for existing patterns
3. Consider:
   - Does this follow Diem/Nautilus patterns?
   - Does it maintain lock-free reads on hot path?
   - Does it keep files under 200 lines?

## Crate Structure

When adding new functionality:

1. **Prefer new modules over large files**: Split at 200 lines
2. **Keep crate boundaries clear**: No circular dependencies
3. **Update crate graph**: Document new dependencies in ARCHITECTURE.md
4. **Add tests**: Every new module needs tests.rs or inline tests

## Performance Guidelines

### Hot Path (Quote Generation)

- **No heap allocation**: Pre-allocate buffers, use `SmallVec`
- **No locks**: Use `ArcSwap`, channels, or atomics
- **No syscalls**: Batch I/O, use async for network
- **No floating point division**: Prefer multiplication by inverse

### Warm Path (Risk Check)

- **Minimal locking**: `InfallibleMutex` for short critical sections only
- **Cache-friendly**: Keep hot data contiguous

### Cold Path (Config Reload)

- **Full locks acceptable**: `InfallibleRwLock` for rare mutations
- **Validation**: Fail fast with structured errors

## Security

- **Never log secrets**: API keys, passwords
- **Use Secrets Manager**: For production credentials
- **Validate all inputs**: Panic on invariant violation, structured error on user input
- **Least privilege**: IAM roles with minimal permissions

## Questions?

- Open an issue for bugs or feature requests
- Join discussions for architecture questions
- Check ARCHITECTURE.md for design rationale

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
