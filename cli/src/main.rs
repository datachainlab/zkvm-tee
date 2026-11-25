//! `zkvm-tee`: see the library.
use clap::Parser;

#[cfg(feature = "ethereum")]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    zkvm_tee_cli::Cli::parse().run().await
}

#[cfg(not(feature = "ethereum"))]
fn main() -> anyhow::Result<()> {
    zkvm_tee_cli::Cli::parse().run()
}
