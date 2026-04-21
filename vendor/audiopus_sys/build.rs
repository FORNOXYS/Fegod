#![deny(rust_2018_idioms)]

use std::{env, fmt::Display, path::Path, path::PathBuf};

const fn rustc_linking_word(is_static_link: bool) -> &'static str {
    if is_static_link {
        "static"
    } else {
        "dylib"
    }
}

/// Finds the bundled opus source directory inside the cargo registry.
/// This avoids vendoring 5 MB of C source while still building from source.
fn find_opus_in_registry() -> PathBuf {
    let cargo_home = env::var("CARGO_HOME").unwrap_or_else(|_| {
        let home = env::var("USERPROFILE")
            .or_else(|_| env::var("HOME"))
            .expect("Cannot determine home directory");
        format!("{}/.cargo", home)
    });

    let registry_src = Path::new(&cargo_home).join("registry").join("src");

    for top in std::fs::read_dir(&registry_src)
        .expect("Cannot read cargo registry/src")
        .flatten()
    {
        let candidate = top.path().join("audiopus_sys-0.2.2").join("opus");
        if candidate.is_dir() {
            return candidate;
        }
    }

    panic!(
        "Cannot find audiopus_sys-0.2.2/opus in cargo registry at {}. \
         Run `cargo fetch` or build without this patch.",
        registry_src.display()
    );
}

fn build_opus(is_static: bool) {
    // Prefer a local `opus/` directory (original layout), otherwise search the registry.
    let opus_path = if Path::new("opus").is_dir() {
        Path::new("opus").to_path_buf()
    } else {
        find_opus_in_registry()
    };

    println!("cargo:info=Opus source path used: {:?}.", opus_path);
    println!("cargo:info=Building Opus via CMake.");

    // CMAKE_POLICY_VERSION_MINIMUM=3.5 is required for CMake 4.x compatibility.
    let opus_build_dir = cmake::Config::new(&opus_path)
        .define("CMAKE_POLICY_VERSION_MINIMUM", "3.5")
        .build();

    link_opus(is_static, opus_build_dir.display())
}

fn link_opus(is_static: bool, opus_build_dir: impl Display) {
    let is_static_text = rustc_linking_word(is_static);
    println!(
        "cargo:info=Linking Opus as {} lib: {}",
        is_static_text, opus_build_dir
    );
    println!("cargo:rustc-link-lib={}=opus", is_static_text);
    println!("cargo:rustc-link-search=native={}/lib", opus_build_dir);
}

#[cfg(any(unix, target_env = "gnu"))]
fn find_via_pkg_config(is_static: bool) -> bool {
    pkg_config::Config::new()
        .statik(is_static)
        .probe("opus")
        .is_ok()
}

fn default_library_linking() -> bool {
    #[cfg(any(windows, target_os = "macos", target_env = "musl"))]
    {
        true
    }
    #[cfg(any(target_os = "freebsd", all(unix, target_env = "gnu")))]
    {
        false
    }
}

fn find_installed_opus() -> Option<String> {
    env::var("LIBOPUS_LIB_DIR")
        .or_else(|_| env::var("OPUS_LIB_DIR"))
        .ok()
}

fn is_static_build() -> bool {
    if cfg!(feature = "static") && cfg!(feature = "dynamic") {
        default_library_linking()
    } else if cfg!(feature = "static")
        || env::var("LIBOPUS_STATIC").is_ok()
        || env::var("OPUS_STATIC").is_ok()
    {
        println!("cargo:info=Static feature or environment variable found.");
        true
    } else if cfg!(feature = "dynamic") {
        println!("cargo:info=Dynamic feature enabled.");
        false
    } else {
        println!("cargo:info=No feature or environment variable found, linking by default.");
        default_library_linking()
    }
}

fn main() {
    let is_static = is_static_build();

    #[cfg(any(unix, target_env = "gnu"))]
    {
        if env::var("LIBOPUS_NO_PKG").is_ok() || env::var("OPUS_NO_PKG").is_ok() {
            println!("cargo:info=Bypassed `pkg-config`.");
        } else if find_via_pkg_config(is_static) {
            println!("cargo:info=Found `Opus` via `pkg_config`.");
            return;
        } else {
            println!("cargo:info=`pkg_config` could not find `Opus`.");
        }
    }

    if let Some(installed_opus) = find_installed_opus() {
        link_opus(is_static, installed_opus);
    } else {
        build_opus(is_static);
    }
}
