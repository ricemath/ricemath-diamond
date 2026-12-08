# pyrmathdiamond

Python package of the `ricemath-diamond` Rust crate: diamond-norm distances and
discrimination of quantum channels. The wheel holds the crate's C library and
calls it through standard-library `ctypes`; it has no runtime dependency.

```sh
pip install pyrmathdiamond
```

```python
import pyrmathdiamond
```

See `docs/python.md` of the repository for the API.
