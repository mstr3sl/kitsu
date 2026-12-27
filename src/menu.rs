use crate::{Event, Proxy};
use muda::{
    Menu, MenuEvent, MenuItem, PredefinedMenuItem as System, Submenu,
    accelerator::{Accelerator, Code, Modifiers},
};
use std::sync::Arc;

pub fn install(proxy: Proxy) -> muda::Result<Menu> {
    use Code::*;
    let menu = Menu::new();
    let sep = System::separator;
    let cmd = |id: &str, name: &str, key| {
        MenuItem::with_id(id, name, true, Some(Accelerator::new(Modifiers::META, key)))
    };
    let shift = |id: &str, name: &str, key| {
        MenuItem::with_id(
            id,
            name,
            true,
            Some(Accelerator::new(Modifiers::META | Modifiers::SHIFT, key)),
        )
    };
    let app = Submenu::with_items(
        "Kitsu",
        true,
        &[
            &System::about(Some("About Kitsu"), None),
            &sep(),
            &cmd("settings", "Settings…", Comma),
            &sep(),
            &System::hide(None),
            &System::hide_others(None),
            &System::show_all(None),
            &sep(),
            &cmd("quit", "Quit Kitsu", KeyQ),
        ],
    )?;
    let shell = Submenu::with_items(
        "Shell",
        true,
        &[
            &cmd("tab", "New Tab", KeyT),
            &cmd("split", "Split Right", KeyD),
            &shift("down", "Split Below", KeyD),
            &sep(),
            &cmd("nextPane", "Next Pane", BracketRight),
            &cmd("prevPane", "Previous Pane", BracketLeft),
            &sep(),
            &cmd("close", "Close Pane or Tab", KeyW),
            &shift("quit", "Close Window", KeyW),
        ],
    )?;
    let edit = Submenu::with_items(
        "Edit",
        true,
        &[
            &System::undo(None),
            &System::redo(None),
            &sep(),
            &System::cut(None),
            &cmd("copy", "Copy", KeyC),
            &cmd("paste", "Paste", KeyV),
            &cmd("all", "Select All", KeyA),
            &sep(),
            &cmd("find", "Find…", KeyF),
            &cmd("clear", "Clear Scrollback", KeyK),
        ],
    )?;
    let view = Submenu::with_items(
        "View",
        true,
        &[
            &cmd("bigger", "Increase Font Size", Equal),
            &cmd("smaller", "Decrease Font Size", Minus),
            &cmd("resetZoom", "Default Font Size", Digit0),
            &sep(),
            &shift("wall", "Toggle Wallpaper", KeyB),
            &shift("status", "Toggle Status Bar", KeyS),
            &sep(),
            &System::fullscreen(None),
        ],
    )?;
    let window = Submenu::with_items(
        "Window",
        true,
        &[
            &System::minimize(None),
            &System::zoom(None),
            &sep(),
            &shift("prev", "Previous Tab", BracketLeft),
            &shift("next", "Next Tab", BracketRight),
        ],
    )?;
    menu.append_items(&[&app, &shell, &edit, &view, &window])?;
    menu.init_for_nsapp();
    window.set_as_windows_menu_for_nsapp();
    MenuEvent::set_event_handler(Some(Arc::new(move |event| {
        let _ = proxy.send_event(Event::Menu(event.id.0));
    })));
    Ok(menu)
}
