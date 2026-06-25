use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    let strict_frontend_build = env::var("STRICT_FRONTEND_BUILD").is_ok_and(|v| v == "1");

    let output = Command::new("python3")
        .args(&["-c", "import site; print(site.getsitepackages()[0])"])
        .output();

    if let Ok(out) = output {
        if out.status.success() {
            let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
            println!("cargo:rustc-env=DETECTED_PYTHONPATH={}", path);
        }
    }

    if let Ok(venv) = env::var("VIRTUAL_ENV") {
        println!("cargo:rustc-env=BUILD_VIRTUAL_ENV={}", venv);
    }

    println!("cargo:rerun-if-env-changed=VIRTUAL_ENV");
    println!("cargo:rerun-if-env-changed=PATH");

    println!("cargo:rerun-if-changed=frontend/src");
    println!("cargo:rerun-if-changed=frontend/Cargo.toml");
    println!("cargo:rerun-if-changed=frontend/Dioxus.toml");
    println!("cargo:rerun-if-changed=frontend/assets");

    let frontend_dir = Path::new("frontend");
    let dist_dir = frontend_dir.join("dist");

    if frontend_dir.exists() {
        if dist_dir.exists()
            && env::var("CARGO_CFG_TARGET_FAMILY").is_ok()
            && env::var("CI").is_ok()
        {
            println!("cargo:info=Frontend 'dist' already exists, skipping build in CI mode.");
            return;
        }

        let dx_check = Command::new("dx").arg("--version").output();
        match dx_check {
            Ok(output) => {
                println!(
                    "cargo:info=Using dx version: {}",
                    String::from_utf8_lossy(&output.stdout).trim()
                );
            }
            Err(_) => {
                let message = "'dx' command not found. Skipping frontend build.";
                if strict_frontend_build {
                    panic!("{}", message);
                }
                println!("cargo:warning={}", message);
                return;
            }
        }

        println!("cargo:info=Building Dioxus frontend in release mode...");
        let status = Command::new("dx")
            .args(&["build", "--release", "--platform", "web"])
            .current_dir(frontend_dir)
            .status();

        match status {
            Ok(s) if s.success() => {
                let new_dx_output = frontend_dir.join("target/dx/frontend/release/web/public");
                if new_dx_output.exists() {
                    println!("cargo:info=Detected Dioxus 0.6+ output path. Moving to 'dist'...");
                    if dist_dir.exists() {
                        let _ = std::fs::remove_dir_all(&dist_dir);
                    }
                    std::fs::create_dir_all(&dist_dir).expect("Failed to create dist directory");

                    fn copy_dir_all(
                        src: impl AsRef<Path>,
                        dst: impl AsRef<Path>,
                    ) -> std::io::Result<()> {
                        std::fs::create_dir_all(&dst)?;
                        for entry in std::fs::read_dir(src)? {
                            let entry = entry?;
                            let ty = entry.file_type()?;
                            if ty.is_dir() {
                                copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
                            } else {
                                std::fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
                            }
                        }
                        Ok(())
                    }
                    copy_dir_all(&new_dx_output, &dist_dir)
                        .expect("Failed to copy build artifacts to dist");
                }
                println!("cargo:info=Successfully built Dioxus frontend to 'frontend/dist'.");
            }
            _ => {
                let message = "Dioxus build failed. Skipping frontend.";
                if strict_frontend_build {
                    panic!("{}", message);
                }
                println!("cargo:warning={}", message);
            }
        }
    }
}
