//! A picture of the window without opening it (R0.2), to compare with the
//! design: the real interface, application and renderer, with a shell that only
//! writes what a scene says. Nothing of the user's is read or written, and no
//! program is run. It needs a graphics card.
//!
//! `cargo run -p imperifex --example snapshot -- --scene main --out main.png`
//!
//! `--theme dark|light`, `--language es|en`, `--scale 1.0|1.25|1.5|2.0` and
//! `--size 1440x810` (logical pixels). `--scene` takes a name of
//! `examples/scenes/`.

#[cfg(windows)]
#[path = "snapshot/args.rs"]
mod args;
#[cfg(windows)]
#[path = "snapshot/doubles.rs"]
mod doubles;
#[cfg(windows)]
#[path = "snapshot/scene.rs"]
mod scene;
#[cfg(windows)]
#[path = "snapshot/shot.rs"]
mod shot;

#[cfg(windows)]
fn main() {
    imperifex_platform::install_stderr_log();
    let given: Vec<String> = std::env::args().skip(1).collect();
    match args::Args::parse(&given).and_then(|args| shot::take(&args)) {
        Ok(said) => println!("{said}"),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}

#[cfg(not(windows))]
fn main() {
    println!("solo en Windows");
}
