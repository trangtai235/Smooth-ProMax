//! Processor, memory, disks, network traffic. Read only while something shows them.
use smooth_core::sampling::Demand;
use std::time::Instant;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::NetworkManagement::IpHelper::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Ioctl::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::IO::DeviceIoControl;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Disk {
    pub letter: char,
    pub label: String,
    pub free: u64,
    pub total: u64,
    /// How much of the time the drive it is on was at work, 0–1.
    pub busy: f32,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Stats {
    /// 0–1.
    pub cpu: f32,
    pub gpus: Vec<crate::gpu::Gpu>,
    pub mem_used: u64,
    pub mem_total: u64,
    pub disks: Vec<Disk>,
    /// Bytes per second.
    pub down: f64,
    pub up: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Process {
    pub exe: String,
    pub cpu: f32,
    pub gpu: f32,
    pub memory: u64,
}

#[derive(Default)]
pub struct Sampler {
    cpu: (u64, u64),
    volumes: Vec<Disk>,
    capacity_at: Option<Instant>,
    net: Option<(u32, u64, u64, Instant)>,
    /// Idle time and clock of each drive, by its number.
    drives: std::collections::HashMap<u32, (i64, i64)>,
    per_process: std::collections::HashMap<u32, u64>,
    process_total: u64,
}

fn ft(t: FILETIME) -> u64 {
    (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
}
fn cpu_times() -> (u64, u64) {
    let (mut i, mut k, mut u) = Default::default();
    unsafe {
        let _ = GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u));
    }
    // Kernel time includes idle time.
    (ft(i), ft(k) + ft(u))
}

impl Sampler {
    pub fn sample(&mut self) -> Stats {
        self.sample_on(0)
    }
    pub fn sample_on(&mut self, interface: u32) -> Stats {
        let all = Demand { cpu: true, memory: true, network: true, capacity: true, activity: true, ..Default::default() };
        self.measure(interface, all, true).0
    }

    /// A skipped reading must not appear as a real zero in the chart. Return the
    /// mask of fresh values separately, including whether capacity was polled.
    pub fn measure(&mut self, interface: u32, need: Demand, refresh: bool) -> (Stats, Demand) {
        let mut now = Stats::default();
        let mut read = need;
        if need.cpu {
            let (idle, total) = cpu_times();
            let di = idle.saturating_sub(self.cpu.0);
            let dt = total.saturating_sub(self.cpu.1);
            if self.cpu.1 != 0 && dt > 0 {
                now.cpu = (1.0 - di as f32 / dt as f32).clamp(0.0, 1.0);
            } else {
                read.cpu = false;
            }
            self.cpu = (idle, total);
        } else {
            self.cpu = (0, 0);
        }
        if need.memory {
            let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
            if unsafe { GlobalMemoryStatusEx(&mut m) }.is_ok() {
                now.mem_used = m.ullTotalPhys.saturating_sub(m.ullAvailPhys);
                now.mem_total = m.ullTotalPhys;
            } else {
                read.memory = false;
            }
        }
        let previous = self.net.take();
        if need.network {
            if let Some((id, rx, tx)) = traffic(interface) {
                let at = Instant::now();
                self.net = Some((id, rx, tx, at));
                if let Some((_, r, t, start)) = previous.filter(|&(old, ..)| old == id) {
                    let elapsed = at.duration_since(start).as_secs_f64().max(0.001);
                    now.down = rx.saturating_sub(r) as f64 / elapsed;
                    now.up = tx.saturating_sub(t) as f64 / elapsed;
                } else {
                    read.network = false;
                }
            } else {
                read.network = false;
            }
        }
        read.capacity = need.capacity && (refresh || self.capacity_at.is_none_or(|t| t.elapsed() >= need.capacity_period()));
        if read.capacity {
            self.volumes = disks();
            self.capacity_at = Some(Instant::now());
        } else if !need.capacity {
            self.capacity_at = None;
            self.volumes.clear();
        }
        if read.capacity || need.activity {
            now.disks.clone_from(&self.volumes);
        }
        if need.activity {
            self.activity(&mut now.disks);
        } else {
            self.drives.clear();
        }
        if need.ranking.is_none() {
            self.process_total = 0;
            self.per_process.clear();
        }
        (now, read)
    }

    /// Partitions of one drive share its activity, as in Task Manager.
    fn activity(&mut self, disks: &mut [Disk]) {
        let mut seen = std::collections::HashMap::new();
        for d in disks {
            let Some(n) = drive(d.letter) else { continue };
            let Some(now) = seen.get(&n).copied().or_else(|| drive_times(n)) else { continue };
            seen.insert(n, now);
            d.busy = self.drives.get(&n).map_or(0.0, |was| busy(*was, now));
        }
        self.drives = seen;
    }

    /// The hungriest programs, processes of one program added together.
    pub fn top(&mut self, n: usize, by_memory: bool) -> Vec<Process> {
        let mut out: Vec<Process> = vec![];
        let mut seen = std::collections::HashMap::new();
        let (_, total) = cpu_times();
        let dt = total.saturating_sub(self.process_total).max(1);
        unsafe {
            let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(s, &mut e).is_ok();
            while more {
                let pid = e.th32ProcessID;
                if let Some(p) = (pid > 4).then(|| OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()).flatten() {
                    let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
                    let _ = GetProcessMemoryInfo(p, &mut c as *mut _ as _, size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
                    let (mut a, mut b, mut k, mut u) = Default::default();
                    let _ = GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u);
                    let (mut buf, mut len) = ([0u16; 1024], 1024u32);
                    let exe = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).map(|_| String::from_utf16_lossy(&buf[..len as usize])).unwrap_or_default();
                    let _ = CloseHandle(p);
                    let used = ft(k) + ft(u);
                    let cpu = self.per_process.get(&pid).map_or(0.0, |old| used.saturating_sub(*old) as f32 / dt as f32);
                    seen.insert(pid, used);
                    if !exe.is_empty() {
                        match out.iter_mut().find(|o| o.exe == exe) {
                            Some(o) => {
                                o.cpu += cpu;
                                o.memory += c.PrivateUsage as u64;
                            }
                            None => out.push(Process { exe, cpu, gpu: 0.0, memory: c.PrivateUsage as u64 }),
                        }
                    }
                }
                more = Process32NextW(s, &mut e).is_ok();
            }
            let _ = CloseHandle(s);
        }
        self.per_process = seen;
        self.process_total = total;
        if by_memory {
            out.sort_by_key(|p| std::cmp::Reverse(p.memory));
        } else {
            out.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then(b.memory.cmp(&a.memory)));
        }
        out.truncate(n);
        out
    }
}

