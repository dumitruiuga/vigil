use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CpuInfo {
    pub total: f64,
    pub per_core: Vec<f64>,
    pub freq_mhz: Vec<Option<f64>>,
    pub model: String,
    pub cores: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemInfo {
    pub total: u64,
    pub used: u64,
    pub available: u64,
    pub buffers: u64,
    pub cached: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub percent: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiskInfo {
    pub mount: String,
    pub total: u64,
    pub used: u64,
    pub avail: u64,
    pub percent: f64,
    pub read_bps: f64,
    pub write_bps: f64,
    pub read_iops: f64,
    pub write_iops: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct NetInfo {
    pub iface: String,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pub rx_total: u64,
    pub tx_total: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThermalInfo {
    pub name: String,
    pub temp_c: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f64,
    pub mem_bytes: u64,
    pub mem_percent: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct HostSnapshot {
    pub ts: f64,
    pub hostname: String,
    pub os: String,
    pub kernel: String,
    pub uptime_s: u64,
    pub load1: f64,
    pub load5: f64,
    pub load15: f64,
    pub cpu: CpuInfo,
    pub mem: MemInfo,
    pub disks: Vec<DiskInfo>,
    pub net: Vec<NetInfo>,
    pub temps: Vec<ThermalInfo>,
    pub processes: Vec<ProcessInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GpuInfo {
    pub name: String,
    pub temp_c: Option<f64>,
    pub util_pct: Option<f64>,
    pub mem_used_mib: Option<f64>,
    pub mem_total_mib: Option<f64>,
    pub power_w: Option<f64>,
    pub power_limit_w: Option<f64>,
    pub clock_sm_mhz: Option<f64>,
    pub clock_mem_mhz: Option<f64>,
    pub fan_pct: Option<f64>,
    pub source: String,
    pub ts: f64,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct GpuStats {
    pub temp_min: Option<f64>,
    pub temp_max: Option<f64>,
    pub util_min: Option<f64>,
    pub util_max: Option<f64>,
    pub mem_min_pct: Option<f64>,
    pub mem_max_pct: Option<f64>,
    pub samples: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContainerInfo {
    pub id: String,
    pub name: String,
    pub image: String,
    pub state: String,
    pub status: String,
    pub created: i64,
    pub ports: Vec<String>,
    pub cpu_pct: f64,
    pub mem_bytes: u64,
    pub mem_limit: u64,
    pub mem_pct: f64,
    pub net_rx: u64,
    pub net_tx: u64,
    pub block_read: u64,
    pub block_write: u64,
    pub pids: u64,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct DockerInfo {
    pub server_version: String,
    pub api_version: String,
    pub ncpu: u64,
    pub mem_total: u64,
    pub containers_running: u64,
    pub containers_total: u64,
    pub images: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HistoryPoint {
    pub ts: f64,
    pub cpu: f64,
    pub mem_pct: f64,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pub gpu_temp: Option<f64>,
    pub gpu_util: Option<f64>,
    pub gpu_mem_pct: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Snapshot {
    pub ts: f64,
    pub host: Option<HostSnapshot>,
    pub gpu: Option<GpuInfo>,
    pub gpu_stats: GpuStats,
    pub docker: DockerInfo,
    pub containers: Vec<ContainerInfo>,
    pub history: Vec<HistoryPoint>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FilesResponse {
    pub path: String,
    pub parent: Option<String>,
    pub entries: Vec<FileEntry>,
    pub error: Option<String>,
}
