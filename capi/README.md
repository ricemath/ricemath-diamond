# C library

The C API is documented in [the C guide](../docs/c-api.md).

## Number types

The plain function uses `double`. The `_f32` form takes and returns `float`
(including float entries in arrays and structures). Use `_ratio` for real inputs
written as `rm_ratio { int64_t num; int64_t den; }`. A zero denominator is an error.
Use `_i64` for integer real inputs. An `int32_t` enters `_i64` without loss.
C silently converts `int64_t` to `double`, even above 2^53; these forms reject
an integer that double cannot represent exactly, including 2^53 + 1.
Ratios that reduce to such integers are also rejected. Other ratios round once.

All ratio forms in the current index are marked `rounded`: their result is
`double`, or the existing whole-number output for a count. There is no exact
ratio-result formula in the current index. Integer forms have the same output
type as ratio forms. The generator rejects an unsupported exact-result row
rather than silently giving a rounded result.

```c
double plain, ratio, integer;
float single;
rm_diamond_depolarizing_diamond(2, 0.0, 1.0, &plain, NULL);
rm_diamond_depolarizing_diamond_f32(2, 0.0f, 1.0f, &single, NULL);
rm_diamond_depolarizing_diamond_ratio(2, (rm_ratio){0, 1},
                                    (rm_ratio){1, 1}, &ratio, NULL);
rm_diamond_depolarizing_diamond_i64(2, 0, 1, &integer, NULL);
/* plain = 1.5, single = 1.5, ratio = 1.5, integer = 1.5 */
```

Real input lists use caller-owned arrays of ratios or integers. The library
converts at most 256 entries per list in stack storage and allocates nothing.
All pointer and error-detail rules of the plain functions apply. Outputs stay
unchanged on error. Complex inputs retain their present floating representation;
there is no C complex-ratio structure. Forms marked `-` in the shared index add
no new name. The existing Weyl Choi f32 export is retained for compatibility.

The following index forms have no matching C binding. This table names only
exceptions; it does not repeat the function reference.

| Function | Form | Reason |
| --- | --- | --- |
| `depolarizing_diamond_batch` | `_f32` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `depolarizing_diamond_batch` | `_ratio` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `depolarizing_diamond_batch` | `_i64` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `dephasing_diamond_batch` | `_f32` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `dephasing_diamond_batch` | `_ratio` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `dephasing_diamond_batch` | `_i64` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `depolarizing_discrimination_batch` | `_f32` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `depolarizing_discrimination_batch` | `_ratio` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `depolarizing_discrimination_batch` | `_i64` | The present C API has no batch result-array binding; use scalar calls without allocation. |
| `unitary_discrimination_qubit` | `_ratio` | The present binding takes complex structures; no exact complex layout exists. |
| `unitary_discrimination_qubit` | `_i64` | The present binding takes complex structures; no exact complex layout exists. |
| `helstrom_success` | `_ratio` | The present binding takes complex structures; no exact complex layout exists. |
| `helstrom_success` | `_i64` | The present binding takes complex structures; no exact complex layout exists. |
| `schatten_norm` | `_ratio` | The present binding takes complex structures; no exact complex layout exists. |
| `schatten_norm` | `_i64` | The present binding takes complex structures; no exact complex layout exists. |
