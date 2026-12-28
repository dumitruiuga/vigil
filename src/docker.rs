use crate::model::*;
use serde_json::Value;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

const SOCKET: &str = "/var/run/docker.sock";

pub(crate) fn http_request(method: &str, path: &str, body: Option<&str>) -> Option<(u16, Vec<u8>)> {
    let mut stream = UnixStream::connect(SOCKET).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(10))).ok()?;
    stream.set_write_timeout(Some(Duration::from_secs(10))).ok()?;
    let mut req = format!("{} {} HTTP/1.1\r\nHost: docker\r\nConnection: close\r\n", method, path);
    if let Some(b) = body {
        req.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            b.len(),
            b
        ));
    } else {
        req.push_str("\r\n");
    }
    stream.write_all(req.as_bytes()).ok()?;
    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).ok()?;
    let split = buf.iter().position(|&b| b == b'\n')?;
    let status_line = String::from_utf8_lossy(&buf[..split]);
    let status: u16 = status_line.split_whitespace().nth(1)?.parse().ok()?;
    let mut idx = split + 1;
    while idx + 3 < buf.len() {
        if &buf[idx..idx + 4] == b"\r\n\r\n" {
            break;
        }
        idx += 1;
    }
    let mut body_bytes = buf[idx + 4..].to_vec();
    let header_text = String::from_utf8_lossy(&buf[split + 1..idx.min(buf.len())]).to_lowercase();
    if header_text.contains("transfer-encoding: chunked") {
        let mut out = Vec::new();
        let mut pos = 0usize;
        while pos + 8 <= body_bytes.len() {
            let Some(nl) = body_bytes[pos..].iter().position(|&b| b == b'\n') else { break };
            let size_str_owned = String::from_utf8_lossy(&body_bytes[pos..pos + nl]).into_owned();
            let size = usize::from_str_radix(size_str_owned.trim().trim_start_matches('\r'), 16).ok()?;
            pos += nl + 1;
            if size == 0 {
                break;
            }
            out.extend_from_slice(&body_bytes[pos..(pos + size).min(body_bytes.len())]);
            pos += size + 2;
        }
        body_bytes = out;
    }
    Some((status, body_bytes))
}

pub(crate) fn get_json(path: &str) -> Option<Value> {
    let (status, body) = http_request("GET", path, None)?;
    if status != 200 {
        return None;
    }
    serde_json::from_slice(&body).ok()
}

fn parse_num(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(0.0),
        Value::String(s) => s.parse().unwrap_or(0.0),
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_num_handles_number_and_string() {
        assert_eq!(parse_num(&serde_json::json!(42)), 42.0);
        assert_eq!(parse_num(&serde_json::json!("3.5")), 3.5);
        assert_eq!(parse_num(&serde_json::json!("bad")), 0.0);
        assert_eq!(parse_num(&Value::Null), 0.0);
    }
}

pub struct DockerClient {
    gpu_candidates: std::sync::Mutex<(Vec<String>, f64)>,
}

impl DockerClient {
    pub fn new() -> Self {
        Self { gpu_candidates: std::sync::Mutex::new((Vec::new(), 0.0)) }
    }

    pub fn info(&self) -> DockerInfo {
        let Some(v) = get_json("/version") else {
            return DockerInfo {
                error: Some("cannot connect to /var/run/docker.sock".into()),
                ..Default::default()
            };
        };
        let mut info = DockerInfo {
            server_version: v.get("Version").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            api_version: v.get("ApiVersion").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            ..Default::default()
        };
        if let Some(sys) = get_json("/info") {
            info.ncpu = parse_num(sys.get("NCPU").unwrap_or(&Value::Null)) as u64;
            info.mem_total = parse_num(sys.get("MemTotal").unwrap_or(&Value::Null)) as u64;
            info.containers_running = parse_num(sys.get("ContainersRunning").unwrap_or(&Value::Null)) as u64;
            info.containers_total = parse_num(sys.get("Containers").unwrap_or(&Value::Null)) as u64;
            info.images = parse_num(sys.get("Images").unwrap_or(&Value::Null)) as u64;
        }
        info
    }

