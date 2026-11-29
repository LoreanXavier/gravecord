use crate::package;
use anyhow::{Context, Result, bail};
use std::path::Path;
use std::process::Command;

#[path = "../../app/src/notifications/macos_icon.rs"]
mod macos_icon;

pub fn run(repo: &Path, args: &[&str]) -> Result<()> {
    if !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        bail!("package-macos must run natively on an Apple Silicon Mac");
    }
    let debug = match args {
        [] => false,
        ["--debug"] => true,
        _ => bail!("usage: cargo xtask package-macos [--debug]"),
    };
    let target = repo.join(std::env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| "target".into()));
    let mut build = Command::new("cargo");
    build
        .current_dir(repo)
        .args(["build", "--locked", "-p", "gravecord", "--target-dir"])
        .arg(&target);
    if !debug {
        build.arg("--release");
    }
    run_command(&mut build)?;
    let profile = if debug { "debug" } else { "release" };
    let binary = target.join(profile).join("gravecord");
    run_command(
        Command::new("lipo")
            .args(["-verify_arch", "arm64"])
            .arg(&binary),
    )?;
    let version = package::app_version(repo)?;
    let dist = package::dist_dir(repo).join("macos");
    let staging = dist.join(format!("{profile}-{}", std::env::consts::ARCH));
    let bundle = staging.join("gravecord.app");
    if bundle.exists() {
        std::fs::remove_dir_all(&bundle)?;
    }
    stage(repo, &bundle, &binary, &version)?;
    run_command(
        Command::new("codesign")
            .args(["--force", "--sign", "-"])
            .arg(&bundle),
    )?;
    run_command(
        Command::new("codesign")
            .args(["--verify", "--strict"])
            .arg(&bundle),
    )?;

    let archive = dist.join(format!(
        "gravecord-{version}-{}-macos{}.zip",
        std::env::consts::ARCH,
        if debug { "-debug" } else { "" }
    ));
    if archive.exists() {
        std::fs::remove_file(&archive)?;
    }
    run_command(
        Command::new("ditto")
            .args(["-c", "-k", "--keepParent"])
            .arg(&bundle)
            .arg(&archive),
    )?;
    println!("{}", bundle.display());
    println!("{}", archive.display());
    Ok(())
}

fn stage(repo: &Path, bundle: &Path, binary: &Path, version: &str) -> Result<()> {
    let contents = bundle.join("Contents");
    let executable = contents.join("MacOS");
    let resources = contents.join("Resources");
    std::fs::create_dir_all(&executable)?;
    std::fs::copy(binary, executable.join("gravecord"))?;
    let info = contents.join("Info.plist");
    std::fs::write(
        &info,
        include_str!("../macos/Info.plist").replace("__VERSION__", version),
    )?;
    run_command(Command::new("plutil").arg("-lint").arg(&info))?;
    let assets = repo.join("app/assets");
    package::mirror(&assets, &resources.join("app/assets"))?;
    let source = std::fs::read(assets.join("branding/gravecord/app/gravecord_256.png"))?;
    let icon_png = resources.join("gravecord-dock.png");
    std::fs::write(&icon_png, macos_icon::padded_png(&source)?)?;
    let converted = run_command(
        Command::new("sips")
            .args(["-s", "format", "icns"])
            .arg(&icon_png)
            .arg("--out")
            .arg(resources.join("gravecord.icns")),
    );
    std::fs::remove_file(icon_png)?;
    converted
}

fn run_command(command: &mut Command) -> Result<()> {
    let status = command
        .status()
        .with_context(|| format!("could not run {command:?}"))?;
    if !status.success() {
        bail!("{command:?} exited with {status}");
    }
    Ok(())
}
