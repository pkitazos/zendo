use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication};

pub fn activate(pid: libc::pid_t) -> bool {
    NSRunningApplication::runningApplicationWithProcessIdentifier(pid).is_some_and(|app| {
        app.activateWithOptions(NSApplicationActivationOptions::ActivateAllWindows)
    })
}
