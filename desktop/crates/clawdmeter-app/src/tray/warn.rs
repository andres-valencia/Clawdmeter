//! This fork: a desktop notification when an account can't be read (signed
//! out, or its reads keep failing), once per problem. On Windows it is the
//! tray icon's balloon, which Windows 10 and 11 show as a notification under
//! the app's name; elsewhere it is only logged.

use clawdmeter_core::Settings;
use tray_icon::TrayIcon;

use crate::ipc::AccountProblem;

/// The problems to warn about: those not warned of yet, or grown from "no
/// data" into "sign in". `warned` becomes `now`, so a problem that clears
/// and comes back is told again.
pub fn new_problems(warned: &mut Vec<AccountProblem>, now: &[AccountProblem]) -> Vec<AccountProblem> {
    let fresh =
        now.iter().filter(|p| !warned.iter().any(|w| w.dir == p.dir && (w.sign_in || !p.sign_in))).cloned().collect();
    *warned = now.to_vec();
    fresh
}

/// The account's label, as the device shows it.
pub fn label(settings: &Settings, dir: &str) -> String {
    settings
        .config_dirs
        .iter()
        .position(|d| d.display().to_string() == dir)
        .map_or_else(|| dir.to_owned(), |i| settings.account_label(i))
}

/// What the notification says.
pub fn text(label: &str, p: &AccountProblem) -> String {
    if p.sign_in {
        format!("{label}: Claude Code is signed out of this account. Sign in again to see its usage.")
    } else {
        format!("{label}: this account's usage can't be read. Clawdmeter keeps trying.")
    }
}

/// Show the notification. False when it couldn't be shown.
#[cfg(target_os = "windows")]
pub fn show(tray: &TrayIcon, title: &str, body: &str) -> bool {
    use windows_sys::Win32::UI::Shell::{Shell_NotifyIconW, NIF_INFO, NIIF_WARNING, NIM_MODIFY, NOTIFYICONDATAW};

    fn fill(dst: &mut [u16], s: &str) {
        let n = dst.len() - 1;
        for (d, c) in dst.iter_mut().zip(s.encode_utf16().take(n)) {
            *d = c;
        }
    }
    // SAFETY: a plain C struct; all-zero is its documented empty value.
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = tray.window_handle() as _;
    nid.uFlags = NIF_INFO;
    nid.dwInfoFlags = NIIF_WARNING;
    fill(&mut nid.szInfoTitle, title);
    fill(&mut nid.szInfo, body);
    // tray-icon numbers its icons from 1 and keeps the number to itself;
    // on the icon's own window only our icon's number answers.
    (1..=8).any(|id| {
        nid.uID = id;
        // SAFETY: `nid` is a valid, initialised NOTIFYICONDATAW.
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid) != 0 }
    })
}

/// Show the notification. False when it couldn't be shown.
#[cfg(not(target_os = "windows"))]
pub fn show(_tray: &TrayIcon, _title: &str, _body: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(dir: &str, sign_in: bool) -> AccountProblem {
        AccountProblem { dir: dir.into(), sign_in }
    }

    #[test]
    fn each_problem_is_told_once() {
        let mut warned = Vec::new();
        assert_eq!(new_problems(&mut warned, &[p("b", false)]), vec![p("b", false)]);
        assert!(new_problems(&mut warned, &[p("b", false)]).is_empty());
        // Worse: told again. Better again: not.
        assert_eq!(new_problems(&mut warned, &[p("b", true)]), vec![p("b", true)]);
        assert!(new_problems(&mut warned, &[p("b", false)]).is_empty());
        // Cleared, then back: told again.
        assert!(new_problems(&mut warned, &[]).is_empty());
        assert_eq!(new_problems(&mut warned, &[p("b", false), p("c", true)]), vec![p("b", false), p("c", true)]);
    }

    #[test]
    fn texts() {
        assert!(text("Personal", &p("b", true)).starts_with("Personal: Claude Code is signed out"));
        assert!(text("Personal", &p("b", false)).contains("keeps trying"));
    }
}
