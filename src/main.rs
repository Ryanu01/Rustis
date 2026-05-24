mod config;
mod server;

use clap::Parser;
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    #[arg(long, default_value = "0.0.0.0")]
    host: String,

    #[arg(long, default_value_t = 7379)]
    port: u16,
}

fn main() {
    env_logger::init();

    let args = Args::parse();

    config::set_config(args.host, args.port);

    println!("rolling server");

    server::run_sync_tcp_server();
}

