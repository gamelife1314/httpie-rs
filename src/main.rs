mod auth;
mod cli;
mod config;
mod download;
mod request;
mod response;
mod session;
mod utils;

use crate::cli::Cli;
use crate::download::Downloader;
use crate::request::HttpieRequestBuilder;
use crate::response::{print_separator, ResponsePrinter};
use crate::utils::{print_error, should_use_color};
use clap::Parser;
use std::time::Instant;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Parse command line arguments
    let cli = Cli::parse();

    // Determine if we should use colors
    let use_color = should_use_color(cli.no_color);

    // Ensure config directories exist
    if let Err(e) = config::Config::ensure_dirs() {
        print_error(&format!("Failed to create config directories: {}", e));
    }

    // Build the request
    let mut builder = match HttpieRequestBuilder::from_cli(&cli) {
        Ok(b) => b,
        Err(e) => {
            print_error(&format!("Failed to build request: {}", e));
            std::process::exit(1);
        }
    };

    // Build the HTTP client
    if let Err(e) = builder.build_client() {
        print_error(&format!("Failed to build HTTP client: {}", e));
        std::process::exit(1);
    }

    // Print request if requested
    if cli.should_print_request() {
        let request = builder.build().await?.build()?;
        let printer = ResponsePrinter::new(false, false, use_color);
        printer.print_request(&request);
        print_separator();
    }

    // Record start time
    let start = Instant::now();

    // Execute the request
    let request = builder.build().await?;
    let response = match request.send().await {
        Ok(r) => r,
        Err(e) => {
            print_error(&format!("Request failed: {}", e));
            std::process::exit(1);
        }
    };

    // Record elapsed time
    let elapsed = start.elapsed();

    // Handle download mode
    if cli.download {
        let downloader = Downloader::new(cli.output, cli.continue_download, cli.show_progress);
        match downloader.download(response).await {
            Ok(path) => {
                println!("Downloaded to: {}", path.display());
                println!("Time: {}", utils::format_duration(elapsed));
            }
            Err(e) => {
                print_error(&format!("Download failed: {}", e));
                std::process::exit(1);
            }
        }
        return Ok(());
    }

    // Print response
    let printer = ResponsePrinter::new(cli.should_print_response(), cli.should_print_response(), use_color);
    printer.print_response(response).await?;

    // Print timing info in verbose mode
    if cli.verbose {
        println!();
        println!("Time: {}", utils::format_duration(elapsed));
    }

    // Save session if needed
    if let Some(session) = builder.session() {
        if let Err(e) = session.save() {
            print_error(&format!("Failed to save session: {}", e));
        }
    }

    Ok(())
}