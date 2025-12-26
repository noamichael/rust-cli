use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};

mod file_server;
mod fs_utils;

#[derive(Parser, Debug)]
#[command(
    name = "Rust CLI Tool",
    version = "1.0.0",
    author = "Michael Kucinski",
    long_about = "A simple Rust command-line tool example"
)]
struct Args {
    /// Whether to use verbose logging
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Prints metadata for all files in the given path
    StatAll {
        /// The path to search for file recursively
        #[arg(short, long, required = true)]
        path: String,
        /// The number of subfolders to traverse
        #[arg(short, long, default_value_t = 5)]
        depth: u32,
    },
    /// Starts a file server on the given host and port
    Serve {
        /// The path to search for file recursively
        #[arg(short, long, default_value_t=String::from("./"))]
        root_path: String,
        /// The host to run on
        #[arg(long, default_value_t=String::from("127.0.0.1"))]
        host: String,
        // The port to run on
        #[arg(short, long, default_value_t=8080)]
        port: u16,
    },
}

#[tokio::main]
async fn main() -> Result<(), ()> {
    let args = Args::parse();

    match args.command {
        Some(Commands::StatAll { path, depth }) => {
            fs_utils::walk_directory_tree(Path::new(&path), depth, &mut |path: &PathBuf| {
                _ = fs_utils::stat_file(path);
            })
            .expect("We should be able to walk the tree");
        }
        Some(Commands::Serve {
            root_path,
            host,
            port,
        }) => {
            match file_server::start_server(root_path, host, port).await {
                Ok(_) => println!("Started Server"),
                Err(e) => eprintln!("Error: {:#?}", e)
            }
        }
        None => {
            println!("No matching subcommand - try running with --help flag")
        }
    }

    Ok(())
}
