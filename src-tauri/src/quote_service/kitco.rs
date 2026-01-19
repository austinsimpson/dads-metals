use std::str::FromStr;

use async_trait::async_trait;
use chrono::{DateTime, NaiveDateTime};
use serde::Deserialize;
use serde_json::{json, Value};
use url::Url;

use crate::quote_service::{Quote, QuoteService};

pub struct KitcoQuoteService {
    client: reqwest::Client,
    base_url: Url,
}

const GET_METAL_QUOTE_QUERY: &str = "
fragment MetalFragment on Metal { \
  ID \
  symbol \
  currency \
  name \
  results { \
    ...MetalQuoteFragment \
  } \
} \
fragment MetalQuoteFragment on Quote { \
  ID \
  ask \
  bid \
  change \
  changePercentage \
  close \
  high \
  low \
  mid \
  open \
  originalTime \
  timestamp \
  unit \
} \
query MetalQuote($symbol: String!, $currency: String!, $timestamp: Int) { \
  GetMetalQuoteV3(symbol: $symbol, currency: $currency, timestamp: $timestamp) { \
    ...MetalFragment \
  } \
}";

impl KitcoQuoteService {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .build()
            .expect("failed to initialize reqwest::Client");

        let url = Url::from_str("https://kdb-gw.prod.kitco.com").expect("this should always work");
        Self {
            client,
            base_url: url,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct KitcoMetalQuoteResult {
    ask: f64,
    bid: f64,
    low: f64,
    high: f64,
    timestamp: i64,
}

#[derive(Debug, Clone, Deserialize)]
struct KitcoMetalQuoteResponse {
    results: Vec<KitcoMetalQuoteResult>,
}

#[async_trait]
impl QuoteService for KitcoQuoteService {
    fn service_id(&self) -> &'static str {
        "kitco"
    }

    async fn get_quote_for_date(
        &self,
        symbol: &str,
        date: chrono::NaiveDateTime,
    ) -> Result<Quote, String> {
        let timestamp = date.and_utc().timestamp();

        let variables = json!({
            "currency": "USD",
            "symbol": symbol,
            "timestamp": timestamp
        });

        let body = json!({
            "operationName": "MetalQuote",
            "query": GET_METAL_QUOTE_QUERY,
            "variables": variables
        });

        let response = self
            .client
            .post(self.base_url.clone())
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let mut raw_json_value: Value = response.json().await.map_err(|e| e.to_string())?;
        println!("{raw_json_value:#?}");

        let response = raw_json_value
            .get_mut("data")
            .expect("malformed response, could not get data.")
            .get_mut("GetMetalQuoteV3")
            .expect("malformed response, could not get GetMetalQuoteV3")
            .take();

        let mut kitco_response: KitcoMetalQuoteResponse =
            serde_json::from_value(response).map_err(|e| e.to_string())?;

        if kitco_response.results.is_empty() {
            return Err("got empty kitco response".to_owned());
        }

        let first_result = kitco_response.results.remove(0);
        Ok(Quote {
            date: DateTime::from_timestamp(first_result.timestamp, 0)
                .unwrap()
                .naive_utc(),

            ask: (first_result.ask * 100.0) as i64,
            bid: (first_result.bid * 100.0) as i64,
            low: (first_result.low * 100.0) as i64,
            high: (first_result.high * 100.0) as i64,
        })
    }
}

#[cfg(test)]
mod test {

    use chrono::{NaiveDate, NaiveDateTime, NaiveTime};

    use crate::quote_service::{kitco::KitcoQuoteService, QuoteService};

    #[tokio::test]
    async fn kitco_get_gold_quote() {
        let symbol = "AU";
        let date = NaiveDateTime::new(
            NaiveDate::from_ymd_opt(2026, 1, 1).expect("bad date"),
            NaiveTime::from_hms_opt(0, 0, 0).expect("bad time"),
        );

        let kitco = KitcoQuoteService::new();
        let quote = kitco
            .get_quote_for_date(symbol, date)
            .await
            .expect("failed to get gold quote");

        println!("{quote:#?}");
    }
}
