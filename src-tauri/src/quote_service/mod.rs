pub mod kitco;
use async_trait::async_trait;
use chrono::NaiveDateTime;

#[derive(Debug, Clone)]
pub struct Quote {
    pub date: NaiveDateTime,
    pub low: i64,
    pub high: i64,
    pub bid: i64,
    pub ask: i64,
}

#[async_trait]
pub trait QuoteService {
    fn service_id(&self) -> &'static str;
    async fn get_quote_for_date(&self, symbol: &str, date: NaiveDateTime) -> Result<Quote, String>;
}
