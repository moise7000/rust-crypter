use clap::Parser;
use rust_packer::protection;


// *** Generation of the protected payload ***
// Todo: Get the input binary file
// Todo: Create a new encrypted (empty) binary file
// Todo: Create a new key (empty) file
// Todo: Generate a key
// Todo: Encrypt the input data
// Todo: Write the encrypted data in the first new file
// Todo: Write the key in the second new file

// *** Creation of the stub ***


/// Classical payload crypter
#[derive(Parser, Debug)]
#[command(
    name = "Rust-Crypter",
    version,
    about,
    long_about,
    before_long_help = include_str!("../asset/cat.txt"),
    verbatim_doc_comment
)]
struct Cli {
    /// Payload file to protect
    payload: String,
}

fn main() {
    let cli:Cli = Cli::parse();


    println!("Hello, world!");
}
