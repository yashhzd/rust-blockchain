use rust_blockchain::blockchain::Blockchain;
use std::io::{self, Write};

fn main() {
    env_logger::init();
    println!("=== Rust Blockchain ===");
    println!("Type 'help' for available commands.\n");

    let mut chain = Blockchain::new(2);

    loop {
        print!("blockchain> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Error reading input");
            continue;
        }

        let parts: Vec<&str> = input.trim().splitn(2, ' ').collect();
        let command = parts.first().map(|s| *s).unwrap_or("");
        let args = parts.get(1).map(|s| *s).unwrap_or("");

        match command {
            "mine" => {
                if args.is_empty() {
                    println!("Usage: mine <data>");
                    continue;
                }
                let block = chain.add_block(args.to_string());
                println!("Block mined successfully!");
                println!("  Index: {}", block.index);
                println!("  Hash:  {}", block.hash);
                println!("  Nonce: {}", block.nonce);
            }
            "chain" => {
                println!("\n--- Blockchain ({} blocks) ---", chain.len());
                for block in chain.blocks() {
                    println!("Block #{}", block.index);
                    println!("  Timestamp: {}", block.timestamp);
                    println!("  Data:      {}", block.data);
                    println!("  Hash:      {}", block.hash);
                    println!("  Prev Hash: {}", block.previous_hash);
                    println!("  Nonce:     {}", block.nonce);
                    println!();
                }
            }
            "validate" => {
                if chain.is_valid() {
                    println!("Blockchain is valid.");
                } else {
                    println!("Blockchain is INVALID!");
                }
            }
            "save" => {
                match chain.save_to_file("blockchain.json") {
                    Ok(_) => println!("Blockchain saved to blockchain.json"),
                    Err(e) => println!("Error saving: {}", e),
                }
            }
            "load" => {
                match Blockchain::load_from_file("blockchain.json") {
                    Ok(loaded) => {
                        chain = loaded;
                        println!("Blockchain loaded ({} blocks)", chain.len());
                    }
                    Err(e) => println!("Error loading: {}", e),
                }
            }
            "help" => {
                println!("Available commands:");
                println!("  mine <data>  - Mine a new block");
                println!("  chain        - Display the blockchain");
                println!("  validate     - Validate chain integrity");
                println!("  save         - Save chain to file");
                println!("  load         - Load chain from file");
                println!("  help         - Show this help");
                println!("  exit         - Exit");
            }
            "exit" | "quit" => {
                println!("Goodbye!");
                break;
            }
            "" => {}
            _ => println!("Unknown command: '{}'. Type 'help' for commands.", command),
        }
    }
}
