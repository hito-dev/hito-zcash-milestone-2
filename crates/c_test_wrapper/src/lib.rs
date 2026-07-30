/// This crate provides a simple way to define Rust tests that run CTest tests from a specified directory.
/// It uses a macro to define Rust test functions that call CTest with the appropriate arguments to run the specified C tests.
use std::path::{PathBuf};
use std::process::Command;
use std::sync::Once;
use std::env;

/// Configuration for running C tests, including the directory to build in, the argument to pass to CMake, and whether to run in verbose mode.
pub struct CTestConfig {
    pub build_dir: &'static str,
    pub cmake_arg: &'static str,
    pub verbose: bool
}


/// Defines a Rust test function that runs a CTest test with the given name, using the provided Once and CTestConfig for setup.
pub fn setup_once(once: &Once, config: &CTestConfig) {
    once.call_once(|| {
        let arch = std::env::consts::ARCH;
        let c_dir = repo_root().join(config.build_dir);
        println!("Building C tests in `{}`...", c_dir.display());

        let mut cmake = Command::new("cmake");
        cmake.arg(config.cmake_arg);

        if cfg!(target_os = "macos") && arch == "aarch64" {
            cmake.arg("-DCMAKE_OSX_ARCHITECTURES=arm64");
        }

        assert!(
            cmake.current_dir(&c_dir)
                .status()
                .expect("failed to run cmake")
                .success(),
            "`cmake` failed"
        );

        assert!(
            Command::new("make")
                .current_dir(&c_dir)
                .status()
                .expect("failed to run make")
                .success(),
            "`make` failed"
        );
    });
}

/// Runs a CTest test with the specified name, using the provided Once and CTestConfig for setup. Asserts that the test passes.
pub fn run_ctest(once: &Once, config: &CTestConfig, test_name: &str) {
    setup_once(once, config);
    let c_dir = repo_root().join(config.build_dir);
    let test_path = format!("^{test_name}$");

    let mut cmd = Command::new("ctest");
    cmd.current_dir(c_dir)
        .arg("--no-tests=error")
        .args(["-R", &test_path]);
    
    if config.verbose {
        cmd.arg("-V");
    } else {
        cmd.arg("--output-on-failure");
    }

    assert!(
        cmd.status().expect("failed to run ctest").success(),
        "CTest `{}` failed",
        test_name
    );
}

fn repo_root() -> PathBuf {
    env::current_dir().unwrap()
}

/// Macro to define a Rust test function that runs a CTest test with the given name, using the provided Once and CTestConfig for setup.
#[macro_export]
macro_rules! define_ctest {
    ($once:ident, $config:ident, $rust_name:ident, $ctest_name:expr) => {
        #[test]
        fn $rust_name() {
            $crate::run_ctest(&$once, &$config, $ctest_name);
        }
    };
}