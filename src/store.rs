use std::sync::Arc;
use dashmap::DashMap;
use crate::models::{BebopQuote, PairConfig, PairKey};

#[derive(Clone)]
pub struct QuoteStore {
    data: Arc<DashMap<PairKey, BebopQuote>>,
}
impl QuoteStore {
    pub fn new() -> Self {
        Self { data: Arc::new(DashMap::new()) }
    }
    pub fn update(&self, config: &PairConfig,quote: BebopQuote){
        let key = PairKey {
            sell: config.sell_token.clone(),
            buy: config.buy_token.clone(),
        };
        self.data.insert(key, quote);
    }
    pub fn get(&self, sell_token: &str,buy_token: &str) -> Option<BebopQuote>{
        let key = PairKey {
            sell: sell_token.to_string(),
            buy: buy_token.to_string(),
        };
        self.data.get(&key).map(|v| v.value().clone())
    }
}