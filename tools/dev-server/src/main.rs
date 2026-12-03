use std::{
    env, fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::{Component, Path, PathBuf},
};

fn main() -> std::io::Result<()> {
    let mut args = env::args().skip(1);
    let root = PathBuf::from(args.next().unwrap_or_else(|| ".preview".into())).canonicalize()?;
    let port = args.next().unwrap_or_else(|| "8080".into());
    let listener = TcpListener::bind(format!("127.0.0.1:{port}"))?;
    println!("Linux Lab preview: http://localhost:{port}/linux-lab/");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => serve(stream, &root)?,
            Err(error) => eprintln!("preview connection failed: {error}"),
        }
    }
    Ok(())
}

fn serve(mut stream: TcpStream, root: &Path) -> std::io::Result<()> {
    let mut request = [0_u8; 4096];
    let count = stream.read(&mut request)?;
    let first_line = String::from_utf8_lossy(&request[..count])
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned();
    let Some(raw_path) = first_line
        .strip_prefix("GET ")
        .and_then(|line| line.split_whitespace().next())
    else {
        return respond(
            &mut stream,
            "405 Method Not Allowed",
            "text/plain",
            b"Method not allowed",
        );
    };

    let request_path = raw_path.split('?').next().unwrap_or("/");
    let relative = Path::new(request_path.trim_start_matches('/'));
    if relative
        .components()
        .any(|part| matches!(part, Component::ParentDir))
    {
        return respond(&mut stream, "403 Forbidden", "text/plain", b"Forbidden");
    }

    let mut file_path = root.join(relative);
    if file_path.is_dir() {
        file_path.push("index.html");
    }
    if !file_path.starts_with(root) || !file_path.is_file() {
        return respond(&mut stream, "404 Not Found", "text/plain", b"Not found");
    }

    let body = fs::read(&file_path)?;
    respond(&mut stream, "200 OK", content_type(&file_path), &body)
}

fn respond(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        _ => "application/octet-stream",
    }
}
