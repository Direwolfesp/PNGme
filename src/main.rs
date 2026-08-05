use clap::Parser;

mod args;
mod chunk;
mod chunk_type;
mod commands;
mod png;

pub type Error = Box<dyn std::error::Error>;
pub type Result<T> = std::result::Result<T, Error>;

fn main() -> Result<()> {
    let args = args::PngArgs::parse();
    match args.action {
        args::PngCommand::Encode(encode_args) => commands::encode(encode_args)?,
        args::PngCommand::Decode(decode_args) => commands::decode(decode_args)?,
        args::PngCommand::Remove(remove_args) => commands::remove(remove_args)?,
        args::PngCommand::Print(print_args) => commands::print_chunks(print_args)?,
    }
    Ok(())
}
