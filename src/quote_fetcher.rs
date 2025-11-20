use reqwest::Client;
use std::time::Duration;
use crate::models::{BebopQuote, PairConfig};
use crate::store::QuoteStore;

pub struct QuoteFetcher {
    client: Client,
    store: QuoteStore,
}
impl QuoteFetcher {
    pub fn new(store:QuoteStore) -> Self {
        Self {client:Client::new(), store}
    }
    pub async fn start(&self,configs:Vec<PairConfig>){
        for config in configs {
            let client = self.client.clone();
            let store = self.store.clone();
            tokio::spawn(async move {
                Self::run_loop(client, store, config).await;
            });
        }
    }
    async fn run_loop(client:Client, store:QuoteStore, config:PairConfig){
        let mut interval = tokio::time::interval(Duration::from_secs(config.expiry_time_sec));
        loop {
            interval.tick().await;
            let quote = Self::fetch_quote(&client, &config).await;
            match quote {
                Ok(q) => store.update(&config,q),
                Err(e) => println!("Error fetching quote: {}", e)
            }
        }
    }
    async fn fetch_quote(client: &Client, config: &PairConfig) -> anyhow::Result<BebopQuote>{
        let url = "https://api.bebop.xyz/pmm/arbitrum/v3/quote";
        let params = [("sell_tokens", config.sell_token.as_str()),
            ("buy_tokens", config.buy_token.as_str()),
            ("sell_amounts", config.sell_amount.as_str()),
            ("taker_address", "0x9008D19f58AAbD9eD0D60971565AA8510560ab41"),
            ("gasless","false")];
        let response = client.get(url)
            .query(&params)
            .send()
            .await?;
        let quote: BebopQuote = response.json().await?;

        Ok(quote)
    }
}