//! The worker binary. `zkvm_tee_worker::Worker` starts it once per execution.
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    zkvm_tee_risc0_exec::worker::run(&args)
}
