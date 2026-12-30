use crate::model::*;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn read_file(p: &str) -> Option<String> {
    fs::read_to_string(p).ok()
}

fn parse_kv(content: &str) -> HashMap<String, u64> {
    let mut m = HashMap::new();
    for line in content.lines() {
        let mut it = line.split_whitespace();
        if let (Some(k), Some(v)) = (it.next(), it.next()) {
            if let Ok(n) = v.parse::<u64>() {
                m.insert(k.trim_end_matches(':').to_string(), n);
            }
        }
    }
    m
}

pub struct Collector {
    prev_cpu: Vec<Vec<u64>>,
    prev_disk: HashMap<(u64, u64), (u64, u64, u64, u64)>,
    prev_net: HashMap<String, (u64, u64)>,
    prev_proc: HashMap<u32, (u64, f64)>,
    prev_ts: f64,
    cpu_model: String,
    cores: usize,
    mem_total: u64,
    uptime: f64,
    hz: f64,
    health_cache: HashMap<String, DiskHealth>,
    health_ts: f64,
}

impl Collector {
    pub fn new() -> Self {
        let cpuinfo = read_file("/proc/cpuinfo").unwrap_or_default();
        let model = cpuinfo
            .lines()
            .find(|l| l.starts_with("model name"))
            .and_then(|l| l.split_once(':').map(|(_, v)| v.trim().to_string()))
            .unwrap_or_else(|| "Unknown CPU".into());
        let cores = cpuinfo.lines().filter(|l| l.starts_with("processor")).count().max(1);
        let mem_total = parse_kv(&read_file("/proc/meminfo").unwrap_or_default())
            .get("MemTotal")
            .copied()
            .unwrap_or(0)
            * 1024;
        let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
        Self {
            prev_cpu: Vec::new(),
            prev_disk: HashMap::new(),
            prev_net: HashMap::new(),
            prev_proc: HashMap::new(),
            prev_ts: 0.0,
            cpu_model: model,
            cores,
            mem_total,
            uptime: 0.0,
            hz: if hz > 0 { hz as f64 } else { 100.0 },
            health_cache: HashMap::new(),
            health_ts: 0.0,
        }
    }

    fn cpu(&mut self) -> CpuInfo {
        let content = read_file("/proc/stat").unwrap_or_default();
        let mut all: Vec<Vec<u64>> = Vec::new();
        for line in content.lines() {
            if line.starts_with("cpu") && line.as_bytes().get(3).map(|b| b.is_ascii_digit()).unwrap_or(false) {
                let vals: Vec<u64> = line
                    .split_whitespace()
                    .skip(1)
                    .filter_map(|s| s.parse::<u64>().ok())
                    .collect();
                if !vals.is_empty() {
                    all.push(vals);
                }
            }
        }
        let mut per_core = Vec::new();
        for (i, cur) in all.iter().enumerate() {
            if let Some(p) = self.prev_cpu.get(i) {
                let total: u64 = cur.iter().sum();
                let prev_total: u64 = p.iter().sum();
                let idle = cur.get(3).copied().unwrap_or(0) + cur.get(4).copied().unwrap_or(0);
                let prev_idle = p.get(3).copied().unwrap_or(0) + p.get(4).copied().unwrap_or(0);
                let dt = total.saturating_sub(prev_total) as f64;
                let di = idle.saturating_sub(prev_idle) as f64;
                per_core.push(if dt > 0.0 { ((dt - di) / dt * 100.0).clamp(0.0, 100.0) } else { 0.0 });
            } else {
                per_core.push(0.0);
            }
        }
        self.prev_cpu = all;
        let total = if per_core.is_empty() {
            0.0
        } else {
            per_core.iter().sum::<f64>() / per_core.len() as f64
        };
        let mut freq = Vec::new();
        for i in 0..self.cores {
            freq.push(
                read_file(&format!("/sys/devices/system/cpu/cpu{}/cpufreq/scaling_cur_freq", i))
                    .and_then(|s| s.trim().parse::<f64>().ok())
                    .map(|khz| khz / 1000.0),
            );
        }
        CpuInfo { total, per_core, freq_mhz: freq, model: self.cpu_model.clone(), cores: self.cores }
    }

