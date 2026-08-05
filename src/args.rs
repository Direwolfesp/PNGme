use std::path::PathBuf;

use clap::{self, Args, Parser, Subcommand};

const ABOUT: &str = "PNGme: a small program to hack around with png files.";

/// PNGme
#[derive(Parser)]
#[command(version, about = ABOUT)]
pub struct PngArgs {
    /// Action to perform
    #[command(subcommand)]
    pub action: PngCommand,
}

#[derive(Subcommand)]
pub enum PngCommand {
    /// Encodes a message in a png file
    #[clap(visible_alias = "e")]
    Encode(EncodeArgs),

    /// Decodes a message from a png file
    #[clap(visible_alias = "d")]
    Decode(DecodeArgs),

    /// Removes the selected chunks from a png image
    #[clap(visible_alias = "r")]
    Remove(RemoveArgs),

    /// Prints a png image
    #[clap(visible_alias = "p")]
    Print(PrintArgs),
}

#[derive(Args)]
pub struct EncodeArgs {
    /// File path of the png image
    pub file: PathBuf,
    /// Chunk type
    pub chunk_type: String,
    /// Message to encode
    pub message: String,
    /// Output file (optional)
    pub output: Option<PathBuf>,
}

#[derive(Args)]
pub struct DecodeArgs {
    /// File path
    pub file: PathBuf,
    /// Chunk type
    pub chunk_type: String,
}

#[derive(Args)]
pub struct RemoveArgs {
    /// File path
    pub file: PathBuf,
    /// Chunk type
    pub chunk_type: String,
}

#[derive(Args)]
pub struct PrintArgs {
    /// File path of the image
    pub file: PathBuf,
}
