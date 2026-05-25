use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};

use crate::config;

fn read_command(stream: &mut TcpStream) -> std::io::Result<Option<String>> {
    let mut buf = [0u8; 512];

    let n = stream.read(&mut buf)?;

    if n == 0 {
        return Ok(None);
    }

    Ok(Some(String::from_utf8_lossy(&buf[..n]).to_string()))
}

fn respond(cmd: &str, stream: &mut TcpStream) -> std::io::Result<()> {
    stream.write_all(cmd.as_bytes())?;
    Ok(())
}

pub fn run_sync_tcp_server() {
    let cfg = config::get_config();

    println!(
        "starting a synchronous TCP server on {}:{}",
        cfg.host, cfg.port
    );

    let listner = TcpListener::bind(format!("{}:{}", cfg.host, cfg.port)).expect("failed to bind");

    let mut concurrent_clients = 0;

    for connections in listner.incoming() {
        match connections {
            Ok(mut stream) => {
                concurrent_clients += 1;

                println!(
                    "client connected with address: {}, concurrent clients {}",
                    stream.peer_addr().unwrap(),
                    concurrent_clients
                );

                loop {
                    match read_command(&mut stream) {
                        Ok(Some(cmd)) => {
                            if cmd.is_empty() {
                                break;
                            }

                            println!("command {}", cmd.trim());

                            if let Err(err) = respond(&cmd, &mut stream) {
                                println!("err write: {}", err);
                                break;
                            }
                        }
                        Ok(None) => {
                            concurrent_clients -= 1;

                            println!(
                                "client disconnected {}, concurrent clients {}",
                                stream.peer_addr().unwrap(),
                                concurrent_clients
                            );

                            break;
                        }

                        Err(err) => {
                            concurrent_clients -= 1;
                            println!(
                                "client disconnected {}, concurrent clients {}",
                                stream.peer_addr().unwrap(),
                                concurrent_clients
                            );

                            println!("error {}", err);

                            break;
                        }
                    }
                }
            }
            Err(err) => {
                println!("connection failed: {}", err);
            }
        }
    }
}