    fn mem(&self) -> MemInfo {
        let kv = parse_kv(&read_file("/proc/meminfo").unwrap_or_default());
        let get = |k: &str| kv.get(k).copied().unwrap_or(0) * 1024;
        let total = get("MemTotal");
        let available = get("MemAvailable");
        let used = total.saturating_sub(available);
        MemInfo {
            total,
            used,
            available,
            buffers: get("Buffers"),
            cached: get("Cached"),
            swap_total: get("SwapTotal"),
            swap_used: get("SwapTotal").saturating_sub(get("SwapFree")),
            percent: if total > 0 { used as f64 / total as f64 * 100.0 } else { 0.0 },
        }
    }

    fn disks(&mut self, dt: f64) -> Vec<DiskInfo> {
        let mut out = Vec::new();
        let mut seen: std::collections::HashSet<u64> = std::collections::HashSet::new();
        let mounts = read_file("/proc/mounts").unwrap_or_default();
        let mut candidates: Vec<String> = Vec::new();
        for line in mounts.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 && parts[1].starts_with('/') && !parts[1].starts_with("/proc") && !parts[1].starts_with("/sys") && !parts[1].starts_with("/dev") && !parts[1].starts_with("/run") {
                candidates.push(parts[1].to_string());
            }
        }
        candidates.sort_by_key(|p| p.len());
        // Build (major, minor) -> device name from /sys/class/block first,
        // so mounts whose st_dev is not a real block device (e.g. overlayfs
        // root) can be skipped instead of shadowing the real device.
        let mut dev_by_mm: HashMap<(u64, u64), String> = HashMap::new();
        if let Ok(entries) = fs::read_dir("/sys/class/block") {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if let Some(dev) = read_file(&format!("/sys/class/block/{}/dev", name)) {
                    let p: Vec<&str> = dev.trim().split(':').collect();
                    if p.len() == 2 {
                        if let (Ok(maj), Ok(min)) = (p[0].parse::<u64>(), p[1].parse::<u64>()) {
                            dev_by_mm.insert((maj, min), name);
                        }
                    }
                }
            }
        }
        // Map each mount to its (major, minor) via stat, keeping only mounts
        // backed by a real block device.
        let mut mount_devs: Vec<(u64, u64)> = Vec::new();
        for mount in candidates {
            let Ok(c_path) = std::ffi::CString::new(mount.clone()) else { continue };
            let mut sb: libc::stat = unsafe { std::mem::zeroed() };
            if unsafe { libc::stat(c_path.as_ptr(), &mut sb) } != 0 || (sb.st_mode & libc::S_IFMT) != libc::S_IFDIR {
                continue;
            }
            let mm = (libc::major(sb.st_dev) as u64, libc::minor(sb.st_dev) as u64);
            if !dev_by_mm.contains_key(&mm) {
                continue;
            }
            let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
            if unsafe { libc::statvfs(c_path.as_ptr(), &mut st) } != 0 {
                continue;
            }
            let dev_id = sb.st_dev as u64;
            if !seen.insert(dev_id) {
                continue;
            }
            let block = st.f_frsize as u64;
            let total = st.f_blocks as u64 * block;
            let avail = st.f_bavail as u64 * block;
            out.push(DiskInfo {
                device: dev_by_mm.get(&mm).cloned().unwrap_or_default(),
                mount,
                total,
                used: total.saturating_sub(avail),
                avail,
                percent: if total > 0 { total.saturating_sub(avail) as f64 / total as f64 * 100.0 } else { 0.0 },
                read_bps: 0.0,
                write_bps: 0.0,
                read_iops: 0.0,
                write_iops: 0.0,
                health: None,
            });
            mount_devs.push(mm);
        }
        if let Some(content) = read_file("/proc/diskstats") {
            for line in content.lines() {
                let p: Vec<&str> = line.split_whitespace().collect();
                if p.len() < 14 {
                    continue;
                }
                let (maj, min) = match (p[0].parse::<u64>(), p[1].parse::<u64>()) {
                    (Ok(a), Ok(b)) => (a, b),
                    _ => continue,
                };
                let name = p[2];
                let (rsec, wsec, rio, wio): (u64, u64, u64, u64) = (
                    p[5].parse().unwrap_or(0),
                    p[9].parse().unwrap_or(0),
                    p[3].parse().unwrap_or(0),
                    p[12].parse().unwrap_or(0),
                );
                let cur = (rsec * 512, wsec * 512, rio, wio);
                let (rbps, wbps, riops, wiops) = if let Some(prev) = self.prev_disk.get(&(maj, min)) {
                    if dt > 0.0 {
                        (
                            cur.0.saturating_sub(prev.0) as f64 / dt,
                            cur.1.saturating_sub(prev.1) as f64 / dt,
                            cur.2.saturating_sub(prev.2) as f64 / dt,
                            cur.3.saturating_sub(prev.3) as f64 / dt,
                        )
                    } else {
                        (0.0, 0.0, 0.0, 0.0)
                    }
                } else {
                    (0.0, 0.0, 0.0, 0.0)
                };
                self.prev_disk.insert((maj, min), cur);
                // Prefer exact name match, then a parent device (e.g. dm-0 for
                // a mount whose st_dev is the dm device), then any mount whose
                // (major, minor) matches this diskstats entry.
                let idx = mount_devs.iter().position(|d| *d == (maj, min))
                    .or_else(|| dev_by_mm.get(&(maj, min)).and_then(|n| {
                        mount_devs.iter().position(|d| dev_by_mm.get(d).map(|dn| dn == n).unwrap_or(false))
                    }))
                    .or_else(|| {
                        // Fallback: name-based match against /sys/class/block
                        // entries whose name is a prefix of the diskstats name.
                        mount_devs.iter().enumerate().find_map(|(i, d)| {
                            dev_by_mm.get(d).and_then(|dn| {
                                if name == dn || (name.starts_with(dn.as_str()) && name[dn.len()..].chars().all(|c| c.is_ascii_digit())) {
                                    Some(i)
                                } else {
                                    None
                                }
                            })
                        })
                    });
                if let Some(i) = idx {
                    out[i].read_bps = rbps;
                    out[i].write_bps = wbps;
                    out[i].read_iops = riops;
                    out[i].write_iops = wiops;
                }
            }
        }
        // Attach SMART/SSD health per physical device (cached 60s; SMART
        // values change slowly and smartctl is slow on some drives).
        // Resolve LVM/dm mounts to their underlying physical device via
        // /sys/class/block/<dev>/slaves (e.g. dm-0 -> sda3 -> sda).
        let mut phys: Vec<String> = Vec::<String>::new();
        for d in out.iter() {
            let mut dev = d.device.clone();
            if dev.starts_with("dm-") {
                if let Ok(entries) = fs::read_dir(&format!("/sys/class/block/{dev}/slaves")) {
                    for e in entries.flatten() {
                        let name = e.file_name().to_string_lossy().to_string();
                        // Strip partition suffix (sda3 -> sda).
                        let base = name.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
                        if !base.is_empty() && base != dev {
                            dev = base;
                            break;
                        }
                    }
                }
            }
            phys.push(dev);
        }
        let health = self.disk_health(&phys);
        for (d, dev) in out.iter_mut().zip(phys) {
            d.health = health.get(&dev).cloned();
        }
        out
    }

    fn disk_health(&mut self, devices: &[String]) -> HashMap<String, DiskHealth> {
        if now() - self.health_ts < 60.0 && !self.health_cache.is_empty() {
            return self.health_cache.clone();
        }
        let mut out = HashMap::new();
        for dev in devices {
            if dev.is_empty() || dev.starts_with("loop") || dev.starts_with("dm-") {
                continue;
            }
            if let Some(h) = smartctl_health(dev) {
                out.insert(dev.clone(), h);
            } else if let Some(h) = sysfs_health(dev) {
                out.insert(dev.clone(), h);
            }
        }
        self.health_cache = out.clone();
        self.health_ts = now();
        out
    }

    fn net(&mut self, dt: f64) -> Vec<NetInfo> {
        let mut out = Vec::new();
        if let Some(content) = read_file("/proc/net/dev") {
            for line in content.lines().skip(2) {
                let Some((iface, rest)) = line.split_once(':') else { continue };
                let iface = iface.trim().to_string();
                if iface.is_empty() || iface == "lo" {
                    continue;
                }
                let f: Vec<&str> = rest.split_whitespace().collect();
                if f.len() < 16 {
                    continue;
                }
                let rx: u64 = f[0].parse().unwrap_or(0);
                let tx: u64 = f[8].parse().unwrap_or(0);
                let (rx_bps, tx_bps) = if let Some(prev) = self.prev_net.get(&iface) {
                    if dt > 0.0 {
                        (rx.saturating_sub(prev.0) as f64 / dt, tx.saturating_sub(prev.1) as f64 / dt)
                    } else {
                        (0.0, 0.0)
                    }
                } else {
                    (0.0, 0.0)
                };
                self.prev_net.insert(iface.clone(), (rx, tx));
                out.push(NetInfo { iface, rx_bps, tx_bps, rx_total: rx, tx_total: tx });
            }
        }
        out
    }

    fn temps(&self) -> Vec<ThermalInfo> {
        let mut out = Vec::new();
        if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if !name.starts_with("thermal_zone") {
                    continue;
                }
                let base = e.path();
                let typ = read_file(&format!("{}/type", base.display())).unwrap_or_else(|| name.clone());
                if let Some(t) = read_file(&format!("{}/temp", base.display()))
                    .and_then(|s| s.trim().parse::<f64>().ok())
                {
                    out.push(ThermalInfo { name: typ.trim().to_string(), temp_c: t / 1000.0 });
                }
            }
        }
        out
    }

    fn processes(&mut self, dt: f64) -> Vec<ProcessInfo> {
        let mut out = Vec::new();
        let Ok(entries) = fs::read_dir("/proc") else { return out };
        for e in entries.flatten() {
            let pid: u32 = match e.file_name().to_string_lossy().parse() {
                Ok(p) => p,
                Err(_) => continue,
            };
            let base = e.path();
            let Ok(stat) = fs::read_to_string(base.join("stat")) else { continue };
            let Some(close) = stat.rfind(')') else { continue };
            let Some(open) = stat.find('(') else { continue };
            let name = stat[open + 1..close].to_string();
            let fields: Vec<&str> = stat[close + 2..].split_whitespace().collect();
            let (utime, stime, rss_pages) = match (fields.get(11), fields.get(12), fields.get(21)) {
                (Some(u), Some(s), Some(r)) => (u.parse::<u64>().unwrap_or(0), s.parse::<u64>().unwrap_or(0), r.parse::<i64>().unwrap_or(0)),
                _ => continue,
            };
            let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u64;
            let mem_bytes = rss_pages.max(0) as u64 * page_size;
            let ticks = utime + stime;
            let cpu_pct = if dt > 0.0 && self.hz > 0.0 {
                if let Some((prev_ticks, _)) = self.prev_proc.get(&pid) {
                    let delta = ticks.saturating_sub(*prev_ticks) as f64 / self.hz;
                    (delta / dt * 100.0).clamp(0.0, 100.0 * self.cores as f64)
                } else {
                    0.0
                }
            } else {
                0.0
            };
            self.prev_proc.insert(pid, (ticks, now()));
            out.push(ProcessInfo {
                pid,
                name,
                cpu_percent: cpu_pct,
                mem_bytes,
                mem_percent: if self.mem_total > 0 { mem_bytes as f64 / self.mem_total as f64 * 100.0 } else { 0.0 },
            });
        }
        // Prune stale PIDs (process exited) so the map does not grow forever.
        let seen: std::collections::HashSet<u32> = out.iter().map(|p| p.pid).collect();
        self.prev_proc.retain(|pid, _| seen.contains(pid));
        out.sort_by(|a, b| b.cpu_percent.partial_cmp(&a.cpu_percent).unwrap_or(std::cmp::Ordering::Equal));
        out
    }

    pub fn collect(&mut self) -> HostSnapshot {
        let ts = now();
        let dt = if self.prev_ts > 0.0 { (ts - self.prev_ts).max(0.001) } else { 1.0 };
        self.prev_ts = ts;
        let uptime = read_file("/proc/uptime")
            .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
            .unwrap_or(0.0);
        self.uptime = uptime;
        let (load1, load5, load15) = read_file("/proc/loadavg")
            .and_then(|s| {
                let p: Vec<&str> = s.split_whitespace().collect();
                Some((p.get(0)?.parse().ok()?, p.get(1)?.parse().ok()?, p.get(2)?.parse().ok()?))
            })
            .unwrap_or((0.0, 0.0, 0.0));
        let cpu = self.cpu();
        let mem = self.mem();
        let disks = self.disks(dt);
        let net = self.net(dt);
        let temps = self.temps();
        let processes = self.processes(dt);
        HostSnapshot {
            ts,
            hostname: read_file("/etc/hostname").unwrap_or_else(|| "host".into()).trim().to_string(),
            os: read_file("/etc/os-release")
                .and_then(|s| s.lines().find(|l| l.starts_with("PRETTY_NAME")).and_then(|l| l.split_once('=').map(|(_, v)| v.trim_matches('"').to_string())))
                .unwrap_or_else(|| "Linux".into()),
            kernel: read_file("/proc/sys/kernel/osrelease").unwrap_or_default().trim().to_string(),
            uptime_s: uptime as u64,
            load1,
            load5,
            load15,
            cpu,
            mem,
            disks,
            net,
            temps,
            processes,
        }
    }
}

