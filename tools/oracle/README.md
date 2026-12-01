# tools/oracle

Python tools that make the fixtures. They need mpmath and numpy: the oracle environment
`ricemath-oracles` of the owner's machine has them. The gate does not run them; it checks their output
with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The oracle: route O (the definition of each function in mpmath at 60 digits, `eighe` for Hermitian eigen decompositions, the arc rule, index sums), route S (an independent mpmath calculation: the general eigen routine, singular values, products in place of index sums, the Pauli transfer matrix, a search over directions, the check that the Choi bounds of a Pauli-diagonal map meet) and route X (numpy in float64). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs (the Jacobi method of `src/eigen.rs` and the arc rule of `src/unitary.rs` step by step). It sets the tolerance factor `k` of each row. It is not code under test. |
| `gen_fixtures.py` | The inputs (exact channels, structured and seeded random matrices, all f32 values), the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when a route finds a broken claim of the theory, when the mirror gives no finite value where the oracle has one, or when the mirror misses the error of a state check. |

Run from the repository root (about 20 seconds):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