pub fn adapters() -> Vec<(u32, String)> {
    unsafe {
        let mut table = std::ptr::null_mut();
        if GetIfTable2(&mut table).is_err() || table.is_null() {
            return vec![];
        }
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
        let mut out: Vec<_> = rows.iter().filter(|r| r.Type != 24 && r.Type != 131).map(|r| (r.InterfaceIndex, crate::util::text(&r.Alias))).filter(|(_, s)| !s.is_empty()).collect();
        FreeMibTable(table.cast());
        out.sort_unstable_by(|a, b| a.1.cmp(&b.1));
        out
    }
}

fn traffic(mut i: u32) -> Option<(u32, u64, u64)> {
    unsafe {
        if i == 0 && GetBestInterface(u32::from_le_bytes([1, 1, 1, 1]), &mut i) != 0 {
            return None;
        }
        let mut row = MIB_IF_ROW2 { InterfaceIndex: i, ..Default::default() };
        if GetIfEntry2(&mut row).is_err() {
            return None;
        }
        Some((i, row.InOctets, row.OutOctets))
    }
}

/// The part of the time between two readings of (idle time, clock) that was not idle.
fn busy(was: (i64, i64), now: (i64, i64)) -> f32 {
    let (idle, time) = (now.0 - was.0, now.1 - was.1);
    if time <= 0 {
        return 0.0;
    }
    (1.0 - idle as f64 / time as f64).clamp(0.0, 1.0) as f32
}
/// Ask a drive something that needs no rights and does not wake it up.
fn ask<T: Default>(path: &str, code: u32) -> Option<T> {
    unsafe {
        let h = CreateFileW(&HSTRING::from(path), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, Default::default(), None).ok()?;
        let (mut out, mut n) = (T::default(), 0u32);
        let done = DeviceIoControl(h, code, None, 0, Some(&mut out as *mut T as _), size_of::<T>() as u32, Some(&mut n), None);
        let _ = CloseHandle(h);
        done.ok().map(|_| out)
    }
}
/// The number of the drive a letter is on. A volume over several drives has none.
fn drive(letter: char) -> Option<u32> {
    ask::<STORAGE_DEVICE_NUMBER>(&format!(r"\\.\{letter}:"), IOCTL_STORAGE_GET_DEVICE_NUMBER).map(|d| d.DeviceNumber)
}
fn drive_times(n: u32) -> Option<(i64, i64)> {
    ask::<DISK_PERFORMANCE>(&format!(r"\\.\PhysicalDrive{n}"), IOCTL_DISK_PERFORMANCE).map(|p| (p.IdleTime, p.QueryTime))
}

