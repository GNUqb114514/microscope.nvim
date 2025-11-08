use nvim_oxi::api::opts::{CmdOpts, SetKeymapOpts};
use nvim_oxi::api::types::WindowStyle;
use nvim_oxi::api::types::{CmdInfos, UiInfos};
use nvim_oxi::api::{
    Window, cmd, create_buf, get_current_line, list_uis, open_win, set_current_win,
};
use nvim_oxi::{Dictionary, Function, api::types::WindowConfig};
use std::error::Error;
use std::path::Path;
use walkdir::WalkDir;

fn get_current_ui() -> UiInfos {
    list_uis().next().unwrap()
}

fn file_feed(path: impl AsRef<Path>) -> impl FnOnce() -> Vec<String> {
    || {
        WalkDir::new(path)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(|e| !e.file_name().to_string_lossy().starts_with(".") || e.file_name() == ".")
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                if e.metadata().is_ok_and(|v| v.is_file()) {
                    Some(e.path().to_string_lossy().into())
                } else {
                    None
                }
            })
            .collect()
    }
}

#[nvim_oxi::plugin]
fn microscope() -> Result<Dictionary, Box<dyn Error>> {
    let pick: Function<(), Result<_, Box<dyn Error>>> = Function::from_fn(move |()| {
        let current_ui = get_current_ui();

        let config = WindowConfig::builder()
            .relative(nvim_oxi::api::types::WindowRelativeTo::Editor)
            .height(10)
            .width(50)
            .col((current_ui.width / 2 - 25) as f64)
            .row((current_ui.height / 2 - 5) as f64)
            .style(WindowStyle::Minimal)
            .border(nvim_oxi::api::types::WindowBorder::Rounded)
            .title(nvim_oxi::api::types::WindowTitle::SimpleString(
                " Microscope ".into(),
            ))
            .title_pos(nvim_oxi::api::types::WindowTitlePosition::Center)
            .build();

        let mut buf = create_buf(false, true)?;

        let prev_win = Window::current();

        let win = open_win(&buf, true, &config)?;

        buf.set_keymap(
            nvim_oxi::api::types::Mode::Normal,
            "<Enter>",
            "",
            &SetKeymapOpts::builder()
                .callback(move |()| -> nvim_oxi::Result<()> {
                    let filename = get_current_line()?;
                    win.clone().close(false)?;
                    set_current_win(&prev_win.clone())?;
                    cmd(
                        &CmdInfos::builder().cmd("edit").args([filename]).build(),
                        &CmdOpts::default(),
                    )?;
                    Ok(())
                })
                .build(),
        )?;

        buf.set_lines(.., true, file_feed(".")())?;

        Ok(())
    });

    Ok(Dictionary::from_iter([("pick", pick)]))
}