pub fn canonicalize_safe(path: &str) -> Option<PathBuf> {
    let p = Path::new(path);
    let canon = fs::canonicalize(p).ok()?;
    let s = canon.to_string_lossy();
    if s.starts_with("/proc") || s.starts_with("/sys") || s.starts_with("/dev") || s.starts_with("/run") {
        return None;
    }
    Some(canon)
}

fn smartctl_health(dev: &str) -> Option<DiskHealth> {
    // Device goes last; -T takes a temperature mode, not a device path.
    let out = std::process::Command::new("smartctl")
        .args(["-j", "-H", "-A", &format!("/dev/{dev}")])
        .output()
        .ok()?;
    if !out.status.success() && out.stdout.is_empty() {
        return None;
    }
    parse_smart_json(&String::from_utf8_lossy(&out.stdout), dev)
}

fn parse_smart_json(text: &str, dev: &str) -> Option<DiskHealth> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    // smartctl reports errors (e.g. device not accessible inside the
    // container) as JSON with "messages" and no model_name — reject those
    // so the sysfs fallback can fill in what it knows.
    if v.get("model_name").is_none() && v.get("model_info").is_none() {
        return None;
    }
    let get_u = |path: &[&str]| -> Option<u64> {
        let mut cur = &v;
        for k in path {
            cur = cur.get(*k)?;
        }
        cur.as_u64()
    };
    let get_s = |path: &[&str]| -> Option<String> {
        let mut cur = &v;
        for k in path {
            cur = cur.get(*k)?;
        }
        cur.as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    };
    let model = get_s(&["model_name"]).or_else(|| get_s(&["model_info"]));
    let serial = get_s(&["serial_number"]);
    let kind = if dev.starts_with("nvme") {
        Some("NVMe".into())
    } else {
        // SATA SSDs report rotational=false in sysfs; smartctl JSON has no
        // reliable kind flag, so fall back to sysfs rotational.
        let rot = read_file(&format!("/sys/class/block/{dev}/queue/rotational"))
            .and_then(|s| s.trim().parse::<u8>().ok()).map(|v| v != 0);
        match rot {
            Some(false) => Some("SSD".into()),
            Some(true) => Some("HDD".into()),
            None => None,
        }
    };
    let smart_status = v.get("smart_status").and_then(|s| s.get("passed")).and_then(|p| p.as_bool()).map(|p| if p { "PASSED".into() } else { "FAILED".into() });
    let power_on_hours = get_u(&["power_on_hours"]);
    let power_cycles = get_u(&["start_stop_count"]).or_else(|| get_u(&["power_cycle_count"]));
    let temperature_c = v.get("temperature").and_then(|t| t.get("current")).and_then(|c| c.as_f64());
    // SSD wear: prefer percentage remaining; some drives report used %.
    let wear_percent = v.get("ata_smart_attributes").and_then(|a| a.get("table")).and_then(|t| t.as_array()).and_then(|rows| {
        rows.iter().find_map(|r| {
            let id = r.get("id").and_then(|x| x.as_u64())?;
            if id == 177 || id == 241 { // Wear_Leveling_Percentage / Wear_Leveling_Percentage_Remaining
                let raw = r.get("raw_data").and_then(|x| x.as_str()).unwrap_or("");
                let val: u64 = raw.split_whitespace().last().and_then(|s| s.parse().ok())?;
                if id == 241 { Some((100.0 - val as f64).clamp(0.0, 100.0)) } else { Some(val as f64) }
            } else { None }
        })
    }).or_else(|| v.get("nvme").and_then(|n| n.get("smart_data")).and_then(|s| s.get("percentage_used")).and_then(|p| p.as_u64()).map(|used| (100.0 - used as f64).clamp(0.0, 100.0)));
    let total_written_bytes = get_u(&["total_written_bytes"]).or_else(|| v.get("ata_smart_attributes").and_then(|a| a.get("table")).and_then(|t| t.as_array()).and_then(|rows| rows.iter().find(|r| r.get("id").and_then(|x| x.as_u64()) == Some(233)).and_then(|r| r.get("raw_data").and_then(|x| x.as_str())).and_then(|raw| raw.split_whitespace().last().and_then(|s| s.parse::<u64>().ok()))));
    let total_read_bytes = get_u(&["total_read_bytes"]).or_else(|| v.get("ata_smart_attributes").and_then(|a| a.get("table")).and_then(|t| t.as_array()).and_then(|rows| rows.iter().find(|r| r.get("id").and_then(|x| x.as_u64()) == Some(232)).and_then(|r| r.get("raw_data").and_then(|x| x.as_str())).and_then(|raw| raw.split_whitespace().last().and_then(|s| s.parse::<u64>().ok()))));
    let bad_sectors = v.get("ata_smart_attributes").and_then(|a| a.get("table")).and_then(|t| t.as_array()).and_then(|rows| rows.iter().find(|r| r.get("id").and_then(|x| x.as_u64()) == Some(200)).and_then(|r| r.get("raw_data").and_then(|x| x.as_str())).and_then(|raw| raw.split_whitespace().last().and_then(|s| s.parse::<u64>().ok())));
    let uncorrectable_errors = v.get("ata_smart_attributes").and_then(|a| a.get("table")).and_then(|t| t.as_array()).and_then(|rows| rows.iter().find(|r| r.get("id").and_then(|x| x.as_u64()) == Some(198)).and_then(|r| r.get("raw_data").and_then(|x| x.as_str())).and_then(|raw| raw.split_whitespace().last().and_then(|s| s.parse::<u64>().ok())));
    Some(DiskHealth {
        device: dev.to_string(),
        model,
        serial,
        kind,
        firmware: get_s(&["firmware_version"]),
        smart_status,
        power_on_hours,
        power_cycles,
        temperature_c,
        wear_percent,
        total_written_bytes,
        total_read_bytes,
        bad_sectors,
        uncorrectable_errors,
        source: "smartctl".into(),
    })
}

