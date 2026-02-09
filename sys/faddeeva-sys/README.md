# faddeeva-sys

Rust FFI bindings to the [Faddeeva Package](http://ab-initio.mit.edu/Faddeeva),
which computes the complex error functions.

This package provides:

- `w(z)`: Faddeeva function
- `erf(z)`: Error function
- `erfc(z)`: Complementary error function
- `erfi(z)`: Imaginary error function
- `erfcx(z)`: Scaled complementary error function
- `dawson(z)`: Dawson function

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
faddeeva-sys = "0.1"
num-complex = "0.4"
```

## License

```rust
// SPDX-License-Identifier: MIT
```

NOTE:
[The Faddeeva Package](http://ab-initio.mit.edu/faddeeva/)
is licensed under the MIT License.
