//! The First Merge desktop app.

mod document;
mod load;
mod start_page;
mod text;
mod workspace;

use gpui_kit::component::TitleBar;
use gpui_kit::{
    App, AppContext as _, Bounds, KeyBinding, Menu, MenuItem, TaskExt as _, WindowBounds,
    WindowOptions, actions, px, size,
};
use std::path::PathBuf;
use workspace::Workspace;

actions!(first_merge, [OpenRepo, GoBack, Quit]);

/// Starts the app. An optional argument names the repo to open: `first-merge-app path/to/repo`.
fn main() {
    let repo = std::env::args_os().nth(1).map(PathBuf::from);

    gpui_kit::application()
        // The default `Assets` leaves out most icons, and a missing icon shows as a blank space.
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            set_up_menus(cx);
            open_main_window(repo, cx);
            cx.activate(true);
        });
}

/// The keyboard shortcuts for opening a repo, going back and quitting.
const SHORTCUTS: [&str; 3] = if cfg!(target_os = "macos") {
    ["cmd-o", "cmd-[", "cmd-q"]
} else {
    ["ctrl-o", "alt-left", "ctrl-q"]
};

/// Connects the menus and keyboard shortcuts.
fn set_up_menus(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.bind_keys([
        KeyBinding::new(SHORTCUTS[0], OpenRepo, None),
        KeyBinding::new(SHORTCUTS[1], GoBack, None),
        KeyBinding::new(SHORTCUTS[2], Quit, None),
    ]);
    cx.set_menus([
        Menu::new("First Merge").items([MenuItem::action("Quit First Merge", Quit)]),
        Menu::new("File").items([MenuItem::action("Open Repository…", OpenRepo)]),
        Menu::new("Go").items([MenuItem::action("Back", GoBack)]),
    ]);

    // There is only one window, so closing it ends the app.
    cx.on_window_closed(|cx, _| cx.quit()).detach();
}

/// Opens the window, and `repo` in it if one was given.
fn open_main_window(repo: Option<PathBuf>, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(960.), px(720.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(560.), px(400.))),
        ..TitleBar::window_options()
    };

    gpui_kit::open_window(options, cx, |window, cx| {
        cx.new(|cx| Workspace::new(repo, window, cx))
    })
    .detach_and_log_err(cx);
}
