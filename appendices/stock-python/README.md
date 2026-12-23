# Stock Python

The Python extension module of Appendix M, for CPython 3.11 or later. Activate
a virtual environment and run these commands from this directory:

```console
python -m pip install "maturin>=1.9,<2"
maturin develop --locked
python tests/test_inventory.py
```

This package is outside the parent workspace and has its own `Cargo.lock`.

Code: MIT. Author: Francisco M. Olmedo Bueno. Developed with AI assistance.
