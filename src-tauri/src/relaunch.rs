//! Chromium/Electron "Restart live" support for Off-record pins and remembered apps.
//!
//! Strictly follows `CLAUDE.md`:
//! - Detects Chromium/Electron windows solely by window class (`Chrome_WidgetWin_*`).
//! - Never reads other processes' memory or command lines.
//! - Never edits other apps' shortcuts, files, or registry keys.
//! - Restart live is consent to close and, after a grace period, end that app instance.

use crate::core::{Effect, Hwnd, Result, exe_matches};
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    ffi::{OsStr, c_void},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        Storage::{FileSystem::*, Packaging::Appx::GetApplicationUserModelId},
        System::{
            Com::*, Diagnostics::ToolHelp::*, IO::DeviceIoControl, Ioctl::FSCTL_GET_REPARSE_POINT,
            Threading::*,
        },
        UI::{
            Shell::{AO_NONE, ApplicationActivationManager, IApplicationActivationManager},
            WindowsAndMessaging::*,
        },
    },
    core::{HSTRING, PCWSTR, PWSTR},
};

pub const LIVE_FLAG: &str = "--disable-backgrounding-occluded-windows";
pub const CLOSE_GRACE: Duration = Duration::from_secs(3);
pub const RELAUNCH_WINDOW_TIMEOUT: Duration = Duration::from_secs(20);
pub const RELAUNCH_SETTLE: Duration = Duration::from_millis(250);
pub const LIVE_LAUNCH_TTL: Duration = Duration::from_secs(30);

const IO_REPARSE_TAG_APPEXECLINK: u32 = 0x8000_001B;

/// Detects Chromium / Electron / CEF / Owl Shell top-level windows by class name.
pub fn is_chromium_class(class_name: &str) -> bool {
    class_name.starts_with("Chrome_WidgetWin_")
}

#[derive(Debug, PartialEq, Eq)]
pub enum OffRecordAction {
    Mirror,
    Confirm,
    Restart,
}

pub fn off_record_action(class_name: &str, already_live: bool, consented: bool) -> OffRecordAction {
    if !is_chromium_class(class_name) || already_live {
        OffRecordAction::Mirror
    } else if consented {
        OffRecordAction::Restart
    } else {
        OffRecordAction::Confirm
    }
}

/// Returns true when the executable path lives inside the MSIX `WindowsApps` tree.
pub fn is_windows_apps_exe(exe: &str) -> bool {
    let normalized = exe.trim().replace('/', "\\").to_ascii_lowercase();
    normalized.contains("\\windowsapps\\")
}

/// Extracts `<Name>_<PublisherId>` (the MSIX Package Family Name) from an executable path
/// under `...\WindowsApps\<Name>_<Version>_<Arch>_<ResourceId>_<PublisherId>\...`.
pub fn package_family_from_exe(exe: &str) -> Option<String> {
    let normalized = exe.trim().replace('/', "\\");
    let lower = normalized.to_ascii_lowercase();
    let marker = "\\windowsapps\\";
    let start = lower.find(marker)? + marker.len();
    let rest = &normalized[start..];
    let folder = rest.split('\\').next()?.trim();
    let mut parts = folder.split('_');
    let name = parts.next()?.trim();
    let publisher = folder.rsplit('_').next()?.trim();
    if name.is_empty()
        || publisher.is_empty()
        || folder.matches('_').count() < 2
        || name.eq_ignore_ascii_case(publisher)
    {
        return None;
    }
    Some(format!("{name}_{publisher}"))
}

/// Extracts the Package Family Name prefix (before `!`) from an Application User Model ID.
pub fn package_family_from_aumid(aumid: &str) -> Option<&str> {
    let (family, app_id) = aumid.trim().split_once('!')?;
    if family.is_empty() || app_id.is_empty() {
        return None;
    }
    Some(family)
}

fn exe_file_name(path: &str) -> &str {
    let trimmed = path.trim();
    trimmed.rsplit(['\\', '/']).next().unwrap_or(trimmed)
}

/// Quotes one argument for Windows `CommandLineToArgvW` / `CreateProcessW`.
pub fn quote_win_arg(arg: &str) -> String {
    if !arg.is_empty()
        && !arg
            .chars()
            .any(|c| matches!(c, ' ' | '\t' | '\n' | '\r' | '"'))
    {
        return arg.to_string();
    }
    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    let mut backslashes = 0usize;
    for ch in arg.chars() {
        match ch {
            '\\' => backslashes += 1,
            '"' => {
                for _ in 0..(backslashes * 2 + 1) {
                    out.push('\\');
                }
                out.push('"');
                backslashes = 0;
            }
            _ => {
                for _ in 0..backslashes {
                    out.push('\\');
                }
                backslashes = 0;
                out.push(ch);
            }
        }
    }
    for _ in 0..(backslashes * 2) {
        out.push('\\');
    }
    out.push('"');
    out
}

/// Builds the argument list, preserving any supplied arguments and ensuring
/// `--disable-backgrounding-occluded-windows` appears once when requested.
pub fn build_args(extra_args: &[String], include_live_flag: bool) -> Vec<String> {
    let mut args: Vec<String> = extra_args
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect();
    if include_live_flag && !args.iter().any(|a| a.eq_ignore_ascii_case(LIVE_FLAG)) {
        args.push(LIVE_FLAG.to_string());
    }
    args
}

