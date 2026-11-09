use std::{
    fs,
    io::Write,
    net::{Ipv4Addr, SocketAddrV4, TcpListener},
};

fn main() -> anyhow::Result<()> {
    env_logger::init();
    let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 3000);
    let listener = TcpListener::bind(addr)?;

    let content = fs::read_to_string("./index.html")?;

    for connection in listener.incoming() {
        match connection {
            Ok(mut stream) => {
                let headers = format!(
                    r#"HTTP/1.1 200 OK
                    Content-Type: text/html
                    Content-Length: {}
                "#,
                    content.len()
                );
                let write_result = stream.write(format!("{headers}\r\n\r\n{content}").as_bytes());
                if let Err(err) = write_result {
                    log::error!("{err}")
                }
            }
            Err(err) => {
                log::warn!("{err}");
            }
        }
    }

    Ok(())
}
