//! One Testnet4 window, including items created before network selection existed.
use mr_codec::api::Network as CodecNetwork;
use refugium_node::node::Network;
use refugium_view::balance::amount;
use refugium_view::create::CreateModel;
use refugium_view::restore::scan_record::{ConfigEnv, ConfigOs, config_dir};
use refugium_view::restore::{RestoreModel, session_network};
use refugium_view::saveload::format::KIND_NETWORK;

#[test]
fn testnet4_window_keeps_wallet_work_on_its_own_chain() {
    let network = Network::testnet4();
    assert!(network.bind_session());
    assert!(!Network::signet().bind_session());
    assert_eq!(session_network(), CodecNetwork::Testnet);
    assert_eq!(network.default_port(), 48332);
    assert_eq!(amount::sbtc(1), "0.00000001 tBTC");
    let env = ConfigEnv {
        xdg_config_home: Some("/app".into()),
        ..Default::default()
    };
    assert_eq!(
        config_dir(ConfigOs::Unix, &env).unwrap(),
        std::path::Path::new("/app/refugium/testnet4")
    );

    let mut create = CreateModel::new();
    let draft = create.to_draft();
    assert!(create.from_draft(&draft));
    let mut data: serde_json::Value = serde_json::from_slice(&draft).unwrap();
    assert_eq!(data["network"], "testnet4");
    data["network"] = "signet".into();
    assert!(!create.from_draft(&serde_json::to_vec(&data).unwrap()));

    let mut restore = RestoreModel::new();
    let mut records = restore.to_draft();
    assert!(restore.from_draft(&records));
    let marker = records
        .iter()
        .find(|r| r.kind == KIND_NETWORK)
        .unwrap()
        .clone();
    assert_eq!(marker.data, b"testnet4");
    records.push(marker);
    assert!(!restore.from_draft(&records));
    records.retain(|r| r.kind != KIND_NETWORK);
    assert!(!restore.from_draft(&records));
    assert!(!restore.from_setup(&records));
}