/// The letters of the disks that are built in, or behave like it.
pub(crate) fn fixed() -> Vec<char> {
    letters(false)
}
fn letters(removable: bool) -> Vec<char> {
    const FIXED: u32 = 3;
    let mask = unsafe { GetLogicalDrives() };
    let letters = (0..26u32).filter(|i| mask & (1 << i) != 0).map(|i| (b'A' + i as u8) as char);
    letters
        .filter(|l| unsafe {
            let kind = GetDriveTypeW(&HSTRING::from(format!("{l}:\\")));
            kind == FIXED || (removable && kind == 2)
        })
        .collect()
}
pub fn disks() -> Vec<Disk> {
    letters(true)
        .into_iter()
        .filter_map(|letter| unsafe {
            let root = HSTRING::from(format!("{letter}:\\"));
            let (mut free, mut total) = (0u64, 0u64);
            GetDiskFreeSpaceExW(&root, Some(&mut free), Some(&mut total), None).ok()?;
            let mut b = [0u16; 64];
            let _ = GetVolumeInformationW(&root, Some(&mut b), None, None, None, None);
            (total > 0).then(|| Disk { letter, label: crate::util::text(&b), free, total, busy: 0.0 })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sampler_skips_unselected_sources_and_refreshes_capacity_on_demand() {
        let mut sampler = Sampler::default();
        let mut need = Demand { memory: true, ..Default::default() };
        let (stats, reads) = sampler.measure(0, need, false);
        assert!(stats.mem_total > 0);
        assert_eq!(reads, need);
        assert!(sampler.net.is_none() && sampler.capacity_at.is_none() && sampler.cpu == (0, 0));
        need.capacity = true;
        assert!(sampler.measure(0, need, false).1.capacity);
        for _ in 0..10 {
            assert!(!sampler.measure(0, need, false).1.capacity);
        }
        need.activity = true;
        let (_, reads) = sampler.measure(0, need, false);
        assert!(!reads.capacity && reads.activity);
        assert!(sampler.measure(0, need, true).1.capacity);
        let (empty, read) = sampler.measure(0, Demand::default(), false);
        assert_eq!(empty, Stats::default());
        assert!(!read.active() && sampler.capacity_at.is_none() && sampler.drives.is_empty());
    }

    #[test]
    fn activity_is_the_time_not_idle() {
        assert_eq!(busy((0, 0), (75, 100)), 0.25);
        assert_eq!(busy((50, 100), (50, 200)), 1.0);
        // The two clocks are not read at the very same moment.
        assert_eq!(busy((0, 0), (101, 100)), 0.0);
        assert_eq!(busy((10, 100), (10, 100)), 0.0);
        // After a drive was taken out and another has its number.
        assert_eq!(busy((500, 900), (1, 2)), 0.0);
    }
}
