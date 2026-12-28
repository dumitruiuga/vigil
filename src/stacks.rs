use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

use crate::docker::http_request;

#[derive(Debug, Clone, Serialize)]
pub struct StackInfo {
    pub project: String,
    pub config_file: String,
    pub working_dir: String,
    pub services: Vec<String>,
    pub containers: u64,
    pub running: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StackYaml {
    pub project: String,
    pub path: String,
    pub yaml: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StackTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub yaml: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SaveReq {
    pub project: String,
    pub yaml: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SaveResp {
    pub ok: bool,
    pub error: Option<String>,
    pub path: Option<String>,
}

/// Discover Compose projects from container labels (no CLI needed).
pub fn list_stacks() -> Vec<StackInfo> {
    let Some(list) = crate::docker::get_json("/containers/json?all=1") else {
        return Vec::new();
    };
    let Some(arr) = list.as_array() else { return Vec::new() };
    let mut map: std::collections::BTreeMap<String, StackInfo> = std::collections::BTreeMap::new();
    for c in arr {
        let labels = c.get("Labels").and_then(|x| x.as_object());
        let Some(labels) = labels else { continue };
        let project = labels.get("com.docker.compose.project").and_then(|x| x.as_str()).unwrap_or("");
        if project.is_empty() {
            continue;
        }
        let entry = map.entry(project.to_string()).or_insert_with(|| StackInfo {
            project: project.to_string(),
            config_file: labels.get("com.docker.compose.project.config_files").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            working_dir: labels.get("com.docker.compose.project.working_dir").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            services: Vec::new(),
            containers: 0,
            running: 0,
        });
        entry.containers += 1;
        if c.get("State").and_then(|x| x.as_str()) == Some("running") {
            entry.running += 1;
        }
        let svc = labels.get("com.docker.compose.service").and_then(|x| x.as_str()).unwrap_or("");
        if !svc.is_empty() && !entry.services.contains(&svc.to_string()) {
            entry.services.push(svc.to_string());
        }
    }
    map.into_values().collect()
}

/// Read a stack's YAML. Only files under a safe root are allowed.
pub fn read_stack_yaml(project: &str) -> Option<StackYaml> {
    let stacks = list_stacks();
    let info = stacks.iter().find(|s| s.project == project)?;
    let mut path = info.config_file.clone();
    if path.is_empty() || !is_safe_stack_path(&path) {
        // Label path may be stale: search working_dir for a compose file.
        path = find_compose_file(&info.working_dir, project)?;
    }
    if !is_safe_stack_path(&path) {
        return None;
    }
    let yaml = fs::read_to_string(&path).ok()?;
    Some(StackYaml { project: project.to_string(), path, yaml })
}

fn find_compose_file(root: &str, project: &str) -> Option<String> {
    if root.is_empty() {
        return None;
    }
    // Prefer the file directly in the working dir, then a dir named after the project.
    let direct = PathBuf::from(root).join("docker-compose.yml");
    if direct.is_file() {
        return Some(direct.to_string_lossy().to_string());
    }
    let named = PathBuf::from(root).join(project).join("docker-compose.yml");
    if named.is_file() {
        return Some(named.to_string_lossy().to_string());
    }
    // Fallback: shallow recursive search, preferring files whose parent dir matches the project.
    let mut candidates: Vec<(usize, String)> = Vec::new();
    let mut stack: Vec<(PathBuf, usize)> = vec![(PathBuf::from(root), 0)];
    while let Some((dir, depth)) = stack.pop() {
        if depth > 3 {
            continue;
        }
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push((p, depth + 1));
            } else if p.file_name().and_then(|n| n.to_str()) == Some("docker-compose.yml")
                || p.file_name().and_then(|n| n.to_str()) == Some("docker-compose.yaml")
            {
                let parent_match = p.parent().and_then(|d| d.file_name()).and_then(|n| n.to_str()) == Some(project);
                candidates.push((if parent_match { 0 } else { 1 }, p.to_string_lossy().to_string()));
            }
        }
    }
    candidates.sort();
    candidates.into_iter().next().map(|(_, p)| p)
}

fn is_safe_stack_path(path: &str) -> bool {
    // Only allow files under /data/compose, /projects, or /agent-home (mounted, writable).
    let p = PathBuf::from(path);
    let Ok(canon) = fs::canonicalize(&p) else { return false };
    let s = canon.to_string_lossy();
    s.starts_with("/data/compose/") || s.starts_with("/projects/") || s.starts_with("/agent-home/")
}

/// Lightweight YAML sanity check (no YAML parser dependency).
/// Rejects tabs, bad indentation, missing `services:` and duplicate top-level keys.
pub fn validate_yaml(yaml: &str) -> Result<(), String> {
    if yaml.trim().is_empty() {
        return Err("empty YAML".into());
    }
    let mut has_services = false;
    let mut seen_top: Vec<String> = Vec::new();
    for (i, line) in yaml.lines().enumerate() {
        if line.contains('\t') {
            return Err(format!("line {}: tab indentation is not allowed", i + 1));
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if indent % 2 != 0 {
            return Err(format!("line {}: indentation must be a multiple of 2", i + 1));
        }
        if indent == 0 {
            let key = trimmed.split(':').next().unwrap_or("").trim();
            if key.is_empty() {
                return Err(format!("line {}: missing key", i + 1));
            }
            if seen_top.contains(&key.to_string()) {
                return Err(format!("line {}: duplicate top-level key '{}'", i + 1, key));
            }
            seen_top.push(key.to_string());
            if key == "services" {
                has_services = true;
            }
        }
    }
    if !has_services {
        return Err("missing top-level 'services:'".into());
    }
    Ok(())
}

/// Save YAML to a stack's config file (validated first). Creates the file if it does not exist.
pub fn save_stack_yaml(project: &str, yaml: &str) -> SaveResp {
    if !valid_project_name(project) {
        return SaveResp { ok: false, error: Some("invalid project name".into()), path: None };
    }
    if let Err(e) = validate_yaml(yaml) {
        return SaveResp { ok: false, error: Some(format!("invalid YAML: {}", e)), path: None };
    }
    let stacks = list_stacks();
    let existing = stacks.iter().find(|s| s.project == project);
    let path = existing
        .map(|s| s.config_file.clone())
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| format!("/data/compose/{}/docker-compose.yml", project));
    if !is_safe_stack_path(&path) && !path.starts_with("/data/compose/") {
        return SaveResp { ok: false, error: Some("unsafe path".into()), path: None };
    }
    let parent = PathBuf::from(&path).parent().map(|p| p.to_path_buf());
    if let Some(dir) = parent {
        if let Err(e) = fs::create_dir_all(&dir) {
            return SaveResp { ok: false, error: Some(format!("cannot create dir: {}", e)), path: None };
        }
    }
    if let Err(e) = fs::write(&path, yaml) {
        return SaveResp { ok: false, error: Some(format!("write failed: {}", e)), path: None };
    }
    SaveResp { ok: true, error: None, path: Some(path) }
}

fn valid_project_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Deploy a stack via the Docker API (no CLI needed).
/// Creates a container from the first service's image and starts it.
/// Returns an error string if the API rejects it.
pub fn deploy_stack(project: &str) -> Result<String, String> {
    let stacks = list_stacks();
    let info = stacks.iter().find(|s| s.project == project).ok_or("stack not found")?;
    let Some(yaml) = read_stack_yaml(project) else {
        return Err("cannot read stack YAML".into());
    };
    // Extract first service image from YAML (simple scan).
    let image = extract_first_image(&yaml.yaml).ok_or("no service image found in YAML")?;
    let name = format!("{}-deploy", project);
    let body = serde_json::json!({
        "Image": image,
        "Name": name,
        "HostConfig": {}
    }).to_string();
    let Some((status, resp)) = http_request("POST", "/containers/create", Some(&body)) else {
        return Err("docker socket unavailable".into());
    };
    if status != 201 {
        return Err(format!("create rejected ({}): {}", status, String::from_utf8_lossy(&resp)));
    }
    let id = serde_json::from_slice::<Value>(&resp).ok().and_then(|v| v.get("Id").and_then(|x| x.as_str()).map(|s| s.to_string()))
        .ok_or("no container id returned")?;
    let Some((status, _)) = http_request("POST", &format!("/containers/{}/start", id), None) else {
        return Err("docker socket unavailable".into());
    };
    if status != 204 && status != 200 {
        return Err(format!("start rejected ({})", status));
    }
    Ok(format!("deployed {} from {}", name, image))
}

fn extract_first_image(yaml: &str) -> Option<String> {
    let mut in_services = false;
    let mut service_indent: Option<usize> = None;
    for line in yaml.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if indent == 0 && trimmed.starts_with("services:") {
            in_services = true;
            continue;
        }
        if in_services && indent == 0 {
            break;
        }
        if in_services && service_indent.is_none() && indent > 0 && trimmed.ends_with(':') {
            service_indent = Some(indent);
        }
        if in_services && service_indent.is_some() && indent > service_indent.unwrap() && trimmed.starts_with("image:") {
            return Some(trimmed.trim_start_matches("image:").trim().trim_matches('"').trim_matches('\'').to_string());
        }
    }
    None
}

