use std::ffi::c_double;
use num_complex::Complex;

unsafe extern "C" {
    /// Compute `erf(z)`, the error function of complex arguments.
    ///
    /// `extern double complex Faddeeva_erf(double complex z, double relerr);`
    pub fn Faddeeva_erf(z: Complex<c_double>, relerr: c_double) -> Complex<c_double>;

    /// Compute `erf(z)`, the error function for real x.
    ///
    /// `extern double Faddeeva_erf_re(double x);`
    pub fn Faddeeva_erf_re(x: c_double) -> c_double;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_erf() {
        let z = Complex::new(0.0, 0.0);
        unsafe {
            let res = Faddeeva_erf(z, 0.0);
            println!("erf(0) = {} + {}i", res.re, res.im);
            // erf(0) = 0
            assert!(res.re.abs() < 1e-10);
            assert!(res.im.abs() < 1e-10);
        }
    }

    #[test]
    fn test_erf_re() {
        let x = 0.0;
        unsafe {
            let res = Faddeeva_erf_re(x);
            println!("erf_re(0) = {}", res);
            assert!(res.abs() < 1e-10);
        }
    }

}
