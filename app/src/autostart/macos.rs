use super::{ARG_INACTIVE, ARG_MINIMIZED, Entry};
use std::fmt::Write as _;
use std::io;
use std::path::{Path, PathBuf};

fn label(entry: &Entry) -> String {
    format!("com.{}.app.login", entry.name)
}

fn file(entry: &Entry) -> Option<PathBuf> {
    (!entry.run_key.is_empty())
        .then(|| Path::new(&entry.run_key).join(format!("{}.plist", label(entry))))
}

fn xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub(super) fn launch_agent(entry: &Entry, exe: &Path, start_minimized: bool) -> io::Result<String> {
    let path = |path: &Path| {
        path.to_str()
            .map(xml)
            .ok_or_else(|| io::Error::other("login item path is not UTF-8"))
    };
    let label = xml(&label(entry));
    let mut plist = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\"><dict>\n\
         <key>Label</key><string>{label}</string>\n\
         <key>RunAtLoad</key><true/>\n\
         <key>LimitLoadToSessionType</key><string>Aqua</string>\n\
         <key>ProgramArguments</key><array>\n"
    );
    if let Some(dir) = exe.parent().filter(|dir| dir.ends_with("Contents/MacOS"))
        && let Some(bundle) = dir
            .parent()
            .and_then(Path::parent)
            .filter(|dir| dir.extension().is_some_and(|ext| ext == "app"))
    {
        // LaunchServices gives the app its bundle identity. open exits independently of the app process.
        let bundle = path(bundle)?;
        writeln!(plist, "<string>/usr/bin/open</string><string>-g</string><string>-a</string><string>{bundle}</string><string>--args</string>").unwrap();
    } else {
        writeln!(plist, "<string>{}</string>", path(exe)?).unwrap();
    }
    writeln!(plist, "<string>{ARG_INACTIVE}</string>").unwrap();
    if start_minimized {
        writeln!(plist, "<string>{ARG_MINIMIZED}</string>").unwrap();
    }
    plist.push_str("</array>\n</dict></plist>\n");
    Ok(plist)
}

pub(super) fn run_value(entry: &Entry) -> Option<String> {
    std::fs::read_to_string(file(entry)?).ok()
}

pub(super) fn approved_record(_: &Entry) -> Option<Vec<u8>> {
    None
}

pub(super) fn write_run(entry: &Entry, plist: &str) -> io::Result<()> {
    let target = file(entry).ok_or_else(|| io::Error::other("no user LaunchAgents folder"))?;
    std::fs::create_dir_all(&entry.run_key)?;
    let scratch = target.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&scratch, plist)?;
    std::fs::rename(&scratch, &target).inspect_err(|_| {
        let _ = std::fs::remove_file(&scratch);
    })
}

pub(super) fn delete_run(entry: &Entry) {
    if let Some(path) = file(entry) {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(test)]
pub(super) fn delete_tree(root: &str) {
    let _ = std::fs::remove_dir_all(root);
}
