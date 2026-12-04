//! DNS speed test: how fast each provider (and the network's own DNS) answers from here.

use std::time::Instant;

use serde::Serialize;

use crate::diag::udp_query_a;
use crate::dns;

const PROBE_DOMAINS: &[&str] = &["google.com", "cloudflare.com", "wikipedia.org", "youtube.com", "github.com"];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchItem {
    /// provider id, or "network" for the DNS the network hands out
    pub id: String,
    pub name: String,
    pub server: String,
    /// median answer time; None when the server didn't answer
    pub ms: Option<u64>,
}

fn median_ms(server: &str) -> Option<u64> {
    let mut times: Vec<u64> = PROBE_DOMAINS
        .iter()
        .filter_map(|d| {
            let start = Instant::now();
            udp_query_a(server, d).filter(|ips| !ips.is_empty())?;
            Some(start.elapsed().as_millis() as u64)
        })
        .collect();
    if times.len() < 2 {
        return None; // too unreliable to rank
    }
    times.sort_unstable();
    Some(times[times.len() / 2])
}

pub fn run() -> Vec<BenchItem> {
    let mut targets: Vec<(String, String, String)> = dns::PROVIDERS
        .iter()
        .map(|p| (p.id.to_string(), p.name.to_string(), p.v4[0].to_string()))
        .collect();

    // Compare against the network's DNS too, but only while it's in use (mode "auto").
    let state = dns::state();
    if state.mode == "auto" {
        if let Some(server) = state.adapters.first().and_then(|a| a.dns.iter().find(|s| !s.contains(':'))) {
            targets.push(("network".into(), "DNS jaringan".into(), server.clone()));
        }
    }

    let handles: Vec<_> = targets
        .into_iter()
        .map(|(id, name, server)| {
            std::thread::spawn(move || {
                let ms = median_ms(&server);
                BenchItem { id, name, server, ms }
            })
        })
        .collect();
    let mut items: Vec<BenchItem> = handles.into_iter().filter_map(|h| h.join().ok()).collect();
    items.sort_by_key(|i| i.ms.unwrap_or(u64::MAX));
    items
}
