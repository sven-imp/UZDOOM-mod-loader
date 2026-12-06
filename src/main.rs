use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Button, Entry, FileChooserAction,
    FileChooserButton, FileChooserDialog, Label, Orientation, ResponseType,
};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const APP_ID: &str = "com.example.UZDoomLoader";

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run();
}

/// Ensure the file has executable permission; if not, try to add it
fn ensure_executable(path: &str) -> Result<(), String> {
    let p = Path::new(path);
    if !p.exists() {
        return Err(format!("File does not exist: {}", path));
    }

    #[cfg(unix)]
    {
        let metadata = std::fs::metadata(p).map_err(|e| e.to_string())?;
        let mut perms = metadata.permissions();
        // AppImages and extracted Linux executables commonly lose their execute bit.
        if perms.mode() & 0o111 == 0 {
            perms.set_mode(perms.mode() | 0o100);
            std::fs::set_permissions(p, perms)
                .map_err(|e| format!("Failed to set executable permission: {}", e))?;
        }
    }

    Ok(())
}

fn parse_mod_paths(raw: &str) -> Vec<String> {
    raw.split(';')
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn validate_launch_paths(bin: &str, iwad: &str, mods: &[String]) -> Result<(), String> {
    if !Path::new(bin).is_file() {
        return Err(format!("UZDoom executable was not found: {}", bin));
    }
    if !Path::new(iwad).is_file() {
        return Err(format!("IWAD file was not found: {}", iwad));
    }
    if let Some(mod_path) = mods.iter().find(|path| !Path::new(path.as_str()).is_file()) {
        return Err(format!("Mod file was not found: {}", mod_path));
    }

    Ok(())
}

fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("UZDoom Mod Loader")
        .default_width(680)
        .default_height(520)
        .build();

    let vbox = GtkBox::new(Orientation::Vertical, 12);
    vbox.set_margin_top(16);
    vbox.set_margin_bottom(16);
    vbox.set_margin_start(16);
    vbox.set_margin_end(16);

    let title = Label::new(Some("UZDoom Mod Loader"));
    title.set_halign(gtk::Align::Start);
    title.set_markup("<b><span size='large'>UZDoom Mod Loader</span></b>");
    vbox.pack_start(&title, false, false, 0);

    let bin_label = Label::new(Some("UZDoom executable"));
    bin_label.set_halign(gtk::Align::Start);
    let bin_chooser = FileChooserButton::new("Select UZDoom Binary", FileChooserAction::Open);
    vbox.pack_start(&bin_label, false, false, 0);
    vbox.pack_start(&bin_chooser, false, false, 0);

    let iwad_label = Label::new(Some("IWAD"));
    iwad_label.set_halign(gtk::Align::Start);
    let iwad_chooser = FileChooserButton::new("Select IWAD", FileChooserAction::Open);
    vbox.pack_start(&iwad_label, false, false, 0);
    vbox.pack_start(&iwad_chooser, false, false, 0);

    let mods_label = Label::new(Some("Mod files"));
    mods_label.set_halign(gtk::Align::Start);
    let mods_entry = Entry::new();
    mods_entry.set_placeholder_text(Some("Select files or separate paths with ';'"));

    let mods_row = GtkBox::new(Orientation::Horizontal, 8);
    mods_row.pack_start(&mods_entry, true, true, 0);
    let add_mods_btn = Button::with_label("Add files...");
    mods_row.pack_start(&add_mods_btn, false, false, 0);

    vbox.pack_start(&mods_label, false, false, 0);
    vbox.pack_start(&mods_row, false, false, 0);

    let launch_btn = Button::with_label("Launch UZDoom");
    launch_btn.set_margin_top(4);
    vbox.pack_start(&launch_btn, false, false, 0);

    let status_label = Label::new(None);
    status_label.set_halign(gtk::Align::Start);
    status_label.set_line_wrap(true);
    status_label.set_selectable(true);
    status_label.set_xalign(0.0);
    vbox.pack_start(&status_label, false, false, 0);

    let window_for_mod_picker = window.clone();
    let mods_entry_for_picker = mods_entry.clone();
    add_mods_btn.connect_clicked(move |_| {
        let dialog = FileChooserDialog::new(
            Some("Select Mod Files"),
            Some(&window_for_mod_picker),
            FileChooserAction::Open,
        );
        dialog.set_select_multiple(true);
        dialog.add_button("Cancel", ResponseType::Cancel);
        dialog.add_button("Add", ResponseType::Accept);

        if dialog.run() == ResponseType::Accept {
            let existing = mods_entry_for_picker.text();
            let mut selected = existing
                .trim()
                .split(';')
                .map(str::trim)
                .filter(|path| !path.is_empty())
                .map(ToOwned::to_owned)
                .collect::<Vec<String>>();

            for filename in dialog.filenames() {
                let path = filename.to_string_lossy().into_owned();
                if !selected.iter().any(|existing| existing == &path) {
                    selected.push(path);
                }
            }

            mods_entry_for_picker.set_text(&selected.join(";"));
        }
        dialog.close();
    });

    let bin_chooser_clone = bin_chooser.clone();
    let iwad_chooser_clone = iwad_chooser.clone();
    let mods_entry_clone = mods_entry.clone();
    let status_label_clone = status_label.clone();

    launch_btn.connect_clicked(move |_| {
        let bin_path = bin_chooser_clone.filename();
        let iwad_path = iwad_chooser_clone.filename();

        let bin = match bin_path {
            Some(p) => p.to_string_lossy().to_string(),
            None => {
                status_label_clone.set_text("Error: Please select the UZDoom binary.");
                return;
            }
        };

        let iwad = match iwad_path {
            Some(p) => p.to_string_lossy().to_string(),
            None => {
                status_label_clone.set_text("Error: Please select an IWAD file.");
                return;
            }
        };

        let mods = parse_mod_paths(&mods_entry_clone.text());
        if let Err(e) = validate_launch_paths(&bin, &iwad, &mods) {
            status_label_clone.set_text(&format!("Error: {}", e));
            return;
        }

        if let Err(e) = ensure_executable(&bin) {
            status_label_clone.set_text(&format!("Error: {}", e));
            return;
        }

        let mut cmd = Command::new(&bin);
        cmd.arg("-iwad").arg(&iwad);

        if !mods.is_empty() {
            cmd.arg("-file");
            for m in &mods {
                cmd.arg(m);
            }
        }

        match cmd.spawn() {
            Ok(_) => {
                status_label_clone.set_text("UZDoom launched successfully.");
            }
            Err(e) => {
                status_label_clone.set_text(&format!("Failed to launch: {}", e));
            }
        }
    });

    window.set_child(Some(&vbox));
    window.show_all();
}

