use ark_sdk::{ArkClient, GenerateRequest};
use clap::{Parser, Subcommand};
use colored::*;
use std::io::{self, Write};
use std::time::Instant;

#[derive(Parser)]
#[command(name = "ark", about = "CLI Client for ARK Ollama Sovereign AI Engine")]
struct Cli {
    #[arg(short, long, default_value = "http://127.0.0.1:11500", env = "ARK_URL")]
    url: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run a prompt against a local or remote ARK model
    Run {
        /// Name of the model (e.g. qwen2.5-coder-32b-arkcompact-gold)
        model: String,
        /// Prompt string
        prompt: String,
        /// System prompt
        #[arg(short, long)]
        system: Option<String>,
    },
    /// List all registered models
    List,
    /// Benchmark generation throughput and TTFT
    Bench {
        #[arg(short, long, default_value = "arkcompact-qwen-gold")]
        model: String,
        #[arg(short, long, default_value_t = 100)]
        tokens: usize,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let client = ArkClient::new(&cli.url);

    match cli.command {
        Commands::List => {
            println!("{}", "=== Registered Models in ARK Engine ===".cyan().bold());
            let models = client.list_models().await?;
            if models.is_empty() {
                println!("No models found. Ensure ARK Ollama server is running.");
            } else {
                for m in models {
                    let size_gb = m.size as f64 / (1024.0 * 1024.0 * 1024.0);
                    println!(
                        "  • {:<35} {:>6.2} GB",
                        m.name.green().bold(),
                        size_gb
                    );
                }
            }
        }
        Commands::Run { model, prompt, system } => {
            println!("{}", format!(">>> Querying [{}]...", model).yellow());
            let req = GenerateRequest {
                model,
                prompt,
                system,
                stream: true,
                options: None,
            };

            let t0 = Instant::now();
            let mut first_token = true;
            let mut ttft = 0.0;

            let final_chunk = client
                .generate_stream(req, |c| {
                    if first_token && !c.response.is_empty() {
                        ttft = t0.elapsed().as_secs_f64() * 1000.0;
                        first_token = false;
                    }
                    print!("{}", c.response);
                    io::stdout().flush().unwrap();
                    true
                })
                .await?;

            println!();
            if let Some(c) = final_chunk {
                if let (Some(count), Some(dur_ns)) = (c.eval_count, c.eval_duration) {
                    let speed = (count as f64 / dur_ns as f64) * 1e9;
                    println!(
                        "\n{}",
                        format!(
                            "[Done: {} tokens | Speed: {:.1} tok/s | TTFT: {:.1} ms]",
                            count, speed, ttft
                        )
                        .cyan()
                    );
                }
            }
        }
        Commands::Bench { model, tokens: _ } => {
            println!("{}", format!("⚡ Running Latency & Throughput Benchmark on [{}]...", model).bold());
            let req = GenerateRequest {
                model: model.clone(),
                prompt: "Write an async HTTP client and server in Rust using tokio and axum with graceful shutdown.".to_string(),
                system: None,
                stream: true,
                options: None,
            };

            let t0 = Instant::now();
            let mut first_token = true;
            let mut ttft = 0.0;

            let final_chunk = client
                .generate_stream(req, |c| {
                    if first_token && !c.response.is_empty() {
                        ttft = t0.elapsed().as_secs_f64() * 1000.0;
                        first_token = false;
                    }
                    true
                })
                .await?;

            let total_time = t0.elapsed().as_secs_f64();
            if let Some(c) = final_chunk {
                let count = c.eval_count.unwrap_or(1);
                let speed = count as f64 / total_time;
                println!("{}", "--------------------------------------------------".dimmed());
                println!("  • Time to First Token (TTFT): {:.2} ms", ttft);
                println!("  • Tokens Generated:           {}", count);
                println!("  • Generation Throughput:      {:.2} tok/s", speed);
                println!("  • Total Time:                 {:.2} s", total_time);
                println!("{}", "--------------------------------------------------".dimmed());
            }
        }
    }

    Ok(())
}
