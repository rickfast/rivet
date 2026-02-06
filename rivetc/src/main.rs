use clap::Parser;
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "rivetc")]
#[command(about = "Rivet compiler - compiles Rivet source to WebAssembly", long_about = None)]
struct Cli {
    /// Input Rivet source file (.rv)
    #[arg(value_name = "INPUT")]
    input: PathBuf,

    /// Output WASM file (.wasm)
    #[arg(short, long, value_name = "OUTPUT")]
    output: Option<PathBuf>,

    /// Emit WAT (text format) instead of binary
    #[arg(long)]
    emit_wat: bool,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Read input file
    let source = fs::read_to_string(&cli.input)
        .map_err(|e| anyhow::anyhow!("Failed to read input file: {}", e))?;

    // Compile
    let wasm = rivetc::compile(&source)
        .map_err(|e| anyhow::anyhow!("Compilation failed: {}", e))?;

    // Determine output path
    let output = cli.output.unwrap_or_else(|| {
        let mut path = cli.input.clone();
        path.set_extension("wasm");
        path
    });

    // Write output
    if cli.emit_wat {
        let wat = wasmprinter::print_bytes(&wasm)
            .map_err(|e| anyhow::anyhow!("Failed to convert to WAT: {}", e))?;
        fs::write(&output, wat)
            .map_err(|e| anyhow::anyhow!("Failed to write output file: {}", e))?;
    } else {
        fs::write(&output, wasm)
            .map_err(|e| anyhow::anyhow!("Failed to write output file: {}", e))?;
    }

    println!("Compiled successfully to {}", output.display());

    Ok(())
}