pub fn build_arguments_string(extra_args: &[String], include_live_flag: bool) -> String {
    build_args(extra_args, include_live_flag)
        .iter()
        .map(|a| quote_win_arg(a))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn build_command_line(exe: &str, extra_args: &[String], include_live_flag: bool) -> String {
    let mut cmd = quote_win_arg(exe.trim());
    let args = build_arguments_string(extra_args, include_live_flag);
    if !args.is_empty() {
        cmd.push(' ');
        cmd.push_str(&args);
    }
    cmd
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchPlan {
    Process {
        executable: String,
        command_line: String,
    },
    ActivateAumid {
        aumid: String,
        arguments: String,
    },
}

/// Decides how to launch an executable or packaged MSIX application.
///
/// For MSIX `Windows.FullTrustApplication` apps (such as ChatGPT Desktop and Claude Desktop),
/// `IApplicationActivationManager::ActivateApplication` can ignore raw command-line arguments,
/// whereas the Windows App Execution Alias (`CreateProcessW` on
/// `%LOCALAPPDATA%\Microsoft\WindowsApps\<PFN>\<alias>.exe`) delivers Win32 arguments directly
/// with full package identity. Therefore:
/// - When launching an MSIX app with arguments (e.g. `--disable-backgrounding-occluded-windows`),
///   prefer the App Execution Alias if present, falling back to `ActivateApplication(aumid, args)`.
/// - When launching an MSIX app with no arguments, prefer `ActivateApplication(aumid, "")`,
///   falling back to the App Execution Alias.
/// - For regular desktop executables, always launch directly via `CreateProcessW`.
pub fn plan_launch(
    exe: &str,
    aumid: Option<&str>,
    alias_path: Option<&str>,
    extra_args: &[String],
    include_live_flag: bool,
) -> Result<LaunchPlan> {
    let exe = exe.trim();
    let aumid = aumid.map(str::trim).filter(|s| !s.is_empty());
    let alias = alias_path.map(str::trim).filter(|s| !s.is_empty());
    let packaged = is_windows_apps_exe(exe) || aumid.is_some();

    if packaged {
        let args_str = build_arguments_string(extra_args, include_live_flag);
        let needs_args = !args_str.is_empty();
        if needs_args {
            if let Some(alias_exe) = alias {
                return Ok(LaunchPlan::Process {
                    executable: alias_exe.to_string(),
                    command_line: build_command_line(alias_exe, extra_args, include_live_flag),
                });
            }
            if let Some(id) = aumid {
                return Ok(LaunchPlan::ActivateAumid {
                    aumid: id.to_string(),
                    arguments: args_str,
                });
            }
            return Err("Couldn't find a way to launch this packaged app.".into());
        }
        if let Some(id) = aumid {
            return Ok(LaunchPlan::ActivateAumid {
                aumid: id.to_string(),
                arguments: String::new(),
            });
        }
        if let Some(alias_exe) = alias {
            return Ok(LaunchPlan::Process {
                executable: alias_exe.to_string(),
                command_line: build_command_line(alias_exe, &[], false),
            });
        }
        return Err("Couldn't find a way to launch this packaged app.".into());
    }

    if exe.is_empty() {
        return Err("Missing application executable path.".into());
    }
    Ok(LaunchPlan::Process {
        executable: exe.to_string(),
        command_line: build_command_line(exe, extra_args, include_live_flag),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppExecLink {
    pub package_family: String,
    pub aumid: String,
    pub target_exe: String,
}

/// Parses the `DataBuffer` of an `IO_REPARSE_TAG_APPEXECLINK` (version 3) reparse point:
/// `u32 version (3)` followed by three NUL-terminated UTF-16LE strings:
/// `package_family`, `aumid`, and `target_exe`.
pub fn parse_app_exec_link(data: &[u8]) -> Option<AppExecLink> {
    if data.len() < 10 {
        return None;
    }
    let version = u32::from_le_bytes(data[0..4].try_into().ok()?);
    if version != 3 {
        return None;
    }
    let words: Vec<u16> = data[4..]
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect();
    let mut iter = words.split(|&w| w == 0);
    let package_family = String::from_utf16(iter.next()?).ok()?;
    let aumid = String::from_utf16(iter.next()?).ok()?;
    let target_exe = String::from_utf16(iter.next()?).ok()?;
    if package_family.is_empty() || aumid.is_empty() || target_exe.is_empty() {
        return None;
    }
    Some(AppExecLink {
        package_family,
        aumid,
        target_exe,
    })
}

fn read_app_exec_link(path: &Path) -> Option<AppExecLink> {
    let wide = wide_nul(path.as_os_str());
    unsafe {
        let handle = CreateFileW(
            PCWSTR(wide.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS,
            None,
        )
        .ok()?;
        let mut buf = vec![0u8; 16 * 1024];
        let mut returned = 0u32;
        let ok = DeviceIoControl(
            handle,
            FSCTL_GET_REPARSE_POINT,
            None,
            0,
            Some(buf.as_mut_ptr().cast()),
            buf.len() as u32,
            Some(&mut returned),
            None,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok || (returned as usize) < 8 {
            return None;
        }
        let tag = u32::from_le_bytes(buf[0..4].try_into().ok()?);
        let data_len = u16::from_le_bytes(buf[4..6].try_into().ok()?) as usize;
        if tag != IO_REPARSE_TAG_APPEXECLINK || 8 + data_len > returned as usize {
            return None;
        }
        parse_app_exec_link(&buf[8..8 + data_len])
    }
}

fn pick_best_alias<'a>(
    candidates: &'a [(PathBuf, AppExecLink)],
    exe: &str,
    aumid: Option<&str>,
    package_family: Option<&str>,
) -> Option<&'a Path> {
    let aumid = aumid.map(str::trim).filter(|s| !s.is_empty());
    let target_name = exe_file_name(exe);
    if let Some(id) = aumid
        && let Some((path, _)) = candidates
            .iter()
            .find(|(_, link)| link.aumid.eq_ignore_ascii_case(id))
    {
        return Some(path.as_path());
    }
    if !exe.trim().is_empty()
        && let Some((path, _)) = candidates
            .iter()
            .find(|(_, link)| exe_matches(&link.target_exe, exe))
    {
        return Some(path.as_path());
    }
    if let Some(pfn) = package_family
        && !target_name.is_empty()
        && let Some((path, _)) = candidates.iter().find(|(_, link)| {
            link.package_family.eq_ignore_ascii_case(pfn)
                && exe_file_name(&link.target_exe).eq_ignore_ascii_case(target_name)
        })
    {
        return Some(path.as_path());
    }
    None
}

/// Resolves the Windows App Execution Alias (`%LOCALAPPDATA%\Microsoft\WindowsApps\...`)
/// matching a packaged app's AUMID or executable path.
pub fn find_app_execution_alias(exe: &str, aumid: Option<&str>) -> Option<String> {
    let local_app_data = std::env::var_os("LOCALAPPDATA")?;
    let base = PathBuf::from(local_app_data)
        .join("Microsoft")
        .join("WindowsApps");
    let pfn = aumid
        .and_then(package_family_from_aumid)
        .map(ToString::to_string)
        .or_else(|| package_family_from_exe(exe));

    let mut search_dirs = Vec::new();
    if let Some(family) = &pfn {
        search_dirs.push(base.join(family));
    }
    search_dirs.push(base);

    for dir in search_dirs {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut candidates = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
                && let Some(link) = read_app_exec_link(&path)
            {
                candidates.push((path, link));
            }
        }
        if let Some(best) = pick_best_alias(&candidates, exe, aumid, pfn.as_deref()) {
            return Some(best.to_string_lossy().into_owned());
        }
    }
    None
}

/// Queries the Application User Model ID (AUMID) of a packaged process via
/// `GetApplicationUserModelId`. Returns `None` for normal unpackaged processes.
pub fn process_aumid(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut len = 0u32;
        let first = GetApplicationUserModelId(process, &mut len, None);
        if first != ERROR_INSUFFICIENT_BUFFER || len == 0 {
            let _ = CloseHandle(process);
            return None;
        }
        let mut buf = vec![0u16; len as usize];
        let second = GetApplicationUserModelId(process, &mut len, Some(PWSTR(buf.as_mut_ptr())));
        let _ = CloseHandle(process);
        if second != ERROR_SUCCESS {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let aumid = String::from_utf16_lossy(&buf[..end]);
        (!aumid.is_empty()).then_some(aumid)
    }
}

/// Returns the process creation timestamp (100 ns intervals since 1601) using only
/// `PROCESS_QUERY_LIMITED_INFORMATION`, used to prevent PID-reuse false matches.
pub fn process_creation_time(pid: u32) -> Option<u64> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut created, mut exited, mut kernel, mut user) = Default::default();
        let ok =
            GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user).is_ok();
        let _ = CloseHandle(process);
        ok.then_some(((created.dwHighDateTime as u64) << 32) | (created.dwLowDateTime as u64))
    }
}

