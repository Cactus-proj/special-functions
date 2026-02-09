//! # Faddeeva-sys
//!
//! Rust FFI bindings to the [Faddeeva Package](http://ab-initio.mit.edu/Faddeeva),
//! which computes the complex error functions.
//!
//! This crate provides low-level unsafe bindings to the C functions.
//!
//! ## Example
//!
//! ```rust
//! use num_complex::Complex;
//! use faddeeva_sys::Faddeeva_w;
//!
//! let z = Complex::new(0.0, 0.0);
//! unsafe {
//!     let res = Faddeeva_w(z, 0.0);
//!     println!("w(0) = {}", res);
//! }
//! ```

use std::ffi::c_double;

use num_complex::Complex;

unsafe extern "C" {
    /// Compute `w(z) = exp(-z^2) erfc(-iz)`.
    /// Faddeeva function, scaled complex error function.
    pub fn Faddeeva_w(z: Complex<c_double>, relerr: c_double) -> Complex<c_double>;
    /// Compute special-case for faddeeva function `Im[w(x)]` of real `x`.
    pub fn Faddeeva_w_im(x: c_double) -> c_double;

    /// Compute `erfcx(z) = exp(z^2) erfc(z)`.
    pub fn Faddeeva_erfcx(z: Complex<c_double>, relerr: c_double) -> Complex<c_double>;
    /// Compute `erfcx(z) = exp(z^2) erfc(z)` for real x.
    pub fn Faddeeva_erfcx_re(x: c_double) -> c_double;

    /// Compute `erf(z)`, the error function of complex arguments.
    pub fn Faddeeva_erf(z: Complex<c_double>, relerr: c_double) -> Complex<c_double>;
    /// Compute `erf(z)`, the error function for real x.
    pub fn Faddeeva_erf_re(x: c_double) -> c_double;

    /// Compute `erfi(z) = -i erf(iz)`, the imaginary error function.
    pub fn Faddeeva_erfi(z: Complex<c_double>, relerr: c_double) -> Complex<c_double>;
    /// Compute `erfi(z) = -i erf(iz)`,
    /// the imaginary error function for real x.
    pub fn Faddeeva_erfi_re(x: c_double) -> c_double;

    /// Compute `erfc(z) = 1 - erf(z)`, the complementary error function.
    pub fn Faddeeva_erfc(z: Complex<c_double>, relerr: c_double) -> Complex<c_double>;
    /// Compute `erfc(z) = 1 - erf(z)`,
    /// the complementary error function for real x.
    pub fn Faddeeva_erfc_re(x: c_double) -> c_double;

    /// Compute `dawson(z) = sqrt(pi)/2 * exp(-z^2) * erfi(z)`
    pub fn Faddeeva_Dawson(z: Complex<c_double>, relerr: c_double) -> Complex<c_double>;
    /// Compute `dawson(z) = sqrt(pi)/2 * exp(-z^2) * erfi(z)` for real x.
    pub fn Faddeeva_Dawson_re(x: c_double) -> c_double;
}
