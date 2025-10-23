use clap::Parser;
use log::{debug, error, info, warn};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use unity_gmde::metadata_parser::parse_global_metadata_size;
use unity_gmde::search::search_pattern_in_file;

#[derive(Parser)]
#[command(name = "unity-gmde")]
#[command(about = "global-metadata.dat extractor")]
struct Args {
    /// Path to the binary file to search
    #[arg(value_name = "FILE")]
    filepath: PathBuf,

    /// Dry run mode - show what would be extracted without writing files
    #[arg(short, long)]
    dry_run: bool,

    /// Maximum size threshold in bytes for warnings
    #[arg(long, default_value = "104857600")] // 100MB default
    max_size: usize,

    /// Chunk size for file reading (in MB)
    #[arg(long, default_value = "32")]
    chunk_size: usize,

    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Initialize logger based on verbose flag
    if args.verbose {
        env_logger::Builder::from_default_env()
            .filter_level(log::LevelFilter::Debug)
            .init();
    } else {
        env_logger::Builder::from_default_env()
            .filter_level(log::LevelFilter::Info)
            .init();
    }

    if !args.filepath.exists() {
        error!("Error: File '{}' does not exist", args.filepath.display());
        std::process::exit(1);
    }

    info!(
        "Searching for global-metadata.dat signatures in '{}'...",
        args.filepath.display()
    );

    // Search for the magic bytes AF 1B B1 FA
    let magic_bytes = &[0xAF, 0x1B, 0xB1, 0xFA];
    let chunk_size = args.chunk_size * 1024 * 1024; // Convert MB to bytes

    let positions = search_pattern_in_file(&args.filepath, magic_bytes, chunk_size)?;

    if positions.is_empty() {
        info!("No global-metadata.dat signatures found.");
        return Ok(());
    }

    info!(
        "Found {} potential global-metadata.dat signature(s)",
        positions.len()
    );

    let mut extracted_count = 0;

    for (index, &position) in positions.iter().enumerate() {
        info!("--- Signature {} at offset 0x{position:X} ---", index + 1);

        match extract_metadata_at_position(
            &args.filepath,
            position,
            args.max_size,
            args.dry_run,
            extracted_count,
        ) {
            Ok(size) => {
                info!("Successfully processed metadata (size: {size} bytes)");
                if !args.dry_run {
                    extracted_count += 1;
                }
            }
            Err(e) => {
                error!("Failed to process metadata: {e}");
            }
        }
    }

    if args.dry_run {
        info!(
            "Dry run completed. {} signature(s) would be extracted.",
            positions.len()
        );
    } else {
        info!("Extraction completed. {extracted_count} file(s) written.",);
    }

    Ok(())
}

fn extract_metadata_at_position(
    file_path: &Path,
    position: u64,
    max_size: usize,
    dry_run: bool,
    file_index: usize,
) -> Result<usize, Box<dyn std::error::Error>> {
    let mut file = File::open(file_path)?;

    // Read a reasonable chunk starting from the position to parse metadata
    let mut buffer = vec![0u8; 4 * 1024]; // 4KB should be enough for parsing

    std::io::Seek::seek(&mut file, std::io::SeekFrom::Start(position))?;
    let bytes_read = file.read(&mut buffer)?;
    buffer.truncate(bytes_read);

    debug!("Reading {bytes_read} bytes from position 0x{position:X}");
    debug!("Magic bytes: {:02X?}", &buffer[..4.min(buffer.len())]);

    if buffer.len() >= 8 {
        let version = u32::from_le_bytes([buffer[4], buffer[5], buffer[6], buffer[7]]);
        debug!("Version: {version}");
    }

    let metadata_size = parse_global_metadata_size(&buffer)?;
    debug!("Parsed metadata size: {metadata_size} bytes");

    if metadata_size as u64 + position > file.metadata()?.len() {
        return Err(format!(
            "Metadata size ({metadata_size} bytes) at position 0x{position:X} exceeds file bounds",
        )
        .into());
    }

    if metadata_size > max_size {
        warn!("Detected size ({metadata_size} bytes) exceeds threshold ({max_size} bytes)");
    }

    if dry_run {
        info!(
            "Would extract {metadata_size} bytes to {}",
            get_output_filename(file_index)
        );
        return Ok(metadata_size);
    }

    // Extract the actual metadata
    debug!("Extracting {metadata_size} bytes starting from position 0x{position:X}");
    let mut metadata_buffer = vec![0u8; metadata_size];
    std::io::Seek::seek(&mut file, std::io::SeekFrom::Start(position))?;
    file.read_exact(&mut metadata_buffer)?;

    // Write to output file
    let output_filename = get_output_filename(file_index);
    debug!("Writing to file: {output_filename}");
    let mut output_file = File::create(&output_filename)?;
    output_file.write_all(&metadata_buffer)?;

    info!("Extracted {metadata_size} bytes to '{output_filename}'");

    Ok(metadata_size)
}

fn get_output_filename(index: usize) -> String {
    if index == 0 {
        "global-metadata.dat".to_string()
    } else {
        format!("global-metadata.{index:03}.dat")
    }
}
