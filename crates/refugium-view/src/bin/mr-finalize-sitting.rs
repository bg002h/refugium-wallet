//! Public-only offline wallet construction for mr-sitting.
use refugium_node::node::Network;
use refugium_view::create::CreateModel;
use serde_json::Value;
use std::io::{Read, Write};

fn run() -> Result<(), String> {
    let mut input = Vec::new();
    std::io::stdin()
        .take(2_097_153)
        .read_to_end(&mut input)
        .map_err(|e| e.to_string())?;
    if input.len() > 2_097_152 {
        return Err("Public request is too large.".into());
    }
    let request: Value = serde_json::from_slice(&input).map_err(|_| "Invalid public request.")?;
    let a = &request["approval"];
    let network = match a["network"].as_str() {
        Some("signet") => Network::signet(),
        Some("testnet4") => Network::testnet4(),
        #[cfg(feature = "test-regtest")]
        Some("regtest") => Network::regtest(),
        _ => return Err("Unsupported offline wallet network.".into()),
    };
    if !network.bind_session() {
        return Err("Wallet network mismatch.".into());
    }
    let handback = match request.get("handback") {
        Some(Value::Null) => None,
        Some(Value::String(records)) => Some(records.as_str()),
        _ => return Err("Invalid public handback field.".into()),
    };
    let result = CreateModel::offline_request(a, handback)?;
    std::io::stdout()
        .lock()
        .write_all(result.to_string().as_bytes())
        .map_err(|e| e.to_string())
}

fn main() {
    let result = std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(run)
        .ok()
        .and_then(|h| h.join().ok());
    match result {
        Some(Ok(())) => {}
        Some(Err(e)) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
        None => {
            eprintln!("Finalizer worker failed.");
            std::process::exit(2);
        }
    }
}
