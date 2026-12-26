use std::env;
use std::path::PathBuf;

#[cfg(windows)]
fn find_leptonica_system_lib() -> Vec<String> {
    println!("cargo:rerun-if-env-changed=LEPTONICA_INCLUDE_PATHS");
    println!("cargo:rerun-if-env-changed=LEPTONICA_INCLUDE_PATH");
    println!("cargo:rerun-if-env-changed=LEPTONICA_LINK_PATHS");
    println!("cargo:rerun-if-env-changed=LEPTONICA_LINK_LIBS");

    let vcpkg = || {
        let lib = vcpkg::Config::new().find_package("leptonica").unwrap();

        lib.include_paths
            .iter()
            .map(|x| x.to_string_lossy().into_owned())
            .collect()
    };

    let include_paths = env::var("LEPTONICA_INCLUDE_PATHS").ok().or_else(|| {
        let legacy = env::var("LEPTONICA_INCLUDE_PATH").ok()?;
        println!(
            "cargo:warning=LEPTONICA_INCLUDE_PATH is deprecated; use LEPTONICA_INCLUDE_PATHS instead"
        );
        Some(legacy)
    });
    let include_paths = include_paths.as_deref().map(|x| x.split(','));
    let link_paths = env::var("LEPTONICA_LINK_PATHS").ok();
    let link_paths = link_paths.as_deref().map(|x| x.split(','));
    let link_libs = env::var("LEPTONICA_LINK_LIBS").ok();
    let link_libs = link_libs.as_deref().map(|x| x.split(','));
    if let (Some(include_paths), Some(link_paths), Some(link_libs)) =
        (include_paths, link_paths, link_libs)
    {
        for link_path in link_paths {
            println!("cargo:rustc-link-search={}", link_path)
        }

        for link_lib in link_libs {
            println!("cargo:rustc-link-lib={}", link_lib)
        }

        include_paths.map(|x| x.to_string()).collect()
    } else {
        vcpkg()
    }
}

// we sometimes need additional search paths, which we get using pkg-config
// we can use leptonica installed anywhere on Linux.
// if you change install path(--prefix) to `configure` script.
// set `export PKG_CONFIG_PATH=/path-to-lib/pkgconfig` before.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "freebsd"))]
fn find_leptonica_system_lib() -> Vec<String> {
    pkg_config::Config::new()
        .probe("lept")
        .unwrap()
        .include_paths
        .iter()
        .cloned()
        .map(|mut include_path| {
            if include_path.ends_with("leptonica") {
                include_path.pop();
            }
            include_path.to_string_lossy().into_owned()
        })
        .collect()
}

#[cfg(all(
    not(windows),
    not(target_os = "macos"),
    not(target_os = "linux"),
    not(target_os = "freebsd")
))]
fn find_leptonica_system_lib() -> Vec<String> {
    println!("cargo:rustc-link-lib=lept");
    vec![]
}

fn main() {
    let clang_extra_include = find_leptonica_system_lib();

    let mut bindings = bindgen::Builder::default().header("wrapper.h");

    for include_path in clang_extra_include {
        bindings = bindings.clang_arg(format!("-I{}", include_path));
    }

    bindings = bindings
        .allowlist_file(r".*[/\\]leptonica[/\\].*\.h")
        .blocklist_type("max_align_t");

    let bindings = bindings
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
