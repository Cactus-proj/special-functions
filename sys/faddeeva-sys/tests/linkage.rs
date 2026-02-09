use faddeeva_sys::*;
use num_complex::Complex;

#[test]
fn test_w() {
    let z = Complex::new(0.0, 0.0);
    unsafe {
        let w = Faddeeva_w(z, 0.0);
        println!("w(0) = {} + {}i", w.re, w.im);
        // w(0) = 1
        assert!((w.re - 1.0).abs() < 1e-10);
        assert!(w.im.abs() < 1e-10);
    }
}

#[test]
fn test_w_im() {
    let x = 0.0;
    unsafe {
        let w_im = Faddeeva_w_im(x);
        println!("Im[w(0)] = {}", w_im);
        // Im[w(0)] = 0
        assert!(w_im.abs() < 1e-10);
    }
}

#[test]
fn test_erfcx() {
    let z = Complex::new(0.0, 0.0);
    unsafe {
        let res = Faddeeva_erfcx(z, 0.0);
        println!("erfcx(0) = {} + {}i", res.re, res.im);
        // erfcx(0) = exp(0)*erfc(0) = 1
        assert!((res.re - 1.0).abs() < 1e-10);
    }
}

#[test]
fn test_erfcx_re() {
    let x = 0.0;
    unsafe {
        let res = Faddeeva_erfcx_re(x);
        println!("erfcx_re(0) = {}", res);
        // erfcx_re(0) = exp(0)*erfc(0) = 1
        assert!((res - 1.0).abs() < 1e-10);
    }
}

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
        // erf_re(0) = 0
        assert!(res.abs() < 1e-10);
    }
}

#[test]
fn test_erfi() {
    let z = Complex::new(0.0, 0.0);
    unsafe {
        let res = Faddeeva_erfi(z, 0.0);
        println!("erfi(0) = {} + {}i", res.re, res.im);
        // erfi(0) = -i erf(0) = 0
        assert!(res.re.abs() < 1e-10);
        assert!(res.im.abs() < 1e-10);
    }
}

#[test]
fn test_erfi_re() {
    let x = 0.0;
    unsafe {
        let res = Faddeeva_erfi_re(x);
        println!("erfi_re(0) = {}", res);
        // erfi_re(0) = -i erf(0) = 0
        assert!(res.abs() < 1e-10);
    }
}

#[test]
fn test_erfc() {
    let z = Complex::new(0.0, 0.0);
    unsafe {
        let res = Faddeeva_erfc(z, 0.0);
        println!("erfc(0) = {} + {}i", res.re, res.im);
        // erfc(0) = 1
        assert!((res.re - 1.0).abs() < 1e-10);
    }
}

#[test]
fn test_erfc_re() {
    let x = 0.0;
    unsafe {
        let res = Faddeeva_erfc_re(x);
        println!("erfc_re(0) = {}", res);
        // erfc_re(0) = 1 - erf(0) = 1
        assert!((res - 1.0).abs() < 1e-10);
    }
}

#[test]
fn test_dawson() {
    let z = Complex::new(0.0, 0.0);
    unsafe {
        let res = Faddeeva_Dawson(z, 0.0);
        println!("dawson(0) = {} + {}i", res.re, res.im);
        // dawson(0) = 0
        assert!(res.re.abs() < 1e-10);
    }
}

#[test]
fn test_dawson_re() {
    let x = 0.0;
    unsafe {
        let res = Faddeeva_Dawson_re(x);
        println!("dawson_re(0) = {}", res);
        // dawson_re(0) = 0
        assert!(res.abs() < 1e-10);
    }
}
