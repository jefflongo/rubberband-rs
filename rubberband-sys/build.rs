use std::env;
use std::path::PathBuf;

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let is_wasm = target_arch == "wasm32" || target_arch == "wasm64";

    let mut build = cc::Build::new();
    build
        .cpp(true)
        .flag_if_supported("-std=c++11")
        .flag_if_supported("-Wno-unused-parameter")
        .file("rubberband/single/RubberBandSingle.cpp");
    println!("cargo:rerun-if-changed=rubberband/single/RubberBandSingle.cpp");

    // default on Apple platforms uses vDSP in the Accelerate framework
    if target_os == "macos" || target_os == "ios" {
        println!("cargo:rustc-link-lib=framework=Accelerate");
    }

    if target_os == "macos" {
        let min = if target_arch == "aarch64" {
            "11.0"
        } else {
            "10.13"
        };
        build.flag(format!("-mmacos-version-min={min}"));
    }

    if target_os == "windows" {
        build
            .define("_WIN32", None)
            .define("NOMINMAX", None)
            .define("_USE_MATH_DEFINES", None)
            .define("GETOPT_API", "");
    } else if !is_wasm {
        build
            .define("USE_PTHREADS", None)
            .define("HAVE_POSIX_MEMALIGN", None);
    }

    build.compile("rubberband");

    let mut bindings = bindgen::Builder::default()
        .header("rubberband/rubberband/rubberband-c.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));

    if is_wasm {
        bindings = bindings.clang_arg("-fvisibility=default");
    }

    let bindings = bindings
        .generate()
        .expect("Unable to generate rubberband bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write rubberband bindings");
}
