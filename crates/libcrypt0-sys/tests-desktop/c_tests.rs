#[cfg(test)]
#[test]
fn run_c_libcrypt0_tests() {
    use std::process::Command;
    use std::env;
    let arch = std::env::consts::ARCH;
    let path = env::current_dir().expect("failed to get current directory").join("tests-desktop");

    let mut cmake = Command::new("cmake");
    cmake.arg(".");

    // On Apple Silicon, we need to tell CMake to build for arm64
    if cfg!(target_os = "macos") && arch == "aarch64" {
        cmake.arg("-DCMAKE_OSX_ARCHITECTURES=arm64");
    }

    // $: cmake .
    let status = cmake
        .current_dir(&path)
        .status()
        .expect("failed to run `cmake .`");
    assert!(status.success(), "`cmake .` failed");

    // $: make
    let status = Command::new("make")
        .current_dir(&path)
        .status()
        .expect("failed to run `make`");
    assert!(status.success(), "`make` failed");

    // $: make check
    let status = Command::new("make")
        .arg("check")
        .current_dir(&path)
        .status()
        .expect("failed to run `make check`");
    assert!(status.success(), "`make check` failed");
}