//! The `Core` trait: one method per RPC the round calls (plan lane D23, "D23
//! crates and seams"), with the HTTP client ([`crate::http::HttpCore`]) and,
//! with debug assertions, a scripted fake ([`crate::fake::ScriptedCore`]) as
//! its two implementations.

use serde_json::value::RawValue;
pub use serde_json::{Map, Value};

use crate::cookie::Cookie;

/// Every RPC the round calls (UI §4.2.1 jobs table, §12.1 step 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum Method {
    GetNetworkInfo,
    GetBlockchainInfo,
    ListWallets,
    ListWalletDir,
    LoadWallet,
    CreateWallet,
    ImportDescriptors,
    RescanBlockchain,
    GetWalletInfo,
    ListDescriptors,
    ListUnspent,
    GetTransaction,
    GetBalances,
    DeriveAddresses,
    GetReceivedByAddress,
    ValidateAddress,
    GetAddressInfo,
    WalletCreateFundedPsbt,
    DecodePsbt,
    GetBlockHash,
    GetBlockHeader,
    ListSinceBlock,
    GetDescriptorActivity,
    GetTxOut,
    GetRawTransaction,
    UtxoUpdatePsbt,
}

impl Method {
    /// The RPC's name, as Bitcoin Core spells it.
    pub fn name(self) -> &'static str {
        match self {
            Method::GetNetworkInfo => "getnetworkinfo",
            Method::GetBlockchainInfo => "getblockchaininfo",
            Method::ListWallets => "listwallets",
            Method::ListWalletDir => "listwalletdir",
            Method::LoadWallet => "loadwallet",
            Method::CreateWallet => "createwallet",
            Method::ImportDescriptors => "importdescriptors",
            Method::RescanBlockchain => "rescanblockchain",
            Method::GetWalletInfo => "getwalletinfo",
            Method::ListDescriptors => "listdescriptors",
            Method::ListUnspent => "listunspent",
            Method::GetTransaction => "gettransaction",
            Method::GetBalances => "getbalances",
            Method::DeriveAddresses => "deriveaddresses",
            Method::GetReceivedByAddress => "getreceivedbyaddress",
            Method::ValidateAddress => "validateaddress",
            Method::GetAddressInfo => "getaddressinfo",
            Method::WalletCreateFundedPsbt => "walletcreatefundedpsbt",
            Method::DecodePsbt => "decodepsbt",
            Method::GetBlockHash => "getblockhash",
            Method::GetBlockHeader => "getblockheader",
            Method::ListSinceBlock => "listsinceblock",
            Method::GetDescriptorActivity => "getdescriptoractivity",
            Method::GetTxOut => "gettxout",
            Method::GetRawTransaction => "getrawtransaction",
            Method::UtxoUpdatePsbt => "utxoupdatepsbt",
        }
    }
}

/// A call that gave no usable result, before any row of the replies table
/// (`crate::reply`) or the checks table (`crate::checks`) classifies it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The cookie file does not exist (reading it fails with `NotFound`)
    /// before a request; nothing was sent (row R12; at a Connect, check 1;
    /// reason U1).
    CookieMissing,
    /// The cookie file exists but cannot be read before a request; nothing
    /// was sent (row R12; at a Connect, check 1; reason U1a).
    CookieUnreadable(crate::cookie::CookieReadError),
    /// Before a request the cookie file held a cookie other than the latest
    /// Connect's; nothing was sent (row R13).
    CookieChanged,
    /// No HTTP reply: the connection was refused, its 10-second connect
    /// timeout passed, or it closed before a reply (check 2, row R4).
    NoReply,
    /// An HTTP reply whose body is not a JSON-RPC reply (HTTP 401, 503, …).
    Http {
        /// The HTTP status.
        status: u16,
    },
    /// A JSON-RPC reply whose `error` is not null, whatever the HTTP status
    /// (UI §4.2.1: the body is read first).
    Rpc {
        /// `error.code`.
        code: i64,
        /// `error.message`, verbatim.
        message: String,
    },
}

/// What one call gave: its `result`, as the JSON text Core sent (amounts
/// are read from that text, never through `f64`; UI §12.2), or a failure.
pub type CallResult = Result<Box<RawValue>, Failure>;

/// Bitcoin Core, as the round calls it. One value serves one job: a Connect
/// reads the cookie once ([`Core::read_cookie`], check 1) and signs every
/// request with it; any other job's value reads the cookie file again before
/// every request and sends it only when the file holds the latest Connect's
/// cookie (rows R12 and R13).
pub trait Core {
    /// Check 1 of a Connect: read the cookie file once.
    fn read_cookie(&mut self) -> Result<Cookie, Failure>;

    /// One call, on the node (`wallet` `None`) or on a loaded wallet, with
    /// positional parameters.
    fn call(&mut self, wallet: Option<&str>, method: Method, params: Vec<Value>) -> CallResult;

