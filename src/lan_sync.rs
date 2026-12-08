use crate::models::WorkspaceData;
use std::net::{Ipv4Addr, UdpSocket};
use std::time::Duration;

fn is_tunnel_or_virtual_iface(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("lo")
        || n.starts_with("utun")
        || n.starts_with("tun")
        || n.starts_with("tap")
        || n.starts_with("wg")
        || n.starts_with("tailscale")
        || n.starts_with("docker")
        || n.starts_with("veth")
        || n.starts_with("br-")
        || n.starts_with("bridge")
        || n.starts_with("awdl")
        || n.starts_with("llw")
        || n.starts_with("gif")
        || n.starts_with("stf")
}

fn lan_ip_priority(iface: &str, ip: Ipv4Addr) -> u8 {
    if ip.is_loopback() || ip.is_link_local() || ip.is_unspecified() {
        return 255;
    }
    let oct = ip.octets();
    let is_virtual = is_tunnel_or_virtual_iface(iface);
    let is_192 = oct[0] == 192 && oct[1] == 168;
    let is_10 = oct[0] == 10;
    let is_172_priv = oct[0] == 172 && (16..=31).contains(&oct[1]);

    match (is_virtual, is_192, is_10, is_172_priv) {
        (false, true, _, _) => 0,  // Best: physical NIC 192.168.x.x (Wi-Fi / Ethernet)
        (false, false, true, _) => 1, // Second: physical NIC 10.x.x.x
        (false, false, false, false) => 2,
        (false, false, false, true) => 3, // Physical 172.16-31.x.x
        (true, true, _, _) => 10,
        (true, false, true, _) => 11,
        (true, false, false, true) => 20, // VPN/Docker 172.16-31.x.x — lowest priority
        (true, false, false, false) => 21,
    }
}

/// Enumerates local IPv4 addresses paired with interface names, sorted by LAN suitability.
pub fn list_local_lan_ips() -> Vec<(String, String)> {
    let mut found: Vec<(u8, String, String)> = Vec::new();

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        if let Ok(out) = std::process::Command::new("ifconfig").output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                let mut current_iface = String::new();
                for line in text.lines() {
                    if !line.starts_with('\t') && !line.starts_with(' ') {
                        if let Some((name, _)) = line.split_once(':') {
                            current_iface = name.trim().to_string();
                        }
                    } else if let Some(rest) = line.trim_start().strip_prefix("inet ") {
                        let ip_str = rest.split_whitespace().next().unwrap_or("");
                        if let Ok(ip) = ip_str.parse::<Ipv4Addr>() {
                            let prio = lan_ip_priority(&current_iface, ip);
                            if prio < 255 {
                                found.push((prio, current_iface.clone(), ip.to_string()));
                            }
                        }
                    }
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = std::process::Command::new("ipconfig").output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                let mut current_iface = String::from("Ethernet");
                for line in text.lines() {
                    let t = line.trim();
                    if t.ends_with(':') && !t.contains("IPv4") {
                        current_iface = t.trim_end_matches(':').to_string();
                    } else if t.contains("IPv4 Address") {
                        if let Some((_, rhs)) = t.split_once(':') {
                            let ip_str = rhs.trim().trim_end_matches("(Preferred)").trim();
                            if let Ok(ip) = ip_str.parse::<Ipv4Addr>() {
                                let prio = lan_ip_priority(&current_iface, ip);
                                if prio < 255 {
                                    found.push((prio, current_iface.clone(), ip.to_string()));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                if let std::net::IpAddr::V4(ip) = addr.ip() {
                    let s = ip.to_string();
                    if !found.iter().any(|(_, _, existing)| existing == &s) {
                        let prio = lan_ip_priority("default_route", ip);
                        if prio < 255 {
                            found.push((prio, "default".into(), s));
                        }
                    }
                }
            }
        }
    }

    found.sort_by_key(|(prio, _, _)| *prio);
    found
        .into_iter()
        .map(|(_, iface, ip)| (iface, ip))
        .collect()
}

pub fn detect_local_lan_ip() -> String {
    list_local_lan_ips()
        .into_iter()
        .next()
        .map(|(_, ip)| ip)
        .unwrap_or_else(|| "127.0.0.1".to_string())
}

pub fn test_lan_peer_health(peer_base_url: &str) -> Result<String, String> {
    let base = peer_base_url.trim().trim_end_matches('/');
    if !(base.starts_with("http://") || base.starts_with("https://")) {
        return Err("Peer URL must start with http:// or https://".into());
    }
    let url = format!("{}/health", base);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    rt.block_on(async {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .map_err(|e| e.to_string())?;
        let resp = client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("LAN host unreachable ({}): {}", url, e))?;
        if resp.status().is_success() {
            Ok(format!("LAN Host Online: {} (HTTP 200)", base))
        } else {
            Err(format!("LAN Host returned HTTP {}", resp.status().as_u16()))
        }
    })
}

pub fn pull_workspace_from_lan_peer(
    peer_base_url: &str,
    access_token: &str,
) -> Result<WorkspaceData, String> {
    let base = peer_base_url.trim().trim_end_matches('/');
    if !(base.starts_with("http://") || base.starts_with("https://")) {
        return Err("Peer URL must start with http:// or https://".into());
    }
    let url = format!("{}/api/v1/workspace", base);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    rt.block_on(async {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| e.to_string())?;
        let mut req = client.get(&url);
        if !access_token.trim().is_empty() {
            req = req.bearer_auth(access_token.trim());
        }
        let resp = req
            .send()
            .await
            .map_err(|e| format!("LAN pull failed for {}: {}", url, e))?;
        if !resp.status().is_success() {
            return Err(format!("LAN host returned HTTP {}", resp.status().as_u16()));
        }
        let ws: WorkspaceData = resp
            .json()
            .await
            .map_err(|e| format!("Invalid workspace payload from LAN host: {}", e))?;
        if ws.companies.is_empty() {
            return Err("LAN host workspace has no companies".into());
        }
        Ok(ws)
    })
}

pub fn push_workspace_to_lan_peer(
    peer_base_url: &str,
    access_token: &str,
    ws: &WorkspaceData,
) -> Result<u64, String> {
    let base = peer_base_url.trim().trim_end_matches('/');
    if !(base.starts_with("http://") || base.starts_with("https://")) {
        return Err("Peer URL must start with http:// or https://".into());
    }
    let url = format!("{}/api/v1/workspace/sync", base);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    rt.block_on(async {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .build()
            .map_err(|e| e.to_string())?;
        let mut req = client.post(&url).json(ws);
        if !access_token.trim().is_empty() {
            req = req.bearer_auth(access_token.trim());
        }
        let resp = req
            .send()
            .await
            .map_err(|e| format!("LAN push failed for {}: {}", url, e))?;
        if !resp.status().is_success() {
            let code = resp.status().as_u16();
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("LAN push rejected (HTTP {}): {}", code, text));
        }
        let v: serde_json::Value = resp.json().await.unwrap_or_default();
        Ok(v.get("revision").and_then(|r| r.as_u64()).unwrap_or(ws.workspace_revision + 1))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lan_ip_priority_prefers_physical_192_over_172_utun() {
        let phys_192 = lan_ip_priority("en0", Ipv4Addr::new(192, 168, 1, 4));
        let vpn_172 = lan_ip_priority("utun0", Ipv4Addr::new(172, 16, 0, 2));
        assert!(phys_192 < vpn_172);
        let detected = detect_local_lan_ip();
        assert!(!detected.is_empty());
    }
}
