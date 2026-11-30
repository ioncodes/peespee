use std::path::PathBuf;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use psp_core::format::Executable;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

fn main() {
    match Args::parse().command {
        Command::Info { path } => {
            let buffer = Arc::new(std::fs::read(&path).expect("Failed to read file"));
            let prx = Executable::parse(&buffer).executable();

            println!("Module: {}", prx.name);
            println!("Imports:");
            for import in &prx.imports {
                println!("  {} {} syscalls", import.library, import.functions.len());
            }
        }
        Command::List { path } => {
            let buffer = Arc::new(std::fs::read(&path).expect("Failed to read file"));
            let exe = Executable::parse(&buffer);

            let Executable::Iso(iso) = &exe else {
                panic!("Not an ISO file");
            };

            for file in iso.files() {
                println!("{:>10} {}", file.data.as_ref().len(), file.path);
            }
        }
        Command::Unpack { path, output } => {
            let buffer = Arc::new(std::fs::read(&path).expect("Failed to read file"));
            let exe = Executable::parse(&buffer);

            let Executable::Iso(iso) = &exe else {
                panic!("Not an ISO file");
            };

            for file in iso.files() {
                let output_path = output.join(&file.path);
                if let Some(parent) = output_path.parent() {
                    std::fs::create_dir_all(parent).expect("Failed to create output directory");
                }
                std::fs::write(&output_path, file.data.as_ref()).expect("Failed to write file");
            }
        }
    }
}

#[derive(Subcommand)]
enum Command {
    Info { path: PathBuf },
    List { path: PathBuf },
    Unpack { path: PathBuf, output: PathBuf },
}