    /// One call with named parameters (a JSON-RPC `params` object), as
    /// `createwallet` takes them (UI §12.1 step 6 item 3).
    fn call_named(
        &mut self,
        wallet: Option<&str>,
        method: Method,
        params: Map<String, Value>,
    ) -> CallResult;

    /// Read the cookie file once more, as before a request, and send nothing
    /// (UI §12.1 item 7, after its last reply): `Err(CookieMissing)` or
    /// `Err(CookieUnreadable(..))` when it cannot be read (row R12), `Err(CookieChanged)` when it holds another
    /// cookie than the latest Connect's (row R13).
    fn check_cookie(&mut self) -> Result<(), Failure>;

    /// `getnetworkinfo` (checks 2 to 4).
    fn getnetworkinfo(&mut self) -> CallResult {
        self.call(None, Method::GetNetworkInfo, vec![])
    }
    /// `getblockchaininfo` (checks 5 to 7 and 9; the tip read of a job).
    fn getblockchaininfo(&mut self) -> CallResult {
        self.call(None, Method::GetBlockchainInfo, vec![])
    }
    /// `listwallets` (check 8; a run's first call).
    fn listwallets(&mut self) -> CallResult {
        self.call(None, Method::ListWallets, vec![])
    }
    /// `listwalletdir`.
    fn listwalletdir(&mut self) -> CallResult {
        self.call(None, Method::ListWalletDir, vec![])
    }
    /// `loadwallet`.
    fn loadwallet(&mut self, params: Vec<Value>) -> CallResult {
        self.call(None, Method::LoadWallet, params)
    }
    /// `createwallet`, with named parameters.
    fn createwallet(&mut self, params: Map<String, Value>) -> CallResult {
        self.call_named(None, Method::CreateWallet, params)
    }
    /// `importdescriptors`.
    fn importdescriptors(&mut self, wallet: &str, params: Vec<Value>) -> CallResult {
        self.call(Some(wallet), Method::ImportDescriptors, params)
    }
    /// `rescanblockchain`.
    fn rescanblockchain(&mut self, wallet: &str, params: Vec<Value>) -> CallResult {
        self.call(Some(wallet), Method::RescanBlockchain, params)
    }
    /// `getwalletinfo`.
    fn getwalletinfo(&mut self, wallet: &str) -> CallResult {
        self.call(Some(wallet), Method::GetWalletInfo, vec![])
    }
    /// `listdescriptors`.
    fn listdescriptors(&mut self, wallet: &str) -> CallResult {
        self.call(Some(wallet), Method::ListDescriptors, vec![])
    }
    /// `listunspent`.
    fn listunspent(&mut self, wallet: &str, params: Vec<Value>) -> CallResult {
        self.call(Some(wallet), Method::ListUnspent, params)
    }
    /// `gettransaction` (the Activity list's WHEN, a confirming block's `blocktime`).
    fn gettransaction(&mut self, wallet: &str, params: Vec<Value>) -> CallResult {
        self.call(Some(wallet), Method::GetTransaction, params)
    }
    /// `getbalances`.
    fn getbalances(&mut self, wallet: &str) -> CallResult {
        self.call(Some(wallet), Method::GetBalances, vec![])
    }
    /// `deriveaddresses`.
    fn deriveaddresses(&mut self, params: Vec<Value>) -> CallResult {
        self.call(None, Method::DeriveAddresses, params)
    }
    /// `getreceivedbyaddress`.
    fn getreceivedbyaddress(&mut self, wallet: &str, params: Vec<Value>) -> CallResult {
        self.call(Some(wallet), Method::GetReceivedByAddress, params)
    }
    /// `validateaddress`.
    fn validateaddress(&mut self, params: Vec<Value>) -> CallResult {
        self.call(None, Method::ValidateAddress, params)
    }
    /// `getaddressinfo`.
    fn getaddressinfo(&mut self, wallet: &str, params: Vec<Value>) -> CallResult {
        self.call(Some(wallet), Method::GetAddressInfo, params)
    }
    /// `walletcreatefundedpsbt`.
    fn walletcreatefundedpsbt(&mut self, wallet: &str, params: Vec<Value>) -> CallResult {
        self.call(Some(wallet), Method::WalletCreateFundedPsbt, params)
    }
    /// `decodepsbt`.
    fn decodepsbt(&mut self, params: Vec<Value>) -> CallResult {
        self.call(None, Method::DecodePsbt, params)
    }
    /// `getblockhash` (R2's genesis check; the birth's binary search).
    fn getblockhash(&mut self, params: Vec<Value>) -> CallResult {
        self.call(None, Method::GetBlockHash, params)
    }
    /// `getblockheader` (the birth's binary search reads `mediantime`).
    fn getblockheader(&mut self, params: Vec<Value>) -> CallResult {
        self.call(None, Method::GetBlockHeader, params)
    }
}

/// Makes the `Core` one job uses from the values it uses ("Which values a
/// job uses").
pub type CoreFactory = dyn Fn(&crate::node::NodeValues) -> Box<dyn Core + Send>;
