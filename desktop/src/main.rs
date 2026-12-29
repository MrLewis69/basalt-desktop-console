#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod ui;

fn main() {
    unsafe {
        std::env::set_var("RUST_BACKTRACE", "1");
    }
    // Log panics instead of losing them: append to panic.log on Windows and
    // always chain the previous hook so the panic still reaches stderr.
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info.location().map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column())).unwrap_or_default();
        let message = format!("{info}\nlocation: {location}\nbacktrace:\n{:?}", std::backtrace::Backtrace::capture());
        #[cfg(windows)]
        if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
            let path = std::path::Path::new(&dir).join("BasaltDesktop").join("panic.log");
            if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                use std::io::Write;
                let _ = writeln!(file, "{message}\n");
            }
        }
        previous(info);
    }));
    basalt_desktop::host::Updates::startup();
    // One Basalt per data folder: a second start brings the open window forward and ends.
    let _instance;
    let raises = match basalt_desktop::host::profile().map(|dir| basalt_desktop::host::claim(&dir)) {
        Some(basalt_desktop::host::Claim::Mine { guard, raises }) => {
            _instance = guard;
            Some(raises)
        }
        Some(basalt_desktop::host::Claim::Taken) => return,
        Some(basalt_desktop::host::Claim::Stuck) => {
            eprintln!("Basalt is already open and did not answer.");
            ui::still_open();
            std::process::exit(1);
        }
        Some(basalt_desktop::host::Claim::Unchecked(e)) => {
            eprintln!("Could not check whether Basalt is already open: {e}");
            None
        }
        None => None,
    };
    ui::run(raises);
}
