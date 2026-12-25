#[cfg(windows)]
mod desktop;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as desktop;
mod evidence;
#[cfg(windows)]
mod guard;
mod key;
mod scan;
mod web;
use scan::Scan;
use serde_json::{Value as V, json};
use std::io::{self, BufRead, Write};

fn run_tool(name: &str, args: &V) -> Result<V, String> {
    let shortcut = args["shortcut"].as_str().unwrap_or("");
    if shortcut.len() > 80 {
        return Err("快捷键过长".into());
    }
    match name {
        "list_shortcuts" => Ok(Scan::current().report()),
        "probe_layout" => Scan::current().layout(shortcut),
        "check_shortcut" => Scan::current().analyze(shortcut),
        "suggest_shortcuts" => {
            let r = Scan::current().analyze(shortcut)?;
            Ok(json!({"suggestions":r["suggestions"],"note":r["note"]}))
        }
        "find_conflicts" => {
            let r = Scan::current().report();
            let groups: Vec<_> = r["possibleConflicts"]
                .as_array()
                .unwrap()
                .iter()
                .map(|k| {
                    let entries: Vec<_> = r["bindings"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter(|row| &row["shortcut"] == k)
                        .collect();
                    json!({"shortcut":k,"matches":entries})
                })
                .collect();
            Ok(
                json!({"groups":groups,"warnings":r["warnings"],"skipped":r["skipped"],"note":r["note"]}),
            )
        }
        _ => Err("未知工具".into()),
    }
}
fn tools() -> V {
    let mut specs = vec![];
    for (name, desc, needs) in [
        (
            "probe_layout",
            "Probe A-Z, 0-9 and F1-F12 under a set of modifiers. Pass modifiers only in shortcut, e.g. Ctrl+Shift.",
            true,
        ),
        (
            "check_shortcut",
            "Check registration, settings, source evidence and alternatives. A running app with a matching global binding is a lead, never proof of ownership.",
            true,
        ),
        (
            "suggest_shortcuts",
            "Suggest up to three currently registrable alternatives not listed in supported configs.",
            true,
        ),
        (
            "list_shortcuts",
            "List supported system shortcuts, editor bindings and manual records on this platform.",
            false,
        ),
        (
            "find_conflicts",
            "Group duplicate shortcuts with at least one global declaration. These are possible conflicts only.",
            false,
        ),
    ] {
        let schema = if name == "probe_layout" {
            json!({"type":"object","properties":{"shortcut":{"type":"string","maxLength":40,"description":"Modifiers only, e.g. Ctrl+Shift"}},"required":["shortcut"],"additionalProperties":false})
        } else if needs {
            json!({"type":"object","properties":{"shortcut":{"type":"string","maxLength":80,"description":"One combination, e.g. Ctrl+Shift+A"}},"required":["shortcut"],"additionalProperties":false})
        } else {
            json!({"type":"object","properties":{},"additionalProperties":false})
        };
        specs.push(json!({"name":name,"description":desc,"inputSchema":schema,"annotations":{"readOnlyHint":true,"openWorldHint":false}}))
    }
    json!({"tools":specs})
}
fn rpc(r: V) -> Option<V> {
    let id = &r["id"];
    let error = |code: i32, msg: &str| {
        Some(json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":msg}}))
    };
    if r["jsonrpc"] != "2.0" || !r["method"].is_string() {
        return error(-32600, "Invalid request");
    }
    r.get("id")?;
    let p = &r["params"];
    let result = match r["method"].as_str()? {
        "initialize" => {
            let version = p["protocolVersion"]
                .as_str()
                .filter(|v| matches!(*v, "2024-11-05" | "2025-03-26" | "2025-06-18"))
                .unwrap_or("2025-11-25");
            json!({"protocolVersion":version,"capabilities":{"tools":{"listChanged":false}},"serverInfo":{"name":"keyscope","version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        "tools/list" => tools(),
        "tools/call" => {
            let name = p["name"].as_str().unwrap_or("");
            let Some(spec) = tools()["tools"]
                .as_array()?
                .iter()
                .find(|t| t["name"] == name)
                .cloned()
            else {
                return error(-32602, "Unknown tool");
            };
            let empty = json!({});
            let args = p.get("arguments").unwrap_or(&empty);
            if !args.is_object()
                || args
                    .as_object()?
                    .keys()
                    .any(|k| spec["inputSchema"]["properties"].get(k).is_none())
                || (spec["inputSchema"]["required"].is_array() && !args["shortcut"].is_string())
            {
                return error(-32602, "Invalid arguments");
            }
            match run_tool(name, args) {
                Ok(v) => json!({"content":[{"type":"text","text":v.to_string()}],"isError":false}),
                Err(e) => json!({"content":[{"type":"text","text":e}],"isError":true}),
            }
        }
        _ => return error(-32601, "Method not found"),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
fn mcp() -> io::Result<()> {
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let result = match serde_json::from_str(&line) {
            Ok(r) => rpc(r),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
            ),
        };
        if let Some(v) = result {
            writeln!(out, "{v}")?;
            out.flush()?
        }
    }
    Ok(())
}
fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let name = match args.next().as_deref() {
        #[cfg(target_os = "macos")]
        Some(cmd) if cmd.starts_with("-psn_") => return web::serve(web::Mode::Desktop),
        None | Some("ui" | "desktop") => return web::serve(web::Mode::Desktop),
        Some("web") => return web::serve(web::Mode::Browser),
        Some("serve") => return web::serve(web::Mode::Server),
        Some("mcp") => return mcp(),
        Some("check") => "check_shortcut",
        Some("scan") => "list_shortcuts",
        Some("map") => "probe_layout",
        Some("suggest") => "suggest_shortcuts",
        Some("conflicts") => "find_conflicts",
        Some("--version") => {
            println!("KeyScope {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some(cmd) => {
            println!(
                "KeyScope | desktop | web | serve | scan | conflicts | check Ctrl+Shift+A | suggest Ctrl+Shift+A | map Ctrl+Shift | mcp"
            );
            if !matches!(cmd, "help" | "--help" | "-h") {
                std::process::exit(2)
            }
            return Ok(());
        }
    };
    match run_tool(name, &json!({"shortcut":args.next()})) {
        Ok(v) => println!("{v}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2)
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protocol() {
        let init=rpc(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}})).unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
        assert!(rpc(json!({"jsonrpc":"2.0","method":"notifications/initialized"})).is_none());
        assert_eq!(rpc(json!({"jsonrpc":"2.0","method":"tools/call","params":{"name":"check_shortcut"},"id":3})).unwrap()["error"]["code"],-32602);
    }
}
