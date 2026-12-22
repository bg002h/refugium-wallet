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
        return Err(refugium_words::variants::PUBLIC_REQUEST_IS_TOO_LARGE.into());
    }
    let request: Value = serde_json::from_slice(&input)
        .map_err(|_| refugium_words::variants::INVALID_PUBLIC_REQUEST)?;
    let a = &request["approval"];
    let network = match a["network"].as_str() {
        Some("signet") => Network::signet(),
        Some("testnet4") => Network::testnet4(),
        #[cfg(feature = "test-regtest")]
        Some("regtest") => Network::regtest(),
        _ => return Err(refugium_words::variants::UNSUPPORTED_OFFLINE_WALLET_NETWORK.into()),
    };
    if !network.bind_session() {
        return Err(refugium_words::variants::WALLET_NETWORK_MISMATCH.into());
    }
    let handback = match request.get("handback") {
        Some(Value::Null) => None,
        Some(Value::String(records)) => Some(records.as_str()),
        _ => return Err(refugium_words::variants::INVALID_PUBLIC_HANDBACK_FIELD.into()),
    };
    // An mr-sitting that knows the approval's `owner_heir` mark says so. An older one would run
    // another sitting than the approved one, so it is refused here, before any seed is made.
    if a.get("owner_heir").is_some() && request["owner_heir"] != true {
        return Err(refugium_words::variants::MR_SITTING_IS_OLDER_THAN_THE_FINALIZER.into());
    }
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
            refugium_words::variants::finalizer_worker_failed();
            std::process::exit(2);
        }
    }
}
