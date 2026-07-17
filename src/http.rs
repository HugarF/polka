use std::time::Duration;

/// Build ureq agent. `proxy` examples:
/// - empty → direct
/// - `127.0.0.1:12334` → `http://127.0.0.1:12334`
/// - `http://127.0.0.1:12334`
pub fn agent(proxy: &str) -> Result<ureq::Agent, String> {
    let mut builder = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(30));

    let p = proxy.trim();
    if !p.is_empty() {
        let url = normalize_proxy(p);
        let proxy = ureq::Proxy::new(&url).map_err(|e| format!("прокси «{url}»: {e}"))?;
        builder = builder.proxy(proxy);
    }

    Ok(builder.build())
}

fn normalize_proxy(p: &str) -> String {
    if p.contains("://") {
        p.to_string()
    } else {
        // Hiddify / local mixed port as plain host:port
        format!("http://{p}")
    }
}

pub fn get(proxy: &str, url: &str) -> Result<ureq::Response, String> {
    let agent = agent(proxy)?;
    agent
        .get(url)
        .set("Accept", "application/json")
        .set(
            "User-Agent",
            "media-rater/0.1 (personal; +https://localhost)",
        )
        .call()
        .map_err(|e| e.to_string())
}

pub fn get_bytes(proxy: &str, url: &str) -> Result<ureq::Response, String> {
    let agent = agent(proxy)?;
    agent
        .get(url)
        .set(
            "User-Agent",
            "media-rater/0.1 (personal; +https://localhost)",
        )
        .call()
        .map_err(|e| e.to_string())
}