#[cfg(test)]
mod tests {
    use super::{parse_mod_paths, validate_launch_paths};
    use std::fs;

    #[test]
    fn parses_mod_paths_and_removes_empty_entries() {
        assert_eq!(
            parse_mod_paths(" first.pk3 ; ;second.wad; "),
            vec![String::from("first.pk3"), String::from("second.wad")]
        );
    }

    #[test]
    fn validates_missing_executable_and_iwad_paths() {
        let err = validate_launch_paths("/missing/uzdoom", "/missing/doom2.wad", &[]);
        assert!(err.unwrap_err().contains("executable"));
    }

    #[test]
    fn validates_existing_launch_paths() {
        let dir = std::env::temp_dir().join(format!("uzdoom-loader-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let executable = dir.join("uzdoom");
        let iwad = dir.join("doom2.wad");
        let mod_file = dir.join("mod.pk3");
        fs::write(&executable, "").unwrap();
        fs::write(&iwad, "").unwrap();
        fs::write(&mod_file, "").unwrap();

        assert!(validate_launch_paths(
            executable.to_str().unwrap(),
            iwad.to_str().unwrap(),
            &[mod_file.to_string_lossy().into_owned()]
        )
        .is_ok());

        fs::remove_dir_all(dir).unwrap();
    }
}
