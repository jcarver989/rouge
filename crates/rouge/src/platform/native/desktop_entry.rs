use crate::app::Identity;
use crate::platform::warn;
use std::env::{current_exe, home_dir, var_os};
use std::fs::{create_dir_all, read, write};
use std::io::Error as IoError;
use std::path::{Path, PathBuf};

pub(crate) fn register(identity: &Identity, icon: Option<&[u8]>) {
    if let Err(error) = try_register(identity, icon) {
        warn(&format!("failed to register the desktop entry: {error}"));
    }
}

fn try_register(identity: &Identity, icon: Option<&[u8]>) -> Result<(), IoError> {
    let Some(data) = data_dir() else {
        return Ok(());
    };
    let exe = current_exe()?;
    let icon = icon
        .map(|png| {
            let path = data.join("icons").join(format!("{}.png", identity.id));
            write_if_changed(&path, png).map(|()| path)
        })
        .transpose()?;
    let icon = icon.as_deref().map(utf8).transpose()?;
    let path = data
        .join("applications")
        .join(format!("{}.desktop", identity.id));
    write_if_changed(&path, entry(identity, utf8(&exe)?, icon).as_bytes())
}

fn utf8(path: &Path) -> Result<&str, IoError> {
    path.to_str()
        .ok_or_else(|| IoError::other(format!("{} is not UTF-8", path.display())))
}

fn data_dir() -> Option<PathBuf> {
    var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .or_else(|| home_dir().map(|home| home.join(".local").join("share")))
}

fn entry(identity: &Identity, exe: &str, icon: Option<&str>) -> String {
    let mut entry = format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={}\nStartupWMClass={}\nTerminal=false\n",
        value(&identity.name),
        value(&argument(exe)),
        value(&identity.id),
    );
    if let Some(icon) = icon {
        entry.push_str("Icon=");
        entry.push_str(&value(icon));
        entry.push('\n');
    }
    entry
}

fn argument(text: &str) -> String {
    let mut quoted = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '`' | '$' | '\\' => {
                quoted.push('\\');
                quoted.push(c);
            }
            '%' => quoted.push_str("%%"),
            _ => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

fn value(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\t' => escaped.push_str("\\t"),
            '\r' => escaped.push_str("\\r"),
            _ => escaped.push(c),
        }
    }
    escaped
}

fn write_if_changed(path: &Path, contents: &[u8]) -> Result<(), IoError> {
    if read(path).is_ok_and(|existing| existing == contents) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        create_dir_all(dir)?;
    }
    write(path, contents)
}