/// Returns true if the specific process instance `(pid, expected_creation)` is still running.
pub fn is_process_alive(pid: u32, expected_creation: Option<u64>) -> bool {
    if pid == 0 {
        return false;
    }
    unsafe {
        let process = match OpenProcess(
            PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            pid,
        ) {
            Ok(process) => process,
            // Access denied is not proof of exit. Keep the job in close/end so
            // an inaccessible survivor cannot be mistaken for a clean restart.
            Err(e) => return e.code() != ERROR_INVALID_PARAMETER.to_hresult(),
        };
        let running = WaitForSingleObject(process, 0) == WAIT_TIMEOUT;
        let matches_creation = if let Some(expected) = expected_creation {
            let (mut created, mut exited, mut kernel, mut user) = Default::default();
            GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user).is_err()
                || (((created.dwHighDateTime as u64) << 32) | (created.dwLowDateTime as u64))
                    == expected
        } else {
            true
        };
        let _ = CloseHandle(process);
        running && matches_creation
    }
}

/// Sends `WM_CLOSE` to user-facing top-level windows owned by `pid`.
/// Hidden helper HWNDs can own the tray icon; closing those can orphan a tray-hidden app.
pub fn request_close_process(pid: u32) -> usize {
    if pid == 0 || pid == std::process::id() {
        return 0;
    }
    struct Collect {
        pid: u32,
        hwnds: Vec<HWND>,
    }
    unsafe extern "system" fn enum_proc(h: HWND, param: LPARAM) -> windows::core::BOOL {
        crate::diagnostics::callback(
            "relaunch-enum-close",
            || FALSE,
            || {
                let state = unsafe { &mut *(param.0 as *mut Collect) };
                let mut wpid = 0u32;
                unsafe {
                    GetWindowThreadProcessId(h, Some(&mut wpid));
                }
                if wpid == state.pid
                    && unsafe { IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() }
                {
                    state.hwnds.push(h);
                }
                TRUE
            },
        )
    }
    let mut collect = Collect {
        pid,
        hwnds: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM((&raw mut collect) as isize));
    }
    let mut sent = 0usize;
    for h in collect.hwnds {
        unsafe {
            if PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok() {
                sent += 1;
            }
        }
    }
    sent
}

