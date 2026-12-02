//! Weyl channel oracle replay and exact-distance properties.
#[cfg(test)]
mod common;
use ricemath_diamond::pauli::{dephasing_diamond, weyl_channel_choi, weyl_channel_diamond};
#[test]
fn identity_dimension() {
    assert!(common::close(weyl_channel_diamond(1, &[1.0], &[1.0]).unwrap(), 0.0, 0.0));
    assert!(common::close(dephasing_diamond(1, 0.0, 1.0).unwrap(), 0.0, 0.0));
    let mut out = common::zeros::<f64>(1);
    weyl_channel_choi(1, &[1.0], &mut out).unwrap();
    assert!(common::close(out[0].re, 1.0, 0.0));
}
