//! Fathom as the default file browser.
//!
//! `NSFileViewer` (global defaults) names the app that "Show in Finder" /
//! "Reveal" in other apps (NSWorkspace's file-viewer calls) goes to. Giving
//! it back to Finder deletes the key.
//!
//! The app for *folders* (`public.folder`) can't be changed: macOS refuses
//! (paramErr -50) through both Launch Services and NSWorkspace, even when
//! asked to set Finder. Fathom still declares folders in Info.plist, so it
//! appears in Open With and takes folders dropped on its Dock icon.
//!
//! The requests arrive as Apple Events: the standard "open documents"
//! (tauri's RunEvent::Opened) and, for reveals, Finder's own misc/mvis event,
//! which we listen for ourselves. Requests that come before the window is
//! ready (Fathom launched by one) wait until the page asks for them.

use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

const BUNDLE_ID: &str = "uk.jrpc.fathom";

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Request {
    pub path: String,
    /// Show it selected in its folder (a file, or a "reveal"), rather than open it.
    pub reveal: bool,
}

static PENDING: Mutex<Vec<Request>> = Mutex::new(Vec::new());
static READY: AtomicBool = AtomicBool::new(false);

/// Hand requests to the page (or keep them until it's ready), and come forward.
pub fn deliver(app: &AppHandle, reqs: Vec<Request>) {
    if reqs.is_empty() {
        return;
    }
    if READY.load(Ordering::SeqCst) {
        let _ = app.emit("open-request", &reqs);
    } else {
        PENDING.lock().unwrap().extend(reqs);
    }
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// A plain folder (not a package like an .app) is opened; anything else is revealed.
fn request_for(path: String, force_reveal: bool) -> Request {
    let p = std::path::Path::new(&path);
    let is_folder = p.is_dir() && !is_package(p);
    Request { reveal: force_reveal || !is_folder, path }
}

fn is_package(p: &std::path::Path) -> bool {
    const PKG: &[&str] = &["app", "bundle", "framework", "plugin", "kext", "appex", "photoslibrary", "musiclibrary", "rtfd", "pages", "numbers", "key", "xcodeproj", "xcworkspace", "playground", "logicx", "fcpbundle"];
    p.extension().and_then(|e| e.to_str()).map(|e| PKG.contains(&e.to_ascii_lowercase().as_str())).unwrap_or(false)
}

/// Files and folders macOS asked us to open (RunEvent::Opened).
pub fn opened(app: &AppHandle, urls: &[tauri::Url]) {
    let reqs = urls.iter().filter_map(|u| u.to_file_path().ok()).map(|p| request_for(p.to_string_lossy().into_owned(), false)).collect();
    deliver(app, reqs);
}

/// The page is up: take what arrived before it was.
#[tauri::command]
pub fn viewer_take() -> Vec<Request> {
    READY.store(true, Ordering::SeqCst);
    std::mem::take(&mut *PENDING.lock().unwrap())
}

/// Is Fathom the default file viewer?
#[tauri::command]
pub fn viewer_status() -> bool {
    fathom_is_viewer()
}

/// Make Fathom the default file viewer (on) or give it back to Finder (off).
#[tauri::command]
pub fn viewer_set(on: bool) -> Result<bool, String> {
    if on {
        defaults(&["write", "-g", "NSFileViewer", "-string", BUNDLE_ID])?;
    } else if file_viewer().is_some() {
        defaults(&["delete", "-g", "NSFileViewer"])?;
    }
    Ok(fathom_is_viewer())
}

/// Is Fathom the file viewer? (Fathom's own Reveal in Finder must then ask Finder directly.)
pub fn fathom_is_viewer() -> bool {
    file_viewer().as_deref() == Some(BUNDLE_ID)
}

fn file_viewer() -> Option<String> {
    let o = std::process::Command::new("defaults").args(["read", "-g", "NSFileViewer"]).output().ok()?;
    let v = String::from_utf8_lossy(&o.stdout).trim().to_string();
    (o.status.success() && !v.is_empty()).then_some(v)
}

fn defaults(args: &[&str]) -> Result<(), String> {
    let o = std::process::Command::new("defaults").args(args).output().map_err(|e| format!("Couldn't run defaults: {e}"))?;
    if o.status.success() {
        Ok(())
    } else {
        Err(format!("defaults {} failed: {}", args.join(" "), String::from_utf8_lossy(&o.stderr).trim()))
    }
}

pub fn install(app: &AppHandle) {
    mac::install_reveal_handler(app.clone());
}

#[cfg(target_os = "macos")]
mod mac {
    use super::{deliver, request_for};
    use objc2::rc::Retained;
    use objc2::runtime::{NSObject, NSObjectProtocol};
    use objc2::{define_class, msg_send, sel, AnyThread, DefinedClass};
    use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager, NSURL};
    use tauri::AppHandle;

    const fn four(c: &[u8; 4]) -> u32 {
        u32::from_be_bytes(*c)
    }
    const K_MISC: u32 = four(b"misc"); // kAEMiscStandards
    const K_MVIS: u32 = four(b"mvis"); // kAEMakeObjectsVisible ("reveal")
    const K_DIRECT: u32 = four(b"----"); // keyDirectObject
    const K_FURL: u32 = four(b"furl"); // typeFileURL
    pub struct Ivars {
        app: AppHandle,
    }

    define_class!(
        #[unsafe(super(NSObject))]
        #[name = "FathomRevealHandler"]
        #[ivars = Ivars]
        pub struct RevealHandler;

        unsafe impl NSObjectProtocol for RevealHandler {}

        impl RevealHandler {
            #[unsafe(method(handleReveal:withReplyEvent:))]
            fn handle_reveal(&self, event: &NSAppleEventDescriptor, _reply: &NSAppleEventDescriptor) {
                let reqs = paths_in(event).into_iter().map(|p| request_for(p, true)).collect();
                deliver(&self.ivars().app, reqs);
            }
        }
    );

    /// The file paths in an Apple Event's direct object (one item or a list).
    /// (Plain messages: objc2 gates these methods behind Carbon type features.)
    fn paths_in(event: &NSAppleEventDescriptor) -> Vec<String> {
        let direct: Option<Retained<NSAppleEventDescriptor>> = unsafe { msg_send![event, paramDescriptorForKeyword: K_DIRECT] };
        let Some(direct) = direct else { return vec![] };
        let n: isize = unsafe { msg_send![&*direct, numberOfItems] };
        let items: Vec<Retained<NSAppleEventDescriptor>> = if n > 0 {
            (1..=n).filter_map(|i| unsafe { msg_send![&*direct, descriptorAtIndex: i] }).collect()
        } else {
            vec![direct]
        };
        items
            .iter()
            .filter_map(|d| -> Option<Retained<NSAppleEventDescriptor>> { unsafe { msg_send![&**d, coerceToDescriptorType: K_FURL] } })
            .filter_map(|d| {
                let url: Option<Retained<NSURL>> = unsafe { msg_send![&*d, fileURL] };
                url?.path().map(|p| p.to_string())
            })
            .collect()
    }

    pub fn install_reveal_handler(app: AppHandle) {
        let h = RevealHandler::alloc().set_ivars(Ivars { app });
        let h: Retained<RevealHandler> = unsafe { msg_send![super(h), init] };
        let mgr = NSAppleEventManager::sharedAppleEventManager();
        unsafe {
            let _: () = msg_send![&*mgr, setEventHandler: &*h, andSelector: sel!(handleReveal:withReplyEvent:), forEventClass: K_MISC, andEventID: K_MVIS];
        }
        // The event manager doesn't keep its handler alive: we do, for good.
        std::mem::forget(h);
    }
}

#[cfg(not(target_os = "macos"))]
mod mac {
    use tauri::AppHandle;
    pub fn install_reveal_handler(_: AppHandle) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_open_files_and_packages_reveal() {
        let d = std::env::temp_dir().join(format!("fathom-viewer-{}", std::process::id()));
        let app = d.join("X.app");
        std::fs::create_dir_all(&app).unwrap();
        let f = d.join("a.txt");
        std::fs::write(&f, "x").unwrap();
        let s = |p: &std::path::Path| p.to_string_lossy().into_owned();
        assert!(!request_for(s(&d), false).reveal);
        assert!(request_for(s(&d), true).reveal);
        assert!(request_for(s(&f), false).reveal);
        assert!(request_for(s(&app), false).reveal);
        std::fs::remove_dir_all(&d).ok();
    }
}
