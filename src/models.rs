use serde::{Deserialize, Serialize};
use std::collections::HashMap;


#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BebopQuote {
    #[serde(rename = "type")]
    pub quote_type: String,
    pub status: String,
    pub quote_id: String,
    pub chain_id: u64,
    pub native_token: String,
    pub receiver: String,
    pub expiry: u64,
    pub settlement_address: Option<String>,
    pub approval_target: Option<String>,
    pub required_signatures: Option<Vec<serde_json::Value>>,
    pub price_impact: Option<f64>,
    pub warnings: Option<Vec<String>>,
    pub info: Option<String>,
    pub makers: Option<Vec<String>>,

    pub gas_fee: GasFee,
    pub buy_tokens: HashMap<String, TokenInfo>,
    pub sell_tokens: HashMap<String, TokenInfo>,

    pub partner_fee: Option<HashMap<String, String>>,

    pub onchain_order_type: String,
    pub to_sign: ToSign,
    pub partial_fill_offset: Option<u64>,
    pub tx: BebopTx,
}


#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenInfo {
    pub amount: String,
    pub decimals: u8,
    pub price_usd: f64,
    pub symbol: String,

    // Extra fields seen in Arbitrum response
    pub minimum_amount: Option<String>,
    pub price: Option<f64>,
    pub price_before_fee: Option<f64>,
    pub amount_before_fee: Option<String>,
    pub delta_from_expected: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GasFee {
    pub native: String,
    pub usd: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BebopTx {
    pub from: String,
    pub to: String,
    pub value: String,
    pub data: String,
    pub gas: u64,
    pub gas_price: u64,
}

// 5. Signing Data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ToSign {
    pub partner_id: Option<u64>,

    pub expiry: u64,
    pub taker_address: String,

    #[serde(alias = "maker_addresse")]
    pub maker_address: String,

    pub maker_nonce: String,
    pub taker_token: String,
    pub maker_token: String,
    pub taker_amount: String,
    pub maker_amount: String,
    pub receiver: String,
    pub packed_commands: String,
}


#[derive(Debug, Clone)]
pub struct PairConfig {
    pub sell_token: String,
    pub buy_token: String,
    pub sell_amount: String,
    pub expiry_time_sec: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PairKey {
    pub sell: String,
    pub buy: String,
}