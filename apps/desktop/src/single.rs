//! Lets Yapadoo run only once. Opening it again brings up the window of the one that runs.

use std::io::{Read as _, Write as _};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use interprocess::local_socket::{GenericFilePath, GenericNamespaced, ListenerOptions, Name, prelude::*};

static LET_GO: AtomicBool = AtomicBool::new(false);
static SOCKET: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);

/// Each user of this computer has their own.
fn path() -> std::path::PathBuf {
    let folder = std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, Into::into);
    folder.join("app.yapadoo.sock")
}

fn name() -> std::io::Result<Name<'static>> {
    if cfg!(windows) {
        let user = std::env::var("USERNAME").unwrap_or_default();
        format!("app.yapadoo.{user}").to_ns_name::<GenericNamespaced>()
    } else {
        path().to_fs_name::<GenericFilePath>()
    }
}

/// Returns false if Yapadoo already runs, after telling it to come up. Otherwise calls `again` whenever it's opened again.
pub fn is_first(again: impl Fn() + Send + 'static) -> bool {
    let Ok(name) = name() else { return true };
    if let Ok(mut running) = LocalSocketStream::connect(name.clone()) {
        return running.write_all(b"open").is_err();
    }
    let Ok(listener) = ListenerOptions::new().name(name).try_overwrite(true).create_sync() else {
        return true;
    };
    *SOCKET.lock().expect("no code panics while holding this") = Some(path());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            if LET_GO.load(Ordering::SeqCst) {
                return;
            }
            let mut message = [0; 4];
            if stream.is_ok_and(|mut stream| stream.read_exact(&mut message).is_ok()) && message == *b"open" {
                again();
            }
        }
    });
    true
}

/// Lets the next one start while this one is closing.
pub fn let_go() {
    LET_GO.store(true, Ordering::SeqCst);
    // Wakes up the listener, which then ends.
    if let Ok(name) = name() {
        let _ = LocalSocketStream::connect(name);
    }
    if let Some(path) = SOCKET.lock().expect("no code panics while holding this").take() {
        let _ = std::fs::remove_file(path);
    }
}
