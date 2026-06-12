use std::net::IpAddr;

#[derive(Debug, Clone, Default)]
pub struct SystemPanel {
    pub hostname: String,
    pub cpu_pct: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub disk_used_gb: f32,
    pub disk_total_gb: f32,
    pub uptime_str: String,
    pub ip: String,
}

pub fn load() -> SystemPanel {
    SystemPanel {
        hostname: read_hostname(),
        cpu_pct: read_cpu_pct(),
        ram_used_gb: 0.0,
        ram_total_gb: 0.0,
        disk_used_gb: 0.0,
        disk_total_gb: 0.0,
        uptime_str: read_uptime(),
        ip: read_ip(),
    }
    .with_ram()
    .with_disk()
}

impl SystemPanel {
    fn with_ram(mut self) -> Self {
        let (used, total) = read_ram_gb();
        self.ram_used_gb = used;
        self.ram_total_gb = total;
        self
    }

    fn with_disk(mut self) -> Self {
        let (used, total) = read_disk_gb();
        self.disk_used_gb = used;
        self.disk_total_gb = total;
        self
    }

    pub fn ram_pct(&self) -> f32 {
        if self.ram_total_gb > 0.0 {
            self.ram_used_gb / self.ram_total_gb
        } else {
            0.0
        }
    }

    pub fn disk_pct(&self) -> f32 {
        if self.disk_total_gb > 0.0 {
            self.disk_used_gb / self.disk_total_gb
        } else {
            0.0
        }
    }
}

fn read_hostname() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn read_cpu_pct() -> f32 {
    // Take two snapshots 200ms apart and compute delta
    let snap1 = cpu_snapshot();
    std::thread::sleep(std::time::Duration::from_millis(200));
    let snap2 = cpu_snapshot();

    if let (Some((idle1, total1)), Some((idle2, total2))) = (snap1, snap2) {
        let total_diff = total2.saturating_sub(total1) as f32;
        let idle_diff = idle2.saturating_sub(idle1) as f32;
        if total_diff > 0.0 {
            return (1.0 - idle_diff / total_diff) * 100.0;
        }
    }
    0.0
}

fn cpu_snapshot() -> Option<(u64, u64)> {
    let content = std::fs::read_to_string("/proc/stat").ok()?;
    let line = content.lines().next()?; // "cpu  ..."
    let fields: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse().ok())
        .collect();
    if fields.len() < 4 {
        return None;
    }
    let idle = fields[3];
    let total: u64 = fields.iter().sum();
    Some((idle, total))
}

fn read_ram_gb() -> (f32, f32) {
    let content = match std::fs::read_to_string("/proc/meminfo") {
        Ok(c) => c,
        Err(_) => return (0.0, 0.0),
    };

    let mut total_kb: u64 = 0;
    let mut available_kb: u64 = 0;

    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kb = parse_kb(rest);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            available_kb = parse_kb(rest);
        }
    }

    let total_gb = total_kb as f32 / 1_048_576.0;
    let used_gb = (total_kb.saturating_sub(available_kb)) as f32 / 1_048_576.0;
    (used_gb, total_gb)
}

fn parse_kb(s: &str) -> u64 {
    s.split_whitespace()
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

fn read_disk_gb() -> (f32, f32) {
    // df -k on $HOME to find the partition that holds the home directory
    let home = std::env::var("HOME").unwrap_or_else(|_| "/".into());
    let output = std::process::Command::new("df")
        .args(["-k", "--output=used,size", &home])
        .output();

    if let Ok(out) = output {
        let text = String::from_utf8_lossy(&out.stdout);
        // Second line has the numbers
        if let Some(line) = text.lines().nth(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                let used_kb: f32 = parts[0].parse().unwrap_or(0.0);
                let size_kb: f32 = parts[1].parse().unwrap_or(0.0);
                return (used_kb / 1_048_576.0, size_kb / 1_048_576.0);
            }
        }
    }
    (0.0, 0.0)
}

fn read_uptime() -> String {
    let content = match std::fs::read_to_string("/proc/uptime") {
        Ok(c) => c,
        Err(_) => return "unknown".into(),
    };

    let secs: u64 = content
        .split_whitespace()
        .next()
        .and_then(|v| v.parse::<f64>().ok())
        .map(|f| f as u64)
        .unwrap_or(0);

    let hours = secs / 3600;
    let minutes = (secs % 3600) / 60;

    if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    }
}

fn read_ip() -> String {
    // `ip route get 1` prints the source IP used to reach the internet
    let output = std::process::Command::new("ip")
        .args(["route", "get", "1"])
        .output();

    if let Ok(out) = output {
        let text = String::from_utf8_lossy(&out.stdout);
        // Look for "src <IP>"
        let mut words = text.split_whitespace();
        while let Some(word) = words.next() {
            if word == "src" {
                if let Some(ip) = words.next() {
                    return ip.to_string();
                }
            }
        }
    }
    "unknown".into()
}
