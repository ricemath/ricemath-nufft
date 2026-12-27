Plan: add capi/build.rs SONAME/install_name, capi/tests SONAME test, workflow checks, docs+changelog line. Run gate.
min1: wrote capi/tests/soname_linux.rs (red test first)
min2: added capi/build.rs (soname via cargo:rustc-cdylib-link-arg)
