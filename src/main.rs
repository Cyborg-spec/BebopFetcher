use std::time::Duration;
use tokio::time;
use bebop::models::PairConfig;
use bebop::quote_fetcher::QuoteFetcher;
use bebop::store::QuoteStore;
#[tokio::main]
async fn main() {
    println!(" Запуск Bebop Quote Fetcher");
    let store = QuoteStore::new();
    let fetcher = QuoteFetcher::new(store.clone());

    let configs = vec![
        PairConfig {
            sell_token: "0xaf88d065e77c8cC2239327C5EDb3A432268e5831".to_string(), // Arbitrum USDC
            buy_token: "0x82aF49447D8a07e3bd95BD0d56f35241523fBab1".to_string(),  // Arbitrum WETH
            sell_amount: "1000000".to_string(), // 1 USDC (6 decimals)
            expiry_time_sec: 10, // Обновлять каждые 10 секунд
        },
    ];
    fetcher.start(configs).await;
    //test part
    loop {
        time::sleep(Duration::from_secs(2)).await;
        let sell_token = "0xaf88d065e77c8cC2239327C5EDb3A432268e5831";
        let buy_token = "0x82aF49447D8a07e3bd95BD0d56f35241523fBab1";
        match store.get(sell_token, buy_token) {
            Some(quote) => {
                println!("\n--- квота найдена ---");
                println!("Quote ID: {}", quote.quote_id);
                println!("Status:   {}", quote.status);
                if let Some(info) = quote.buy_tokens.get(buy_token) {
                    println!("Buy Amount: {} (Wei)", info.amount);
                    println!("Price USD:  ${:.2}", info.price_usd);
                }
                println!("Calldata (первые 50 символов): {:.50}...", quote.tx.data);
            },
            None => {
                println!("⏳ Квота для пары USDC->WETH еще не получена...");
            }
        }
    }
}