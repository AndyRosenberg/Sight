//! `sight serve` — the same core, over HTTP.
//!
//! This is not a second implementation. It is the second host, and it
//! exists for two reasons: the window can be developed in a browser
//! without building a desktop binary, and a bundle that can be read by a
//! dumb HTTP client is a bundle any editor can read. If the protocol only
//! worked through Tauri IPC, it would be a plugin, not a protocol.
//!
//! Routing is all this file does. The answers come from `sight_core::api`,
//! which is the same code the desktop window calls over IPC.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use sight_core::api::{self, SliceQuery};

pub fn run(root: PathBuf, port: u16) -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))
        .with_context(|| format!("cannot bind 127.0.0.1:{port}"))?;
    println!("sight serve  http://127.0.0.1:{port}  ({})", root.display());

    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        // One request per connection, no keep-alive. A dev server that
        // handles two at once needs a thread pool and a shutdown story,
        // and this needs neither.
        if let Err(e) = handle(stream, &root) {
            eprintln!("sight serve: {e:#}");
        }
    }
    Ok(())
}

/// The largest body this server will read. A save is a file, and no source
/// file is sixteen megabytes; anything larger is not a request, it is a way
/// to make the process allocate until it dies.
const MAX_BODY: usize = 16 * 1024 * 1024;

fn handle(stream: TcpStream, root: &Path) -> Result<()> {
    let mut reader = BufReader::new(&stream);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    if request_line.is_empty() {
        return Ok(());
    }
    // Four headers matter: how long the body is, and the three that decide
    // whether this request came from a page that has any business here.
    let mut length = 0usize;
    let mut host = String::new();
    let mut origin: Option<String> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim().to_string();
        match name.trim().to_ascii_lowercase().as_str() {
            "content-length" => length = value.parse().unwrap_or(0),
            "host" => host = value,
            "origin" => origin = Some(value),
            _ => {}
        }
    }

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let target = parts.next().unwrap_or("/");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));

    // A browser sends `Origin` on every cross-site request and cannot lie
    // about it. curl sends none. So: absent is fine, present must be this
    // machine, and the check runs before the route does any work.
    if let Some(origin) = &origin {
        if !is_loopback_origin(origin) {
            return refuse(stream, "403 Forbidden", "this origin is not this machine");
        }
    }
    // DNS rebinding is the other way in: a name that resolves to 127.0.0.1
    // arrives with the attacker's name in `Host`. The server only answers to
    // names that could only have been typed by someone on this machine.
    if !is_loopback_host(&host) {
        return refuse(stream, "403 Forbidden", "this host is not this machine");
    }

    // A browser asks before it sends a JSON body. Answering the question is
    // the whole of preflight support, and without it a save from a page
    // never leaves the tab.
    if method == "OPTIONS" {
        let allow = origin.as_deref().unwrap_or("*");
        let mut out = stream;
        write!(
            out,
            "HTTP/1.1 204 No Content\r\naccess-control-allow-origin: {allow}\r\naccess-control-allow-methods: GET, POST, OPTIONS\r\naccess-control-allow-headers: content-type\r\naccess-control-max-age: 600\r\ncache-control: no-store\r\nconnection: close\r\n\r\n"
        )?;
        out.flush()?;
        return Ok(());
    }

    if length > MAX_BODY {
        return refuse(
            stream,
            "413 Payload Too Large",
            "the body is larger than a file",
        );
    }
    let mut body = vec![0u8; length];
    if length > 0 {
        std::io::Read::read_exact(&mut reader, &mut body)?;
    }

    let (status, body) = match route(method, path, query, &body, root) {
        Ok(body) => ("200 OK", body),
        Err(e) => (
            "400 Bad Request",
            serde_json::json!({ "error": format!("{e:#}") }).to_string(),
        ),
    };

    let allow = origin.as_deref().unwrap_or("*");
    let mut out = stream;
    write!(
        out,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\naccess-control-allow-origin: {allow}\r\ncache-control: no-store\r\nconnection: close\r\n\r\n",
        body.len()
    )?;
    out.write_all(body.as_bytes())?;
    out.flush()?;
    Ok(())
}

/// A refusal is a normal response, not an error to log.
fn refuse(mut stream: TcpStream, status: &str, reason: &str) -> Result<()> {
    let body = serde_json::json!({ "error": reason }).to_string();
    write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\ncache-control: no-store\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )?;
    stream.flush()?;
    Ok(())
}

/// `127.0.0.1`, `localhost`, or `[::1]`, with or without the port.
fn is_loopback_host(host: &str) -> bool {
    let name = host.rsplit_once(':').map(|(name, _)| name).unwrap_or(host);
    matches!(name, "127.0.0.1" | "localhost" | "[::1]" | "::1")
}

/// The same rule for an origin, which carries a scheme.
fn is_loopback_origin(origin: &str) -> bool {
    // `null` is what a sandboxed iframe sends. It is not this machine.
    let Some((_, rest)) = origin.split_once("://") else {
        return false;
    };
    let authority = rest.split('/').next().unwrap_or(rest);
    is_loopback_host(authority)
}

fn route(method: &str, path: &str, query: &str, body: &[u8], root: &Path) -> Result<String> {
    let q = Query::parse(query);
    // A write is the only verb that needs a body, and it is the only verb
    // that is not a GET, so the method is checked once at the top.
    if method == "POST" && path == "/api/write" {
        let req: api::WriteRequest = serde_json::from_slice(body).context("bad write body")?;
        return Ok(serde_json::to_string(&api::save(root, req)?)?);
    }
    Ok(match path {
        "/api/workspace" => serde_json::to_string(&api::workspace(root)?)?,
        "/api/levels" => serde_json::to_string(&api::levels(root)?)?,
        "/api/slice" => serde_json::to_string(&api::slice(
            root,
            SliceQuery {
                level: q.get("level").and_then(|v| v.parse().ok()).unwrap_or(1),
                scope: q.get("scope"),
                feature: q.get("feature"),
                limit: q.get("limit").and_then(|v| v.parse().ok()),
                layout: q.get("layout"),
                from: q.get("from"),
                direction: q.get("direction"),
            },
        )?)?,
        "/api/node" => {
            let id = q.get("id").context("missing ?id")?;
            serde_json::to_string(&api::node(root, &id)?)?
        }
        "/api/edge" => {
            let from = q.get("from").context("missing ?from")?;
            let to = q.get("to").context("missing ?to")?;
            let kind = q.get("kind").context("missing ?kind")?;
            serde_json::to_string(&api::edge(root, &from, &to, &kind)?)?
        }
        "/api/feature" => {
            let id = q.get("id").context("missing ?id")?;
            serde_json::to_string(&api::feature(root, &id)?)?
        }
        "/api/sessions" => serde_json::to_string(&api::sessions(root)?)?,
        "/api/source" => {
            let rel = q.get("path").context("missing ?path")?;
            serde_json::to_string(&api::source(root, &rel)?)?
        }
        other => anyhow::bail!("no route `{other}`"),
    })
}

struct Query(Vec<(String, String)>);

impl Query {
    fn parse(raw: &str) -> Query {
        Query(
            raw.split('&')
                .filter(|p| !p.is_empty())
                .map(|pair| match pair.split_once('=') {
                    Some((k, v)) => (k.to_string(), percent_decode(v)),
                    None => (pair.to_string(), String::new()),
                })
                .collect(),
        )
    }

    fn get(&self, key: &str) -> Option<String> {
        self.0
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    }
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(b) => {
                        out.push(b);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}
