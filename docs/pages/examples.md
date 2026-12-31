# Worked examples

These examples show the library in daily work. Each one gives its inputs, its printed result and what the result means.

## Check a gate phase drift of 0.1 radian

A reference gate has phase 0 rad on the second basis state. The gate under test has phase 0.1 rad (radians) on that state.
The gate is the same on the first basis state. The diamond distance gives the worst-case error between the two gates.

```rust
use ricemath_diamond::unitary_diamond_from_phases;
let phases = [0.0_f64, 0.1];
let distance = unitary_diamond_from_phases(&phases)?;
println!("{distance:.6}");
```

```python
import pyrmathdiamond as diamond
distance = diamond.unitary_diamond_from_phases([0.0, 0.1])
print(f"{distance:.6f}")
```

```text
0.099958
```

The distance is 0.099958, which passes a limit of 0.1 only just. A tighter limit fails this gate.

## Compare two states by the size of their difference

Two states differ by a matrix with diagonal entries 0.6 and -0.6. The matrix is dimensionless, because each entry is a state weight.
The trace norm adds the absolute values of the eigenvalues of this difference.

```rust
use ricemath_diamond::{Complex, trace_norm};
let zero = Complex::<f64>::zero();
let difference = [Complex::new(0.6, 0.0), zero, zero, Complex::new(-0.6, 0.0)];
let norm = trace_norm(2, &difference)?;
println!("{norm:.6}");
```

```python
import pyrmathdiamond as diamond
norm = diamond.trace_norm(2, [0.6, 0, 0, -0.6])
print(f"{norm:.6f}")
```

```text
1.200000
```

The trace norm is 1.200000. A larger trace norm means that the two states are easier to tell apart.

## Find the best chance to name the right state

A test has two candidate states. The first state is rho, with weights 0.9 and 0.1. The second state is sigma, with weights 0.1 and 0.9.
Before the test, each state has the same chance, a prior of 0.5 (a probability, no unit).

```rust
use ricemath_diamond::{Complex, helstrom_success};
let zero = Complex::<f64>::zero();
let rho = [Complex::new(0.9, 0.0), zero, zero, Complex::new(0.1, 0.0)];
let sigma = [Complex::new(0.1, 0.0), zero, zero, Complex::new(0.9, 0.0)];
let success = helstrom_success(2, 0.5, &rho, &sigma)?;
println!("{success:.6}");
```

```python
import pyrmathdiamond as diamond
success = diamond.helstrom_success(2, 0.5, [0.9, 0, 0, 0.1], [0.1, 0, 0, 0.9])
print(f"{success:.6f}")
```

```text
0.900000
```

The best success probability is 0.900000. With this test, you name the right state in 9 of 10 tries at best.
