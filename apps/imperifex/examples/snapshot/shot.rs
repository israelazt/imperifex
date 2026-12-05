//! A window put together as the program does it, taken to the state of the
//! scene and drawn into a file.

use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use imperifex_app::window::{Core, Start};
use imperifex_domain::png;
use imperifex_domain::settings::Settings;
use imperifex_domain::view::{Action, Pointer};
use imperifex_platform::{snapshot, DirectWriteText, SystemClock, VteParser};
use imperifex_ui::Frame;

use super::args::Args;
use super::doubles::{Holding, MadeUp, NoAppearance, Remembered, Scripts};
use super::scene::{self, Scene};

/// Draws what `args` ask for, and says where it went.
pub fn take(args: &Args) -> Result<String, String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/scenes");
    let scene = scene::load(&folder, &args.scene)?;
    let settings = Settings {
        theme: args.theme.unwrap_or(scene.theme),
        shell_integration: scene.integration,
        ..Settings::default()
    };
    let letters = Rc::new(DirectWriteText::new(&settings.font.family)?);
    let mut core = Core::new(settings, args.language, Box::new(NoAppearance));
    // A side is at most 8192 and a scale at most 4: far inside a `u32`.
    let physical = |side: u32| (side as f32 * args.scale).round() as u32;
    let size = (physical(args.size.0), physical(args.size.1));
    core.resized(size, false);
    core.set_scale(args.scale);
    open(&mut core, &letters, &scene)?;
    // Twice: the editor that appears changes the room of the grid.
    lay_out(&mut core, &letters)?;
    if let Some(seconds) = scene.after {
        core.time_passed(Duration::from_secs(seconds));
    }
    if let Some(chosen) = scene.chosen {
        choose(&mut core, chosen);
    }
    let frame = lay_out(&mut core, &letters)?;
    let damage = core.take_damage();
    let picture = core.picture(&damage);
    let pixels = snapshot(&frame.draw, picture.as_ref(), size, letters)?;
    let file = png::encode(size.0, size.1, &pixels)?;
    std::fs::write(&args.out, file).map_err(|error| format!("{}: {error}", args.out.display()))?;
    Ok(format!("{}: {} x {}", args.out.display(), size.0, size.1))
}

/// Clicks on the block in view at `place`.
fn choose(core: &mut Core, place: usize) {
    let Some(block) = core.model().blocks.get(place).cloned() else {
        return;
    };
    let at = Some((100, block.top + 1));
    let pointer = Pointer {
        position: at,
        ..Pointer::default()
    };
    core.apply(Action::Output(Pointer {
        held_from: at,
        pressed: true,
        ..pointer
    }));
    core.apply(Action::Output(Pointer {
        released: true,
        ..pointer
    }));
}

/// The interface of what there is now, once the application knows where the
/// grid goes in it.
fn lay_out(core: &mut Core, letters: &DirectWriteText) -> Result<Frame, String> {
    let frame = imperifex_ui::frame(&core.model(), &Pointer::default(), letters);
    let scale = core.model().scale;
    let cell = letters.cell(core.font_points(), scale, core.line_height())?;
    let now = Duration::ZERO;
    core.fit(frame.terminal_area, frame.output_area, cell, now);
    Ok(imperifex_ui::frame(
        &core.model(),
        &Pointer::default(),
        letters,
    ))
}

/// Opens the tabs of the scene, lets them write, goes to the first and writes
/// in its editor.
fn open(core: &mut Core, letters: &DirectWriteText, scene: &Scene) -> Result<(), String> {
    let scripts = Scripts::new(&scene.tabs);
    let start = Start {
        launcher: &scripts,
        new_parser: &|| Box::new(VteParser::new()),
        wake: Arc::new(|| {}),
    };
    core.keep_history(Box::new(Remembered(scene.history.clone())));
    let home = Some(r"C:\Users\ana".to_string());
    core.describe_blocks(Box::new(MadeUp), Box::new(MadeUp), home);
    core.use_clipboard(Box::new(Holding(scene.typed.clone())));
    lay_out(core, letters)?;
    core.open_shell(&start);
    read(core);
    for _ in 1..scene.tabs.len() {
        core.new_tab(&start, None);
        lay_out(core, letters)?;
        read(core);
    }
    if scene.tabs.len() > 1 {
        core.apply(Action::SelectTab(0));
    }
    lay_out(core, letters)?;
    if !scene.typed.is_empty() {
        core.paste();
    }
    Ok(())
}

/// Reads all the shells wrote.
fn read(core: &mut Core) {
    let clock = SystemClock::new();
    loop {
        core.read_output(&clock);
        // No frame is on a window: none is waited for.
        core.not_shown();
        if !core.has_unread() {
            break;
        }
    }
}