/// Reopen through the app's own single-instance handler. External ShowWindow can
/// leave Electron's internal visibility state inconsistent and its UI unresponsive.
pub fn recover_app(exe: &str, aumid: Option<&str>) -> Result<u32> {
    recover_app_on_desktop(exe, aumid, None)
}

fn recover_app_on_desktop(exe: &str, aumid: Option<&str>, desktop: Option<&str>) -> Result<u32> {
    let alias = if is_windows_apps_exe(exe) || aumid.is_some() {
        find_app_execution_alias(exe, aumid)
    } else {
        None
    };
    crate::diagnostics::record(
        "restart-recovery-route",
        if alias.is_some() {
            "app-execution-alias without live flag"
        } else if aumid.is_some() {
            "activate-application without live flag"
        } else {
            "executable without live flag"
        },
    );
    let plan = plan_recovery(exe, aumid, alias.as_deref())?;
    execute_launch_on_desktop(&plan, desktop)
}

fn plan_recovery(exe: &str, aumid: Option<&str>, alias: Option<&str>) -> Result<LaunchPlan> {
    // Prefer the same alias the owner used to recover Electron's internal shown state.
    if let Some(alias) = alias {
        return Ok(LaunchPlan::Process {
            executable: alias.into(),
            command_line: build_command_line(alias, &[], false),
        });
    }
    plan_launch(exe, aumid, None, &[], false)
}

