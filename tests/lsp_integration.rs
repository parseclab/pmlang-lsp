use std::io::{Read, Write};
use std::process::{Command, Stdio};

fn send_message(stdin: &mut impl Write, msg: &str) {
    let content = format!("Content-Length: {}\r\n\r\n{}", msg.len(), msg);
    stdin.write_all(content.as_bytes()).unwrap();
}

fn read_until_method(stdout: &mut impl Read, method: &str) -> serde_json::Value {
    loop {
        let response = read_message(stdout);
        let json: serde_json::Value = serde_json::from_str(&response).unwrap();
        if json["method"] == method {
            return json;
        }
        // иначе пропускаем (logMessage, telemetry и т.д.)
    }
}

fn read_message(stdout: &mut impl Read) -> String {
    // Читаем заголовок Content-Length
    let mut header = String::new();
    let mut buf = [0u8; 1];
    loop {
        stdout.read_exact(&mut buf).unwrap();
        header.push(buf[0] as char);
        if header.ends_with("\r\n\r\n") {
            break;
        }
    }

    let len: usize = header
        .lines()
        .find(|l| l.starts_with("Content-Length:"))
        .unwrap()
        .split(':')
        .nth(1)
        .unwrap()
        .trim()
        .parse()
        .unwrap();

    let mut body = vec![0u8; len];
    stdout.read_exact(&mut body).unwrap();
    String::from_utf8(body).unwrap()
}

fn start_server() -> std::process::Child {
    Command::new(env!("CARGO_BIN_EXE_pmlang-lsp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("failed to start pmlang-lsp")
}

#[test]
fn test_initialize() {
    let mut server = start_server();
    let stdin = server.stdin.as_mut().unwrap();
    let stdout = server.stdout.as_mut().unwrap();

    send_message(
        stdin,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#,
    );

    // initialize возвращает ответ с id, не method — читаем просто первое сообщение
    let response = read_message(stdout);
    let json: serde_json::Value = serde_json::from_str(&response).unwrap();

    assert_eq!(json["id"], 1);
    assert!(json["result"]["capabilities"].is_object());
    assert_eq!(json["result"]["serverInfo"]["name"], "pmlang-lsp");

    send_message(
        stdin,
        r#"{"jsonrpc":"2.0","id":2,"method":"shutdown","params":null}"#,
    );
    send_message(stdin, r#"{"jsonrpc":"2.0","method":"exit","params":null}"#);
    server.wait().unwrap();
}

#[test]
fn test_did_open_no_errors() {
    let mut server = start_server();
    let stdin = server.stdin.as_mut().unwrap();
    let stdout = server.stdout.as_mut().unwrap();

    send_message(
        stdin,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#,
    );
    read_message(stdout); // ответ на initialize

    send_message(
        stdin,
        r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#,
    );

    send_message(
        stdin,
        r#"{
        "jsonrpc":"2.0",
        "method":"textDocument/didOpen",
        "params":{
            "textDocument":{
                "uri":"file:///test.pml",
                "languageId":"pml",
                "version":1,
                "text":"f(x) = sin(x)"
            }
        }
    }"#,
    );

    // используем read_until_method чтобы пропустить logMessage
    let json = read_until_method(stdout, "textDocument/publishDiagnostics");

    assert_eq!(json["params"]["diagnostics"], serde_json::json!([]));
    assert_eq!(json["params"]["uri"], "file:///test.pml");

    send_message(
        stdin,
        r#"{"jsonrpc":"2.0","id":2,"method":"shutdown","params":null}"#,
    );
    send_message(stdin, r#"{"jsonrpc":"2.0","method":"exit","params":null}"#);
    server.wait().unwrap();
}
