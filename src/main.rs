use std::io::{self, Read};

use clap::Parser;

use rustchef::cli::{Cli, Commands};
use rustchef::error::RustchefError;
use rustchef::operations;

fn main() {
    let cli = Cli::parse();

    if let Err(err) = run(cli) {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), RustchefError> {
    let input = read_input(&cli)?;

    let output = match &cli.command {
        Commands::Base64(args) => operations::encoding::base64(args, &input),
        Commands::Hex(args) => operations::encoding::hex(args, &input),
        Commands::Url(args) => operations::encoding::url(args, &input),
        Commands::Rot13 => operations::encoding::rot13(&input),

        Commands::Hash(args) => operations::hashing::hash(args, &input),

        Commands::Xor(args) => operations::crypto::xor(args, &input),
        Commands::Caesar(args) => operations::crypto::caesar(args, &input),

        Commands::ExtractIp => operations::extraction::ips(&input),
        Commands::ExtractEmail => operations::extraction::emails(&input),
        Commands::ExtractUrl => operations::extraction::urls(&input),
        Commands::Regex(args) => operations::extraction::regex(args, &input),

        Commands::Stats => operations::analysis::stats(&input),
        Commands::Entropy => operations::analysis::entropy(&input),
        Commands::Frequency => operations::analysis::frequency(&input),
        Commands::Detect => operations::analysis::detect(&input),
    }?;

    if !output.is_empty() {
        println!("{output}");
    }
    Ok(())
}

/// Resolves input data with precedence: positional arg > --file > stdin.
fn read_input(cli: &Cli) -> Result<Vec<u8>, RustchefError> {
    if let Some(input) = &cli.input {
        return Ok(input.clone().into_bytes());
    }

    if let Some(path) = &cli.file {
        return Ok(std::fs::read(path)?);
    }

    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf)?;
    if buf.is_empty() {
        return Err(RustchefError::NoInput);
    }
    Ok(buf)
}
