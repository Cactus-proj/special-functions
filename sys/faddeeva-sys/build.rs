fn main() {
    let src_dir = "openspecfun/Faddeeva";

    println!("cargo:rerun-if-changed={}/Faddeeva.c", src_dir);
    println!("cargo:rerun-if-changed={}/Faddeeva.cc", src_dir);
    println!("cargo:rerun-if-changed={}/Faddeeva.h", src_dir);

    cc::Build::new()
        .file(format!("{}/Faddeeva.c", src_dir)) 
        .flag("-std=c99")  // Faddeeva requires C99 complex support
        .compile("faddeeva");
}