/// Terminates a process covered by Restart live consent. Refuses PinGleam or a reused PID.
pub fn terminate_process(pid: u32, expected_creation: Option<u64>) -> Result<()> {
    if pid == 0 || pid == std::process::id() || expected_creation.is_none() {
        return Err("Cannot end this process.".into());
    }
    unsafe {
        let process = match OpenProcess(
            PROCESS_TERMINATE | PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            pid,
        ) {
            Ok(h) => h,
            Err(_) => {
                // Process may have already exited on its own.
                if !is_process_alive(pid, expected_creation) {
                    return Ok(());
                }
                return Err(
                    "Couldn't end the app. It may require administrator privileges.".into(),
                );
            }
        };
        if let Some(expected) = expected_creation {
            let (mut created, mut exited, mut kernel, mut user) = Default::default();
            let same = GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user)
                .is_ok()
                && (((created.dwHighDateTime as u64) << 32) | (created.dwLowDateTime as u64))
                    == expected;
            if !same {
                let _ = CloseHandle(process);
                return Ok(());
            }
        }
        if WaitForSingleObject(process, 0) == WAIT_OBJECT_0 {
            let _ = CloseHandle(process);
            return Ok(());
        }
        // Ending the root makes Electron children exit; TerminateProcess on a process that is
        // already exiting fails with access denied, so judge success by the exit, not the call.
        let _ = TerminateProcess(process, 1);
        let exited = WaitForSingleObject(process, 2000) == WAIT_OBJECT_0;
        let _ = CloseHandle(process);
        if exited {
            Ok(())
        } else {
            Err("Couldn't end the app.".into())
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ProcessInstance {
    pid: u32,
    parent: u32,
    created: u64,
}

/// Same-executable process tree, never a system-wide kill by executable name.
/// Creation times guard both ancestry and termination against PID reuse.
#[derive(Clone, Debug)]
pub struct AppInstance {
    exe: String,
    members: Vec<ProcessInstance>,
}

fn app_processes(exe: &str) -> Result<Vec<ProcessInstance>> {
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
            .map_err(|_| "Couldn't inspect the app processes.".to_string())?;
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut out = Vec::new();
        let mut next = Process32FirstW(snapshot, &mut entry);
        while next.is_ok() {
            let end = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
            if name.eq_ignore_ascii_case(exe_file_name(exe))
                && let Some(path) = crate::win::executable_path(entry.th32ProcessID)
                && exe_matches(&path, exe)
                && let Some(created) = process_creation_time(entry.th32ProcessID)
            {
                out.push(ProcessInstance {
                    pid: entry.th32ProcessID,
                    parent: entry.th32ParentProcessID,
                    created,
                });
            }
            next = Process32NextW(snapshot, &mut entry);
        }
        let _ = CloseHandle(snapshot);
        if next
            .as_ref()
            .is_err_and(|e| e.code() != ERROR_NO_MORE_FILES.to_hresult())
        {
            return Err("Couldn't inspect the app processes.".into());
        }
        Ok(out)
    }
}

fn extend_instance(members: &mut Vec<ProcessInstance>, snapshot: &[ProcessInstance]) {
    loop {
        let additions: Vec<_> = snapshot
            .iter()
            .copied()
            .filter(|child| {
                !members
                    .iter()
                    .any(|p| p.pid == child.pid && p.created == child.created)
                    && members.iter().any(|parent| {
                        child.parent == parent.pid
                            && child.created >= parent.created
                            && snapshot.contains(parent)
                    })
            })
            .collect();
        if additions.is_empty() {
            break;
        }
        members.extend(additions);
    }
}

impl AppInstance {
    pub fn capture(pid: u32, exe: &str) -> Result<Self> {
        let snapshot = app_processes(exe)?;
        let mut root = *snapshot
            .iter()
            .find(|p| p.pid == pid)
            .ok_or("Couldn't identify the app instance.")?;
        // A selected Electron window may belong to a child process.
        let mut visited = HashSet::new();
        while visited.insert(root.pid) {
            let Some(parent) = snapshot
                .iter()
                .find(|p| p.pid == root.parent && p.created <= root.created)
            else {
                break;
            };
            root = *parent;
        }
        let mut members = vec![root];
        extend_instance(&mut members, &snapshot);
        Ok(Self {
            exe: exe.into(),
            members,
        })
    }

    pub fn refresh(&mut self) -> Result<()> {
        extend_instance(&mut self.members, &app_processes(&self.exe)?);
        Ok(())
    }

    pub fn is_alive(&self) -> bool {
        self.members
            .iter()
            .any(|p| is_process_alive(p.pid, Some(p.created)))
    }

    pub fn request_close(&self) -> usize {
        self.members
            .iter()
            .filter(|p| is_process_alive(p.pid, Some(p.created)))
            .map(|p| request_close_process(p.pid))
            .sum()
    }

    pub fn end(&mut self) -> Result<()> {
        self.refresh()?;
        // Root first prevents the main process from replacing terminated renderers.
        for p in &self.members {
            terminate_process(p.pid, Some(p.created))?;
        }
        if self.is_alive() {
            return Err("Couldn't end the app.".into());
        }
        Ok(())
    }
}

fn wide_nul(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

/// Executes a `LaunchPlan` and returns the launched process ID.
pub fn execute_launch(plan: &LaunchPlan) -> Result<u32> {
    execute_launch_on_desktop(plan, None)
}

/// Executes a `LaunchPlan` (optionally targeting a specific Win32 desktop for tests).
fn execute_launch_on_desktop(plan: &LaunchPlan, desktop: Option<&str>) -> Result<u32> {
    match plan {
        LaunchPlan::Process {
            executable,
            command_line,
        } => {
            let app_w = wide_nul(executable);
            let mut cmd_w = wide_nul(command_line);
            let mut desk_w = desktop.map(wide_nul);
            let mut si = STARTUPINFOW {
                cb: size_of::<STARTUPINFOW>() as u32,
                ..Default::default()
            };
            if let Some(d) = desk_w.as_mut() {
                si.lpDesktop = PWSTR(d.as_mut_ptr());
            }
            let mut pi = PROCESS_INFORMATION::default();
            unsafe {
                CreateProcessW(
                    PCWSTR(app_w.as_ptr()),
                    Some(PWSTR(cmd_w.as_mut_ptr())),
                    None,
                    None,
                    false,
                    CREATE_NEW_PROCESS_GROUP,
                    None,
                    None,
                    &si,
                    &mut pi,
                )
                .map_err(|e| format!("Couldn't launch app: {e}"))?;
                let pid = pi.dwProcessId;
                let _ = CloseHandle(pi.hThread);
                let _ = CloseHandle(pi.hProcess);
                Ok(pid)
            }
        }
        LaunchPlan::ActivateAumid { aumid, arguments } => activate_aumid(aumid, arguments),
    }
}

fn activate_aumid(aumid: &str, arguments: &str) -> Result<u32> {
    unsafe {
        let com_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let should_uninit = com_hr.is_ok();
        let result = (|| -> Result<u32> {
            let manager: IApplicationActivationManager =
                CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER)
                    .map_err(|e| format!("Couldn't start app launcher: {e}"))?;
            let aumid_h = HSTRING::from(aumid);
            let args_h = HSTRING::from(arguments);
            let args_pcwstr = if arguments.is_empty() {
                PCWSTR::null()
            } else {
                PCWSTR(args_h.as_ptr())
            };
            manager
                .ActivateApplication(PCWSTR(aumid_h.as_ptr()), args_pcwstr, AO_NONE)
                .map_err(|e| format!("Couldn't launch packaged app: {e}"))
        })();
        if should_uninit {
            CoUninitialize();
        }
        result
    }
}

/// Checks whether a candidate window's executable/package matches the target app we relaunched.
pub fn app_matches_target(
    target_exe: &str,
    target_pfn: Option<&str>,
    candidate_exe: &str,
    candidate_pfn: Option<&str>,
) -> bool {
    if exe_matches(target_exe, candidate_exe) {
        return true;
    }
    if let (Some(a), Some(b)) = (target_pfn, candidate_pfn)
        && a.eq_ignore_ascii_case(b)
    {
        return exe_file_name(target_exe).eq_ignore_ascii_case(exe_file_name(candidate_exe));
    }
    false
}

/// Tracks processes that PinGleam itself launched with `--disable-backgrounding-occluded-windows`,
/// without ever inspecting foreign process memory or command lines.
#[derive(Default)]
pub struct LiveTracker {
    pids: HashMap<u32, Option<u64>>,
    pending: Vec<PendingLiveLaunch>,
}

#[derive(Clone, Debug)]
struct PendingLiveLaunch {
    exe: String,
    package_family: Option<String>,
    expires_at: Instant,
}

impl LiveTracker {
    pub fn record_pid(&mut self, pid: u32, creation_time: Option<u64>) {
        if pid != 0 {
            self.pids.insert(pid, creation_time);
        }
    }

    pub fn record_pending_launch(
        &mut self,
        exe: String,
        package_family: Option<String>,
        now: Instant,
    ) {
        self.pending.push(PendingLiveLaunch {
            exe,
            package_family,
            expires_at: now + LIVE_LAUNCH_TTL,
        });
    }

    pub fn is_live(&self, pid: u32, current_creation: Option<u64>) -> bool {
        let Some(recorded) = self.pids.get(&pid) else {
            return false;
        };
        match (recorded, current_creation) {
            (Some(a), Some(b)) => a == &b,
            _ => true,
        }
    }

    /// If a newly discovered window matches a recent PinGleam live launch, marks its PID live
    /// and returns true.
    pub fn claim_if_pending(
        &mut self,
        exe: &str,
        package_family: Option<&str>,
        pid: u32,
        creation_time: Option<u64>,
        now: Instant,
    ) -> bool {
        self.pending.retain(|p| p.expires_at > now);
        if self
            .pending
            .iter()
            .any(|p| app_matches_target(&p.exe, p.package_family.as_deref(), exe, package_family))
        {
            self.record_pid(pid, creation_time);
            return true;
        }
        false
    }

    pub fn cancel_pending_launch(&mut self, exe: &str, package_family: Option<&str>) {
        self.pending.retain(|p| {
            !app_matches_target(&p.exe, p.package_family.as_deref(), exe, package_family)
        });
    }

    pub fn prune(&mut self, mut alive: impl FnMut(u32, Option<u64>) -> bool, now: Instant) {
        self.pids.retain(|&pid, &mut created| alive(pid, created));
        self.pending.retain(|p| p.expires_at > now);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RestartPhase {
    Closing,
    Relaunching,
    Recovering,
    Failed,
}

#[derive(Clone, Debug)]
pub struct RestartJob {
    pub old_hwnd: Hwnd,
    pub pid: u32,
    pub creation_time: Option<u64>,
    pub instance: AppInstance,
    pub title: String,
    pub exe: String,
    pub icon: String,
    pub aumid: Option<String>,
    pub package_family: Option<String>,
    pub effect: Effect,
    pub remembered: bool,
    pub phase: RestartPhase,
    pub phase_changed_at: Instant,
    pub existing_hwnds: HashSet<Hwnd>,
    pub discovered: Option<(Hwnd, Instant)>,
    pub error: Option<String>,
    pub cancelled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickAction {
    Wait,
    EndApp,
    ReadyToRelaunch,
    TimedOutRelaunch,
    TimedOutRecovery,
}

impl RestartJob {
    /// Pure state transition tick for a `RestartJob`.
    pub fn advance(&mut self, process_alive: bool, now: Instant) -> TickAction {
        match self.phase {
            RestartPhase::Closing => {
                if !process_alive {
                    self.phase = RestartPhase::Relaunching;
                    self.phase_changed_at = now;
                    TickAction::ReadyToRelaunch
                } else if now.saturating_duration_since(self.phase_changed_at) >= CLOSE_GRACE {
                    TickAction::EndApp
                } else {
                    TickAction::Wait
                }
            }
            RestartPhase::Failed => TickAction::Wait,
            RestartPhase::Recovering => {
                if now.saturating_duration_since(self.phase_changed_at) >= RELAUNCH_WINDOW_TIMEOUT {
                    TickAction::TimedOutRecovery
                } else {
                    TickAction::Wait
                }
            }
            RestartPhase::Relaunching => {
                if now.saturating_duration_since(self.phase_changed_at) >= RELAUNCH_WINDOW_TIMEOUT {
                    TickAction::TimedOutRelaunch
                } else {
                    TickAction::Wait
                }
            }
        }
    }
}

/// Ensures unused c_void import is avoided while keeping platform abstractions clean.
const _: usize = size_of::<*mut c_void>();

#[cfg(test)]
#[path = "relaunch_tests.rs"]
mod fixture_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_chromium_window_classes_strictly() {
        assert!(is_chromium_class("Chrome_WidgetWin_0"));
        assert!(is_chromium_class("Chrome_WidgetWin_1"));
        assert!(is_chromium_class("Chrome_WidgetWin_2"));
        for other in [
            "",
            "Notepad",
            "ApplicationFrameWindow",
            "CabinetWClass",
            "Chrome_RenderWidgetHostHWND",
            "chrome_widgetwin_1",
            "MozillaWindowClass",
        ] {
            assert!(!is_chromium_class(other), "class={other:?}");
        }
    }

    #[test]
    fn detects_windows_apps_paths_and_extracts_package_family() {
        assert!(is_windows_apps_exe(
            r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe"
        ));
        assert!(is_windows_apps_exe(
            "c:/program files/windowsapps/Claude_19.39161.4.0_x64__pzs8sxrjxfjjc/app/Claude.exe"
        ));
        assert!(!is_windows_apps_exe(
            r"C:\Program Files\Google\Chrome\Application\chrome.exe"
        ));
        assert!(!is_windows_apps_exe(
            r"C:\Users\anand\AppData\Local\Programs\Microsoft VS Code\Code.exe"
        ));

        assert_eq!(
            package_family_from_exe(
                r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe"
            ).as_deref(),
            Some("OpenAI.Codex_2p2nqsd0c76g0")
        );
        assert_eq!(
            package_family_from_exe(
                r"C:\Program Files\WindowsApps\Claude_19.39161.4.0_x64__pzs8sxrjxfjjc\app\Claude.exe"
            ).as_deref(),
            Some("Claude_pzs8sxrjxfjjc")
        );
        assert_eq!(
            package_family_from_exe(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
            None
        );

        assert_eq!(
            package_family_from_aumid("OpenAI.Codex_2p2nqsd0c76g0!App"),
            Some("OpenAI.Codex_2p2nqsd0c76g0")
        );
        assert_eq!(package_family_from_aumid("NoBangHere"), None);
        assert_eq!(package_family_from_aumid("!App"), None);
    }

    #[test]
    fn quotes_windows_arguments_and_builds_launch_commands() {
        assert_eq!(quote_win_arg("--flag"), "--flag");
        assert_eq!(quote_win_arg(""), "\"\"");
        assert_eq!(
            quote_win_arg(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
            "\"C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe\""
        );
        assert_eq!(
            quote_win_arg(r#"--title="hello world""#),
            r#""--title=\"hello world\"""#
        );
        assert_eq!(
            quote_win_arg(r"C:\dir with space\"),
            r#""C:\dir with space\\""#
        );

        // Deduplicates LIVE_FLAG while preserving other args.
        let args = build_args(
            &[
                "--profile-directory=Work".into(),
                LIVE_FLAG.into(),
                "  ".into(),
            ],
            true,
        );
        assert_eq!(args, vec!["--profile-directory=Work", LIVE_FLAG]);

        let cmd = build_command_line(
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            &["--profile-directory=Default".into()],
            true,
        );
        assert_eq!(
            cmd,
            "\"C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe\" --profile-directory=Default --disable-backgrounding-occluded-windows"
        );
    }

    #[test]
    fn plans_launch_for_normal_and_msix_apps() {
        // Normal desktop exe with live flag.
        let chrome = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
        assert_eq!(
            plan_launch(chrome, None, None, &[], true).unwrap(),
            LaunchPlan::Process {
                executable: chrome.into(),
                command_line: format!("\"{chrome}\" {LIVE_FLAG}"),
            }
        );

        // Normal desktop exe without live flag (remembered non-off-record app).
        let notepad = r"C:\Windows\System32\notepad.exe";
        assert_eq!(
            plan_launch(notepad, None, None, &[], false).unwrap(),
            LaunchPlan::Process {
                executable: notepad.into(),
                command_line: notepad.into(),
            }
        );

        // MSIX app with live flag prefers App Execution Alias so args reach WinMain.
        let chatgpt_exe = r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe";
        let chatgpt_alias = r"C:\Users\me\AppData\Local\Microsoft\WindowsApps\OpenAI.Codex_2p2nqsd0c76g0\chatgpt-desktop.exe";
        assert_eq!(
            plan_launch(
                chatgpt_exe,
                Some("OpenAI.Codex_2p2nqsd0c76g0!App"),
                Some(chatgpt_alias),
                &[],
                true,
            )
            .unwrap(),
            LaunchPlan::Process {
                executable: chatgpt_alias.into(),
                command_line: format!("{chatgpt_alias} {LIVE_FLAG}"),
            }
        );

        // MSIX app with live flag falls back to ActivateApplication when no alias exists.
        assert_eq!(
            plan_launch(
                chatgpt_exe,
                Some("OpenAI.Codex_2p2nqsd0c76g0!App"),
                None,
                &[],
                true,
            )
            .unwrap(),
            LaunchPlan::ActivateAumid {
                aumid: "OpenAI.Codex_2p2nqsd0c76g0!App".into(),
                arguments: LIVE_FLAG.into(),
            }
        );

        // MSIX app without arguments uses ActivateApplication directly when AUMID is known.
        assert_eq!(
            plan_launch(
                chatgpt_exe,
                Some("OpenAI.Codex_2p2nqsd0c76g0!App"),
                Some(chatgpt_alias),
                &[],
                false,
            )
            .unwrap(),
            LaunchPlan::ActivateAumid {
                aumid: "OpenAI.Codex_2p2nqsd0c76g0!App".into(),
                arguments: String::new(),
            }
        );

        // MSIX app with neither alias nor AUMID fails cleanly instead of executing WindowsApps directly.
        assert!(plan_launch(chatgpt_exe, None, None, &[], true).is_err());
    }

    #[test]
    fn parses_app_exec_link_reparse_buffer_and_picks_best_alias() {
        fn make_v3(pfn: &str, aumid: &str, target: &str) -> Vec<u8> {
            let mut bytes = 3u32.to_le_bytes().to_vec();
            for s in [pfn, aumid, target, "0"] {
                for u in s.encode_utf16().chain(Some(0)) {
                    bytes.extend_from_slice(&u.to_le_bytes());
                }
            }
            bytes
        }

        let buf = make_v3(
            "OpenAI.Codex_2p2nqsd0c76g0",
            "OpenAI.Codex_2p2nqsd0c76g0!App",
            r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe",
        );
        let parsed = parse_app_exec_link(&buf).unwrap();
        assert_eq!(parsed.package_family, "OpenAI.Codex_2p2nqsd0c76g0");
        assert_eq!(parsed.aumid, "OpenAI.Codex_2p2nqsd0c76g0!App");
        assert!(parsed.target_exe.ends_with(r"\app\ChatGPT.exe"));

        // Wrong version or truncated buffer rejected.
        let mut wrong_ver = buf.clone();
        wrong_ver[0] = 2;
        assert_eq!(parse_app_exec_link(&wrong_ver), None);
        assert_eq!(parse_app_exec_link(&buf[..8]), None);

        // Picks main app alias instead of helper aliases in the same package folder.
        let helper = AppExecLink {
            package_family: "OpenAI.Codex_2p2nqsd0c76g0".into(),
            aumid: "OpenAI.Codex_2p2nqsd0c76g0!CodexCoreCommandRunner".into(),
            target_exe: r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0\app\resources\codex-command-runner.exe".into(),
        };
        let candidates = vec![
            (
                PathBuf::from(r"C:\Aliases\codex-core-command-runner.exe"),
                helper,
            ),
            (PathBuf::from(r"C:\Aliases\chatgpt-desktop.exe"), parsed),
        ];
        // Even after a package version bump changes the exe path, PFN + filename still matches!
        let older_exe = r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1000.0.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe";
        assert_eq!(
            pick_best_alias(
                &candidates,
                older_exe,
                None,
                Some("OpenAI.Codex_2p2nqsd0c76g0")
            ),
            Some(Path::new(r"C:\Aliases\chatgpt-desktop.exe"))
        );
    }

    #[test]
    fn live_tracker_handles_creation_time_and_pending_launches() {
        let mut tracker = LiveTracker::default();
        let t0 = Instant::now();
        tracker.record_pid(500, Some(1000));
        assert!(tracker.is_live(500, Some(1000)));
        // Reused PID with a different creation timestamp is NOT live.
        assert!(!tracker.is_live(500, Some(2000)));
        assert!(!tracker.is_live(501, Some(1000)));

        tracker.record_pending_launch(
            r"C:\Program Files\WindowsApps\Claude_19.39161.4.0_x64__pzs8sxrjxfjjc\app\Claude.exe"
                .into(),
            Some("Claude_pzs8sxrjxfjjc".into()),
            t0,
        );
        assert!(tracker.claim_if_pending(
            r"C:\Program Files\WindowsApps\Claude_20.0.0.0_x64__pzs8sxrjxfjjc\app\Claude.exe",
            Some("Claude_pzs8sxrjxfjjc"),
            777,
            Some(9999),
            t0 + Duration::from_secs(2),
        ));
        assert!(tracker.is_live(777, Some(9999)));

        // Expired pending launch no longer claims new PIDs.
        assert!(!tracker.claim_if_pending(
            r"C:\Program Files\WindowsApps\Claude_20.0.0.0_x64__pzs8sxrjxfjjc\app\Claude.exe",
            Some("Claude_pzs8sxrjxfjjc"),
            888,
            Some(1234),
            t0 + LIVE_LAUNCH_TTL + Duration::from_secs(1),
        ));
    }

    #[test]
    fn restart_job_closes_then_automatically_ends_after_grace() {
        let t0 = Instant::now();
        let make_job = || {
            RestartJob {
            old_hwnd: 100,
            pid: 500,
            creation_time: Some(1234),
            instance: AppInstance { exe: "fixture.exe".into(), members: Vec::new() },
            title: "ChatGPT".into(),
            exe: r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe".into(),
            icon: String::new(),
            aumid: Some("OpenAI.Codex_2p2nqsd0c76g0!App".into()),
            package_family: Some("OpenAI.Codex_2p2nqsd0c76g0".into()),
            effect: Effect {
                opacity: 75,
                click_through: true,
            },
            remembered: false,
            phase: RestartPhase::Closing,
            phase_changed_at: t0,
            existing_hwnds: HashSet::new(),
            discovered: None,
            error: None,
            cancelled: false,
        }
        };

        // Graceful close within grace period -> straight to Relaunching.
        let mut clean = make_job();
        assert_eq!(
            clean.advance(true, t0 + Duration::from_secs(1)),
            TickAction::Wait
        );
        assert_eq!(clean.phase, RestartPhase::Closing);
        assert_eq!(
            clean.advance(false, t0 + Duration::from_secs(2)),
            TickAction::ReadyToRelaunch
        );
        assert_eq!(clean.phase, RestartPhase::Relaunching);

        // Close-to-tray apps need no second click.
        let mut tray = make_job();
        assert_eq!(tray.advance(true, t0 + CLOSE_GRACE), TickAction::EndApp);
        // The shell must successfully end the entire instance before launching.
        assert_eq!(tray.phase, RestartPhase::Closing);
        assert_eq!(
            tray.advance(false, t0 + CLOSE_GRACE),
            TickAction::ReadyToRelaunch
        );
        assert_eq!(tray.phase, RestartPhase::Relaunching);

        // Relaunch window discovery timeout.
        assert_eq!(
            tray.advance(
                false,
                t0 + CLOSE_GRACE + Duration::from_secs(6) + RELAUNCH_WINDOW_TIMEOUT
            ),
            TickAction::TimedOutRelaunch
        );
    }

    #[test]
    fn self_process_is_alive_and_protected_from_termination() {
        let pid = std::process::id();
        let created = process_creation_time(pid).expect("own creation time");
        assert!(is_process_alive(pid, Some(created)));
        assert!(!is_process_alive(pid, Some(created.wrapping_add(1))));
        assert!(terminate_process(pid, Some(created)).is_err());
        assert!(terminate_process(0, None).is_err());
    }
}
