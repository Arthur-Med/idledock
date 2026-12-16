use serde::Serialize;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Serialize)]
pub struct ProcessMemInfo {
    pub pid: u32,
    pub name: String,
    pub working_set_mb: f64,
    pub private_mb: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemoryStats {
    pub app_ram_mb: f64,
    pub webview_ram_mb: f64,
    pub total_ram_mb: f64,
    pub webview_process_count: usize,
    pub system_used_mb: f64,
    pub system_total_mb: f64,
    pub system_load_percent: u32,
    pub processes: Vec<ProcessMemInfo>,
}

#[cfg(windows)]
mod win_impl {
    use super::*;
    use std::mem::{size_of, zeroed};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::ProcessStatus::{
        K32EmptyWorkingSet, K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX,
        PROCESS_MEMORY_COUNTERS_EX2,
    };
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION,
        PROCESS_SET_QUOTA, PROCESS_VM_READ,
    };

    const MB: f64 = 1024.0 * 1024.0;

    fn utf16_cstr_to_string(buf: &[u16]) -> String {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len])
    }

    /// Retorna `(root_pid, todos os PIDs descendentes -> nome do executável)`.
    pub fn collect_process_tree() -> Vec<(u32, String)> {
        let root_pid = std::process::id();
        let mut children_map: HashMap<u32, Vec<(u32, String)>> = HashMap::new();
        let mut root_name = String::from("idledock.exe");

        unsafe {
            let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
                return vec![(root_pid, root_name)];
            };

            let mut entry: PROCESSENTRY32W = zeroed();
            entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;

            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    let pid = entry.th32ProcessID;
                    let ppid = entry.th32ParentProcessID;
                    let name = utf16_cstr_to_string(&entry.szExeFile);

                    if pid == root_pid {
                        root_name = name.clone();
                    } else {
                        children_map.entry(ppid).or_default().push((pid, name));
                    }

                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }

        let mut result = vec![(root_pid, root_name)];
        let mut visited = HashSet::new();
        visited.insert(root_pid);
        let mut queue = VecDeque::new();
        queue.push_back(root_pid);

        while let Some(curr) = queue.pop_front() {
            if let Some(kids) = children_map.get(&curr) {
                for (kpid, kname) in kids {
                    if visited.insert(*kpid) {
                        result.push((*kpid, kname.clone()));
                        queue.push_back(*kpid);
                    }
                }
            }
        }

        result
    }

    fn read_process_mem(pid: u32) -> Option<(f64, f64)> {
        unsafe {
            let handle = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ,
                false,
                pid,
            )
            .or_else(|_| OpenProcess(PROCESS_QUERY_INFORMATION, false, pid))
            .ok()?;

            // Tenta PROCESS_MEMORY_COUNTERS_EX2 para obter PrivateWorkingSetSize (mesma métrica real do Gerenciador de Tarefas, sem contar DLLs compartilhadas várias vezes)
            let mut pmc2: PROCESS_MEMORY_COUNTERS_EX2 = zeroed();
            pmc2.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
            let ok2 = K32GetProcessMemoryInfo(
                handle,
                (&mut pmc2 as *mut PROCESS_MEMORY_COUNTERS_EX2).cast(),
                size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32,
            )
            .as_bool();

            if ok2 && pmc2.PrivateWorkingSetSize > 0 {
                let _ = CloseHandle(handle);
                return Some((
                    pmc2.PrivateWorkingSetSize as f64 / MB,
                    pmc2.PrivateUsage as f64 / MB,
                ));
            }

            let mut pmc: PROCESS_MEMORY_COUNTERS_EX = zeroed();
            pmc.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            let ok = K32GetProcessMemoryInfo(
                handle,
                (&mut pmc as *mut PROCESS_MEMORY_COUNTERS_EX).cast(),
                size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
            )
            .as_bool();

            let _ = CloseHandle(handle);

            if ok {
                Some((pmc.WorkingSetSize as f64 / MB, pmc.PrivateUsage as f64 / MB))
            } else {
                None
            }
        }
    }

    pub fn get_memory_stats() -> MemoryStats {
        let root_pid = std::process::id();
        let tree = collect_process_tree();

        let mut app_ram_mb = 0.0;
        let mut webview_ram_mb = 0.0;
        let mut webview_process_count = 0usize;
        let mut processes = Vec::new();

        for (pid, name) in tree {
            if name.eq_ignore_ascii_case("conhost.exe") {
                continue;
            }
            if let Some((ws_mb, priv_mb)) = read_process_mem(pid) {
                if pid == root_pid {
                    app_ram_mb += ws_mb;
                } else {
                    webview_ram_mb += ws_mb;
                    webview_process_count += 1;
                }
                processes.push(ProcessMemInfo {
                    pid,
                    name,
                    working_set_mb: ws_mb,
                    private_mb: priv_mb,
                });
            }
        }

        processes.sort_by(|a, b| {
            b.working_set_mb
                .partial_cmp(&a.working_set_mb)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let (system_used_mb, system_total_mb, system_load_percent) = unsafe {
            let mut mem: MEMORYSTATUSEX = zeroed();
            mem.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
            if GlobalMemoryStatusEx(&mut mem).is_ok() {
                let total = mem.ullTotalPhys as f64 / MB;
                let avail = mem.ullAvailPhys as f64 / MB;
                (total - avail, total, mem.dwMemoryLoad)
            } else {
                (0.0, 0.0, 0)
            }
        };

        MemoryStats {
            app_ram_mb,
            webview_ram_mb,
            total_ram_mb: app_ram_mb + webview_ram_mb,
            webview_process_count,
            system_used_mb,
            system_total_mb,
            system_load_percent,
            processes,
        }
    }

    /// Executa EmptyWorkingSet em todos os processos filhos WebView2 e no processo principal.
    pub fn trim_all_working_sets() -> usize {
        let tree = collect_process_tree();
        let mut trimmed = 0usize;

        for (pid, _name) in tree {
            unsafe {
                if let Ok(handle) =
                    OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_INFORMATION, false, pid)
                {
                    if K32EmptyWorkingSet(handle).as_bool() {
                        trimmed += 1;
                    }
                    let _ = CloseHandle(handle);
                }
            }
        }

        trimmed
    }
}

#[cfg(windows)]
pub use win_impl::{get_memory_stats, trim_all_working_sets};

#[cfg(not(windows))]
pub fn get_memory_stats() -> MemoryStats {
    MemoryStats {
        app_ram_mb: 0.0,
        webview_ram_mb: 0.0,
        total_ram_mb: 0.0,
        webview_process_count: 0,
        system_used_mb: 0.0,
        system_total_mb: 0.0,
        system_load_percent: 0,
        processes: vec![],
    }
}

#[cfg(not(windows))]
pub fn trim_all_working_sets() -> usize {
    0
}
