// © 2020, ETH Zurich
//
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use prusti_utils::launch;
use std::{env, io::Write};

fn main() {
    if let Err(code) = process(std::env::args().skip(1).collect()) {
        std::process::exit(code);
    }
}

fn process(mut args: Vec<String>) -> Result<(), i32> {
    let _setup = launch::job::setup().unwrap(); // Terminate all subprocesses on kill or Ctrl-C

    let paths = launch::PrustiPaths::new();

    let mut cmd = paths.prusti_driver_command();
    cmd.arg("--cfg=prusti");

    let cargo_invoked = env::var("PRUSTI_CARGO").is_ok();

    // No need to check if we happen to be running on e.g. the `prusti-contracts` crate since this
    // should always be with `cargo` anyway (i.e. cargo_invoked == true)
    if !cargo_invoked {
        // Need to give references to standard prusti libraries
        let target_dir = launch::get_prusti_contracts_dir(paths.current_executable_dir())
            .unwrap_or_else(|| {
                panic!(
                    "Failed to find the path of the Prusti contracts from prusti home '{}'",
                    paths.current_executable_dir().display()
                )
            });
        if target_dir.to_str().is_none() {
            panic!(
                "Path to '{}' is not a valid utf-8 string!",
                target_dir.to_string_lossy()
            );
        }

        // This is where the files we'll link against live.
        // Under Cargo's newer build-dir layout, `deps/` is no longer populated;
        // instead, workspace members (e.g. `prusti-contracts`) get their final
        // artifact placed directly in `target_dir`, so we search both.
        args.push("-L".into());
        args.push(format!("dependency={}", target_dir.to_str().unwrap()));
        args.push("-L".into());
        args.push(format!(
            "dependency={}",
            target_dir.join("deps").to_str().unwrap()
        ));
        // `prusti-contracts-proc-macros` is only ever built as a dependency of
        // `prusti-contracts`, not as its own top-level unit (see
        // `prusti-contracts-build/build.rs`), so Cargo never uplifts its
        // artifact to `target_dir` or `target_dir/deps`; it only exists in its
        // own per-unit build directory. Search those too.
        for build_unit_dir in launch::build_unit_dirs(&target_dir) {
            args.push("-L".into());
            args.push(format!("dependency={}", build_unit_dir.to_str().unwrap()));
        }

        for prusti_lib in launch::PRUSTI_LIBS.map(|c| c.replace('-', "_")) {
            if let Some(illegal_arg) = args
                .windows(2)
                .find(|p| p[0] == "--extern" && p[1].starts_with(&format!("{prusti_lib}=")))
            {
                panic!(
                    "Running `prusti-rustc` with the flag '{} {}' is not supported! \
                    The crate `{prusti_lib}` is an internal Prusti crate and will be linked automatically. \
                    If you encounter this error running with `cargo(-prusti)` please file a bug report.",
                    illegal_arg[0], illegal_arg[1],
                );
            }
            // These are the libraries that files compiled with prusti-rustc get
            args.push("--extern".into());
            let lib_file = format!("lib{prusti_lib}.rlib");
            // Newer cargo builds rlibs with `-Zembed-metadata=no`: the `.rlib` is a stub and the
            // full metadata is in a sibling `.rmeta`. Cargo only uplifts the `.rlib` to
            // `target_dir`, so prefer the copy in the per-unit build directory, which has the
            // `.rmeta` next to it.
            let unit_prefix = format!("lib{prusti_lib}-");
            // A packaged Prusti has the hashed pair directly in `target_dir`.
            let with_rmeta = std::iter::once(target_dir.clone())
                .chain(launch::build_unit_dirs(&target_dir))
                .filter_map(|dir| std::fs::read_dir(dir).ok())
                .flatten()
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.extension().is_some_and(|ext| ext == "rlib")
                        && path
                            .file_name()
                            .and_then(|name| name.to_str())
                            .is_some_and(|name| name.starts_with(&unit_prefix))
                        && path.with_extension("rmeta").exists()
                })
                .max_by_key(|path| std::fs::metadata(path).and_then(|m| m.modified()).ok());
            let lib_path = with_rmeta.unwrap_or_else(|| target_dir.join(lib_file));
            args.push(format!("{prusti_lib}={}", lib_path.to_str().unwrap()));
            // rustc also needs to be told where the full metadata of a stub rlib is.
            let rmeta_path = lib_path.with_extension("rmeta");
            if rmeta_path.exists() {
                args.push("--extern".into());
                args.push(format!("{prusti_lib}={}", rmeta_path.to_str().unwrap()));
            }
        }

        // Avoid need for `main` function when running `prusti-rustc` directly
        if !args.iter().any(|s| s.starts_with("--crate-type=")) {
            args.push("--crate-type=lib".into());
        }
    }
    cmd.args(&args);

    let has_no_sysroot_arg = !args.iter().any(|s| s == "--sysroot");
    if has_no_sysroot_arg {
        cmd.arg("--sysroot");
        cmd.arg(
            paths
                .sysroot()
                .to_str()
                .expect("sysroot is not a valid utf-8 string"),
        );
    };

    // cmd.arg("-Zreport-delayed-bugs");
    // cmd.arg("-Ztreat-err-as-bug=1");

    if let Ok(path) = env::var("PRUSTI_RUSTC_LOG_ARGS") {
        let mut file = std::fs::File::create(path).unwrap();
        for arg in cmd.get_args() {
            writeln!(file, "{}", arg.to_str().unwrap()).unwrap();
        }
        file.sync_all().unwrap();
    }
    if let Ok(path) = env::var("PRUSTI_RUSTC_LOG_ENV") {
        let mut file = std::fs::File::create(path).unwrap();
        for (key, value) in cmd.get_envs() {
            writeln!(
                file,
                "{}={}",
                key.to_str().unwrap(),
                value.unwrap().to_str().unwrap()
            )
            .unwrap();
        }
        file.sync_all().unwrap();
    }

    let exit_status = launch::job::status(&mut cmd)
        .unwrap_or_else(|e| panic!("failed to execute prusti-driver: {e}"));

    if exit_status.success() {
        Ok(())
    } else {
        Err(exit_status.code().unwrap_or(-1))
    }
}
