//! Minimaler MCP-Client (Streamable HTTP, JSON-RPC) für den Teradata-MCP-Server.
//!
//! Nur das Nötige: `initialize`, `tools/call`. Antworten kommen als JSON oder als
//! Server-Sent Events (`data: {...}`); beides wird gelesen.

use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};

use crate::td::{Executor, Row, TdError};

pub struct McpClient {
    url: String,
    agent: ureq::Agent,
    session: Option<String>,
    next_id: u64,
}

impl McpClient {
    /// Verbindet und initialisiert die MCP-Session.
    pub fn connect(url: &str) -> Result<Self> {
        if url.is_empty() {
            bail!("MCP-Endpunkt fehlt: [mcp] url in maigrate.local.toml setzen");
        }
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(300)))
            .http_status_as_error(false)
            .build()
            .into();
        let mut c = McpClient {
            url: url.to_owned(),
            agent,
            session: None,
            next_id: 1,
        };
        c.request(
            "initialize",
            json!({
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": {"name": "maigrate", "version": env!("CARGO_PKG_VERSION")}
            }),
        )
        .context("MCP initialize")?;
        c.post(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))?;
        Ok(c)
    }

    fn post(&mut self, body: &Value) -> Result<String> {
        let mut req = self
            .agent
            .post(&self.url)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json, text/event-stream");
        if let Some(s) = &self.session {
            req = req.header("mcp-session-id", s);
        }
        let mut resp = req
            .send(body.to_string())
            .with_context(|| format!("MCP-Server nicht erreichbar: {}", self.url))?;
        if let Some(s) = resp
            .headers()
            .get("mcp-session-id")
            .and_then(|v| v.to_str().ok())
        {
            self.session = Some(s.to_owned());
        }
        let status = resp.status();
        let text = resp
            .body_mut()
            .read_to_string()
            .context("MCP-Antwort lesen")?;
        if !status.is_success() {
            bail!(
                "MCP-Server antwortet mit HTTP {status}: {}",
                text.chars().take(300).collect::<String>()
            );
        }
        Ok(text)
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id;
        self.next_id += 1;
        let text =
            self.post(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        let msg = parse_response(&text, id)?;
        if let Some(e) = msg.get("error") {
            bail!("MCP-Fehler bei {method}: {e}");
        }
        msg.get("result")
            .cloned()
            .ok_or_else(|| anyhow!("MCP-Antwort ohne result"))
    }

    /// Ruft ein Tool auf und liefert den Text des ersten Inhalts.
    pub fn call_tool(&mut self, name: &str, args: Value) -> Result<(bool, String)> {
        let r = self.request("tools/call", json!({"name": name, "arguments": args}))?;
        let is_error = r.get("isError").and_then(Value::as_bool).unwrap_or(false);
        let text = r["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        Ok((is_error, text))
    }
}

/// Sucht in JSON oder SSE die Antwort mit der passenden id.
fn parse_response(text: &str, id: u64) -> Result<Value> {
    let t = text.trim_start();
    if t.starts_with('{') {
        return serde_json::from_str(t).context("MCP-Antwort ist kein JSON");
    }
    for line in text.lines() {
        if let Some(data) = line.strip_prefix("data:") {
            let v: Value = match serde_json::from_str(data.trim()) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if v.get("id").and_then(Value::as_u64) == Some(id) {
                return Ok(v);
            }
        }
    }
    bail!(
        "keine MCP-Antwort mit id {id}: {}",
        text.chars().take(300).collect::<String>()
    )
}

/// [`Executor`] über ein SQL-Tool des MCP-Servers.
pub struct McpExecutor {
    client: McpClient,
    tool: String,
    url: String,
}

impl McpExecutor {
    pub fn connect(url: &str, tool: &str) -> Result<Self> {
        Ok(Self {
            client: McpClient::connect(url)?,
            tool: tool.to_owned(),
            url: url.to_owned(),
        })
    }
}

impl Executor for McpExecutor {
    fn exec(&mut self, sql: &str) -> Result<Result<Vec<Row>, TdError>> {
        let (is_error, text) = self.client.call_tool(&self.tool, json!({"sql": sql}))?;
        Ok(parse_sql_result(is_error, &text))
    }

    fn fork(&self) -> Result<Option<Box<dyn Executor + Send>>> {
        Ok(Some(Box::new(McpExecutor::connect(&self.url, &self.tool)?)))
    }
}

/// Wertet die Antwort von `base_readQuery` aus.
fn parse_sql_result(is_error: bool, text: &str) -> Result<Vec<Row>, TdError> {
    if !is_error
        && let Ok(v) = serde_json::from_str::<Value>(text)
        && v.get("status").and_then(Value::as_str) == Some("success")
    {
        let rows = v["results"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|r| {
                        r.as_object()
                            .map(|o| {
                                o.iter()
                                    .map(|(k, v)| {
                                        let s = match v {
                                            Value::Null => None,
                                            Value::String(s) => Some(s.trim_end().to_owned()),
                                            other => Some(other.to_string()),
                                        };
                                        (k.clone(), s)
                                    })
                                    .collect()
                            })
                            .unwrap_or_default()
                    })
                    .collect()
            })
            .unwrap_or_default();
        return Ok(rows);
    }
    Err(TdError::from_driver_text(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_sse_und_ergebnis() {
        let sse =
            "event: message\ndata: {\"jsonrpc\":\"2.0\",\"id\":3,\"result\":{\"content\":[]}}\n\n";
        assert!(parse_response(sse, 3).unwrap().get("result").is_some());
        assert!(parse_response(sse, 4).is_err());

        let ok = r#"{"status": "success", "results": [{"n": "5", "t": "AB  ", "x": null}]}"#;
        let rows = parse_sql_result(false, ok).unwrap();
        assert_eq!(rows[0]["n"].as_deref(), Some("5"));
        assert_eq!(rows[0]["t"].as_deref(), Some("AB"));
        assert_eq!(rows[0]["x"], None);

        let err = parse_sql_result(
            false,
            "Error: (x) [Error 3803] Table 'T' already exists.  at gosqldriver/",
        );
        assert_eq!(err.unwrap_err().code, Some(3803));
    }
}
