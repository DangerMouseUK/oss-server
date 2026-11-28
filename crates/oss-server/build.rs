//! Build script for the `oss-server` program.
//!
//! On macOS, and only there, the program is linked with an empty table of
//! exported names.
//!
//! Apple's linker lists every global function of an executable in a table of
//! exported names, which is kept apart from the symbol table. The release
//! profile's `strip = "symbols"` empties the symbol table but leaves this one
//! alone, so a stripped macOS program would still carry many of its function
//! names. Nothing loads this program as a library, so it has no use for the
//! table, and the linker's `-no_exported_symbols` option leaves it empty.
//!
//! `rustc-link-arg-bins` gives the option to this package's program only: not
//! to its library, tests or examples, and not to any other crate. On Windows
//! and Linux this script adds nothing, so those builds are unchanged.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-arg-bins=-Wl,-no_exported_symbols");
    }
}