pub fn templates() -> Vec<StackTemplate> {
    vec![
        StackTemplate {
            id: "web".into(),
            name: "Web service".into(),
            description: "Single web container with a published port.".into(),
            yaml: "services:\n  web:\n    image: nginx:latest\n    ports:\n      - \"8080:80\"\n    restart: unless-stopped\n".into(),
        },
        StackTemplate {
            id: "db".into(),
            name: "Database".into(),
            description: "PostgreSQL with a named volume.".into(),
            yaml: "services:\n  db:\n    image: postgres:16\n    environment:\n      POSTGRES_PASSWORD: changeme\n    volumes:\n      - pgdata:/var/lib/postgresql/data\n    restart: unless-stopped\n\nvolumes:\n  pgdata:\n".into(),
        },
        StackTemplate {
            id: "monitor".into(),
            name: "Monitor".into(),
            description: "Vigil monitor with Docker socket access.".into(),
            yaml: "services:\n  vigil:\n    build: .\n    image: vigil:latest\n    container_name: vigil\n    network_mode: host\n    pid: host\n    environment:\n      - PORT=8888\n      - VIGIL_TOKEN=${VIGIL_TOKEN:-}\n    volumes:\n      - /var/run/docker.sock:/var/run/docker.sock\n      - /proc:/proc:ro\n      - /sys:/sys:ro\n    restart: unless-stopped\n".into(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_yaml_accepts_services() {
        assert!(validate_yaml("services:\n  web:\n    image: nginx:latest\n").is_ok());
    }

    #[test]
    fn validate_yaml_rejects_tabs_and_missing_services() {
        assert!(validate_yaml("services:\n\tweb:\n").is_err());
        assert!(validate_yaml("foo: bar\n").is_err());
        assert!(validate_yaml("services:\n  a:\nservices:\n  b:\n").is_err());
    }

    #[test]
    fn valid_project_name_checks() {
        assert!(valid_project_name("my-stack_1"));
        assert!(!valid_project_name("bad/name"));
        assert!(!valid_project_name(""));
    }

    #[test]
    fn extract_first_image_works() {
        let yaml = "services:\n  web:\n    image: nginx:latest\n    ports:\n      - \"8080:80\"\n";
        assert_eq!(extract_first_image(yaml).as_deref(), Some("nginx:latest"));
    }
}
