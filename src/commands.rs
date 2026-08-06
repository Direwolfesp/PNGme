use std::convert::TryFrom;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use crate::Result;
use crate::args::{DecodeArgs, EncodeArgs, PrintArgs, RemoveArgs};
use crate::png::{Chunk, ChunkType, Png};

fn parse_png_from_file<P: AsRef<Path>>(file: P) -> Result<Png> {
    let mut file = File::open(file)?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf)?;
    Png::try_from(buf.as_slice())
}

/// Encodes a message into a PNG file and saves the result
///
/// # Example
/// ```sh
/// pngme encode ./dice.png ruSt "This is a secret message!"
/// ```
pub fn encode(args: EncodeArgs) -> Result<()> {
    let mut png = parse_png_from_file(&args.file)?;

    let chunk_type = ChunkType::from_str(&args.chunk_type)?;
    let message_bytes = args.message.as_bytes().iter().copied().collect();
    let chunk = Chunk::new(chunk_type, message_bytes);

    png.append_chunk(chunk);

    let new_png: Vec<u8> = png.as_bytes();

    let output_file: &PathBuf = match &args.output {
        Some(new_file) => new_file,
        None => &args.file,
    };

    let mut file = File::options()
        .write(true)
        .truncate(true)
        .create(true)
        .open(output_file)?;

    file.write_all(&new_png)?;

    println!(
        "Message '{}' encoded into image '{}'",
        args.message,
        output_file.display()
    );

    Ok(())
}

/// Searches for a message hidden in a PNG file and prints the message if one
/// is found
///
/// # Example
/// ```sh
/// pngme decode ./dice.png ruSt
/// ```
pub fn decode(args: DecodeArgs) -> Result<()> {
    let png = parse_png_from_file(&args.file)?;
    if let Some(chunk) = png.chunk_by_type(&args.chunk_type) {
        println!("Found a message: {}", chunk.data_as_string()?);
    } else {
        eprintln!(
            "Did not found any message for chunk type '{}'",
            args.chunk_type
        );
    }
    Ok(())
}

/// Removes a chunk from a PNG file and saves the result
///
/// # Example
/// ```sh
/// pngme remove ./dice.png ruSt
/// ```
pub fn remove(args: RemoveArgs) -> Result<()> {
    let mut png = parse_png_from_file(&args.file)?;
    let removed = png.remove_first_chunk(&args.chunk_type)?;

    let new_png = png.as_bytes();

    let mut file = File::options()
        .write(true)
        .truncate(true)
        .create(true)
        .open(&args.file)?;

    file.write_all(&new_png)?;

    println!("Removed: {removed}");

    Ok(())
}

/// Prints all of the chunks in a PNG file
///
/// # Example
/// ```sh
/// pngme print ./dice.png
/// ```
pub fn print_chunks(args: PrintArgs) -> Result<()> {
    let png = parse_png_from_file(&args.file)?;

    println!("Image: {}", args.file.display());

    for chunk in png.chunks() {
        println!("{}", chunk);
    }

    Ok(())
}