    pub fn containers(&self) -> Vec<ContainerInfo> {
        let Some(list) = get_json("/containers/json?all=1") else { return Vec::new() };
        let arr = match list.as_array() {
            Some(a) => a.clone(),
            None => return Vec::new(),
        };
        // Fetch stats in parallel (one thread per running container).
        let running: Vec<String> = arr.iter()
            .filter(|c| c.get("State").and_then(|x| x.as_str()) == Some("running"))
            .filter_map(|c| c.get("Id").and_then(|x| x.as_str()).map(|id| id.chars().take(12).collect::<String>()))
            .collect();
        let handles: Vec<std::thread::JoinHandle<(String, (f64, u64, u64, u64, u64, u64, u64, u64))>> =
            running.iter().map(|id| {
                let id = id.clone();
                std::thread::spawn(move || (id.clone(), Self::stats_static(&id)))
            }).collect();
        let mut stats_map: std::collections::HashMap<String, (f64, u64, u64, u64, u64, u64, u64, u64)> = std::collections::HashMap::new();
        for h in handles {
            if let Ok((id, s)) = h.join() {
                stats_map.insert(id, s);
            }
        }
        let mut out = Vec::new();
        for c in &arr {
            let id = c.get("Id").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let short = id.chars().take(12).collect::<String>();
            let name = c
                .get("Names")
                .and_then(|x| x.as_array())
                .and_then(|a| a.first())
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim_start_matches('/')
                .to_string();
            let image = c.get("Image").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let state = c.get("State").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let status = c.get("Status").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let created = parse_num(c.get("Created").unwrap_or(&Value::Null)) as i64;
            let ports: Vec<String> = c
                .get("Ports")
                .and_then(|x| x.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|p| {
                            let ip = p.get("IP").and_then(|x| x.as_str()).unwrap_or("");
                            let privp = p.get("PrivatePort").and_then(|x| x.as_u64()).unwrap_or(0);
                            let pubp = p.get("PublicPort").and_then(|x| x.as_u64());
                            let ty = p.get("Type").and_then(|x| x.as_str()).unwrap_or("tcp");
                            match pubp {
                                Some(pp) => Some(format!("{}:{}->{} ({})", ip, pp, privp, ty)),
                                None => Some(format!("{} ({} exposed)", privp, ty)),
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();
            let (cpu_pct, mem_bytes, mem_limit, net_rx, net_tx, block_read, block_write, pids) =
                if state == "running" {
                    stats_map.get(&short).copied().unwrap_or((0.0, 0, 0, 0, 0, 0, 0, 0))
                } else {
                    (0.0, 0, 0, 0, 0, 0, 0, 0)
                };
            let mem_pct = if mem_limit > 0 {
                mem_bytes as f64 / mem_limit as f64 * 100.0
            } else {
                0.0
            };
            out.push(ContainerInfo {
                id: short,
                name,
                image,
                state,
                status,
                created,
                ports,
                cpu_pct,
                mem_bytes,
                mem_limit,
                mem_pct,
                net_rx,
                net_tx,
                block_read,
                block_write,
                pids,
            });
        }
        out
    }

    fn stats_static(id: &str) -> (f64, u64, u64, u64, u64, u64, u64, u64) {
        let Some(v) = get_json(&format!("/containers/{}/stats?stream=0", id)) else {
            return (0.0, 0, 0, 0, 0, 0, 0, 0);
        };
        let cpu = v.get("cpu_stats").cloned().unwrap_or(Value::Null);
        let prev_cpu = v.get("precpu_stats").cloned().unwrap_or(Value::Null);
        let cpu_total = parse_num(cpu.get("cpu_usage").and_then(|x| x.get("total_usage")).unwrap_or(&Value::Null));
        let prev_total = parse_num(prev_cpu.get("cpu_usage").and_then(|x| x.get("total_usage")).unwrap_or(&Value::Null));
        let online = parse_num(cpu.get("online_cpus").unwrap_or(&Value::Null));
        let online = if online > 0.0 { online } else { 1.0 };
        let cpu_pct = if cpu_total > prev_total {
            (cpu_total - prev_total) / 1e9 * online * 100.0
        } else {
            0.0
        };
        let mem = v.get("memory_stats").cloned().unwrap_or(Value::Null);
        let mem_bytes = parse_num(mem.get("usage").unwrap_or(&Value::Null)) as u64;
        let mem_limit = parse_num(mem.get("limit").unwrap_or(&Value::Null)) as u64;
        let mut net_rx = 0u64;
        let mut net_tx = 0u64;
        if let Some(nets) = v.get("networks").and_then(|x| x.as_object()) {
            for (_, n) in nets {
                net_rx += parse_num(n.get("rx_bytes").unwrap_or(&Value::Null)) as u64;
                net_tx += parse_num(n.get("tx_bytes").unwrap_or(&Value::Null)) as u64;
            }
        }
        let mut block_read = 0u64;
        let mut block_write = 0u64;
        if let Some(io) = v
            .get("blkio_stats")
            .and_then(|x| x.get("io_service_bytes_recursive"))
            .and_then(|x| x.as_array())
        {
            for e in io {
                let op = e.get("op").and_then(|x| x.as_str()).unwrap_or("");
                let b = parse_num(e.get("value").unwrap_or(&Value::Null)) as u64;
                match op {
                    "Read" => block_read += b,
                    "Write" => block_write += b,
                    _ => {}
                }
            }
        }
        let pids = parse_num(v.get("pids_stats").and_then(|x| x.get("current")).unwrap_or(&Value::Null)) as u64;
        (cpu_pct, mem_bytes, mem_limit, net_rx, net_tx, block_read, block_write, pids)
    }

    /// Run nvidia-smi inside a container that has the GPU mounted (via Docker API, no CLI).
    pub fn gpu(&self) -> Option<GpuInfo> {
        let (cached, cached_at) = self.gpu_candidates.lock().unwrap().clone();
        let mut candidates = cached;
        if candidates.is_empty() || crate::collector::now() - cached_at > 60.0 {
            candidates.clear();
            if let Some(list) = get_json("/containers/json?all=1") {
                if let Some(arr) = list.as_array() {
                    for c in arr {
                        let Some(id) = c.get("Id").and_then(|x| x.as_str()) else { continue };
                        let short = id.chars().take(12).collect::<String>();
                        let Some(inspect) = get_json(&format!("/containers/{}/json", short)) else { continue };
                        let has_gpu = inspect
                            .get("HostConfig")
                            .and_then(|h| h.get("DeviceRequests"))
                            .and_then(|d| d.as_array())
                            .map(|a| !a.is_empty())
                            .unwrap_or(false);
                        if has_gpu {
                            candidates.push(short);
                        }
                    }
                }
            }
            *self.gpu_candidates.lock().unwrap() = (candidates.clone(), crate::collector::now());
        }
        if candidates.is_empty() {
            return None;
        }
        let query = "name,temperature.gpu,utilization.gpu,memory.used,memory.total,power.draw,power.limit,clocks.sm,clocks.mem,fan.speed";
        let body = serde_json::json!({
            "AttachStdout": true,
            "AttachStderr": true,
            "Tty": false,
            "Cmd": ["nvidia-smi", &format!("--query-gpu={}", query), "--format=csv,noheader,nounits"]
        })
        .to_string();
        for cid in &candidates {
            let Some((status, resp)) = http_request("POST", &format!("/containers/{}/exec", cid), Some(&body)) else { continue };
            if status != 201 {
                continue;
            }
            let Some(exec_id) = serde_json::from_slice::<Value>(&resp).ok().and_then(|v| v.get("Id").and_then(|x| x.as_str()).map(|s| s.to_string())) else { continue };
            let start_body = serde_json::json!({"Detach": false, "Tty": false}).to_string();
            let Some((status, out)) = http_request("POST", &format!("/exec/{}/start", &exec_id), Some(&start_body)) else { continue };
            if status != 200 {
                continue;
            }
            let mut text = String::new();
            let mut pos = 0usize;
            while pos + 8 <= out.len() {
                let size = u32::from_be_bytes([out[pos + 4], out[pos + 5], out[pos + 6], out[pos + 7]]) as usize;
                pos += 8;
                if pos + size > out.len() {
                    break;
                }
                text.push_str(&String::from_utf8_lossy(&out[pos..pos + size]));
                pos += size;
            }
            let Some(line) = text.lines().next() else { continue };
            let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
            if parts.len() < 10 {
                continue;
            }
            return Some(GpuInfo {
                name: parts[0].to_string(),
                temp_c: parts.get(1).and_then(|s| s.parse::<f64>().ok()),
                util_pct: parts.get(2).and_then(|s| s.parse::<f64>().ok()),
                mem_used_mib: parts.get(3).and_then(|s| s.parse::<f64>().ok()),
                mem_total_mib: parts.get(4).and_then(|s| s.parse::<f64>().ok()),
                power_w: parts.get(5).and_then(|s| s.parse::<f64>().ok()),
                power_limit_w: parts.get(6).and_then(|s| s.parse::<f64>().ok()),
                clock_sm_mhz: parts.get(7).and_then(|s| s.parse::<f64>().ok()),
                clock_mem_mhz: parts.get(8).and_then(|s| s.parse::<f64>().ok()),
                fan_pct: parts.get(9).and_then(|s| s.parse::<f64>().ok()),
                source: format!("nvidia-smi via container {}", cid),
                ts: crate::collector::now(),
            });
        }
        None
    }
}
