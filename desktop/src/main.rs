#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "capture")),
    windows_subsystem = "windows"
)]

mod catalog;
mod profile;
mod records;
mod review;
mod storage;
mod ui;

use anyhow::{Context as _, Result, bail};
use std::env;
use storage::Location;

fn main() -> std::process::ExitCode {
    #[cfg(all(windows, not(debug_assertions), not(feature = "capture")))]
    if env::args_os().len() > 1 {
        use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
        // A console may already be attached when using redirected pipes.
        let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
    if let Err(error) = run() {
        eprintln!("IMS Games — {error:#}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

fn run() -> Result<()> {
    let mut location = Location::discover();
    let mut check = false;
    let mut pack = None;
    #[cfg(feature = "capture")]
    let mut verify = None;
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--data") => {
                location = Location::Local(args.next().context("--data DIR or ZIP")?.into())
            }
            Some("--online") => location = Location::Online,
            Some("--check") => check = true,
            #[cfg(feature = "capture")]
            Some("--verify") => {
                verify = Some(std::path::PathBuf::from(
                    args.next().context("--verify OUTPUT")?,
                ))
            }
            Some("--pack") => {
                pack = Some(std::path::PathBuf::from(
                    args.next().context("--pack OUTPUT.zip")?,
                ))
            }
            Some("--help" | "-h") => {
                println!("ims-games [--data DIR|ZIP | --online] [--check | --pack OUTPUT.zip]");
                return Ok(());
            }
            _ => bail!("Unknown option {arg:?}. Use --help"),
        }
    }
    if let Some(path) = pack {
        return storage::pack(&location, &path);
    }
    if check {
        return storage::check(&location);
    }
    #[cfg(feature = "capture")]
    if let Some(out) = verify {
        ui::replay::run(location, out);
        return Ok(());
    }
    ui::run(location);
    Ok(())
}