fn sysfs_health(dev: &str) -> Option<DiskHealth> {
    let base = format!("/sys/class/block/{dev}");
    let model = read_file(&format!("{base}/device/model")).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
        .or_else(|| read_file(&format!("{base}/device/vendor")).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()));
    let kind = read_file(&format!("{base}/queue/rotational")).and_then(|s| s.trim().parse::<u8>().ok()).map(|v| v != 0).map(|r| if r { "HDD".into() } else { "SSD".into() });
    // NVMe: /sys/class/nvme/<dev>/... has no SMART counters in sysfs.
    if model.is_none() && kind.is_none() {
        return None;
    }
    Some(DiskHealth {
        device: dev.to_string(),
        model,
        serial: None,
        kind,
        firmware: None,
        smart_status: None,
        power_on_hours: None,
        power_cycles: None,
        temperature_c: None,
        wear_percent: None,
        total_written_bytes: None,
        total_read_bytes: None,
        bad_sectors: None,
        uncorrectable_errors: None,
        source: "sysfs".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_smart_json_extracts_hours_and_wear() {
        let json = r#"{"model_name":"Kingston SUV400S","serial_number":"123","smart_status":{"passed":true},"power_on_hours":12345,"temperature":{"current":34},"ata_smart_attributes":{"table":[{"id":177,"raw_data":"0x00000000 100"},{"id":198,"raw_data":"0x00000000 0"},{"id":233,"raw_data":"0x00000000 5000000000"}]}}"#;
        let h = parse_smart_json(json, "sda").unwrap();
        assert_eq!(h.model.as_deref(), Some("Kingston SUV400S"));
        assert_eq!(h.power_on_hours, Some(12345));
        assert_eq!(h.temperature_c, Some(34.0));
        assert_eq!(h.wear_percent, Some(100.0));
        assert_eq!(h.smart_status.as_deref(), Some("PASSED"));
        assert_eq!(h.total_written_bytes, Some(5000000000));
    }

    #[test]
    fn parse_smart_json_invalid_returns_none() {
        assert!(parse_smart_json("not json", "sda").is_none());
    }

    #[test]
    fn parse_smart_json_error_returns_none() {
        let err = r#"{"smartctl":{"exit_status":1},"messages":[{"string":"=======> INVALID ARGUMENT TO -T: /dev/sda","severity":"error"}]}"#;
        assert!(parse_smart_json(err, "sda").is_none());
    }

    #[test]
    fn parse_kv_basic() {
        let m = parse_kv("MemTotal: 16384\nMemAvailable: 8192\nSwapTotal: 0\n");
        assert_eq!(m.get("MemTotal"), Some(&16384));
        assert_eq!(m.get("MemAvailable"), Some(&8192));
        assert_eq!(m.get("SwapTotal"), Some(&0));
    }

    #[test]
    fn parse_kv_ignores_bad_lines() {
        let m = parse_kv("garbage\nKey: notanumber\nOther: 42\n");
        assert_eq!(m.get("Other"), Some(&42));
        assert!(!m.contains_key("Key"));
    }

    #[test]
    fn canonicalize_safe_blocks_proc() {
        assert_eq!(canonicalize_safe("/proc/self"), None);
        assert_eq!(canonicalize_safe("/sys/kernel"), None);
    }

    #[test]
    fn canonicalize_safe_allows_tmp() {
        let p = canonicalize_safe("/tmp").unwrap();
        assert_eq!(p, PathBuf::from("/tmp"));
    }
}
