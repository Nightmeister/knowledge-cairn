mod cli;
mod cli_args;
mod cli_output;
mod cli_tools;
mod config;
mod eval;
mod ingest;
mod json;
mod model;
mod store;
mod store_codec;
mod store_search;
mod store_state;
mod store_update;
mod store_verify;
mod telemetry;
mod util;

#[cfg(test)]
mod tests;

fn main() {
    if let Err(error) = cli::run(std::env::args().collect()) {
        eprintln!("cairn-index: {error}");
        std::process::exit(1);
    }
}
