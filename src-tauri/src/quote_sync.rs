use std::{collections::HashMap, sync::Arc, thread::current};

use chrono::{Duration, NaiveDateTime};
use tokio::sync::mpsc::{Receiver, Sender};

use crate::{
    db::{self, DbPool},
    quote_service::{self, kitco, QuoteService},
};

#[derive(Clone, Debug)]
pub struct QuoteSyncRequest {
    symbol: String,
    start: NaiveDateTime,
    end: NaiveDateTime,
}

#[derive(Clone, Debug)]
pub struct QuoteSync {
    tx: Sender<QuoteSyncRequest>,
}

impl QuoteSync {
    pub fn spawn(pool: DbPool) -> Self {
        let (tx, rx) = tokio::sync::mpsc::channel(1024);

        tauri::async_runtime::spawn(async move {
            let mut rx: Receiver<QuoteSyncRequest> = rx;
            let pool = pool;

            let mut quote_services: HashMap<String, Box<dyn QuoteService + Send + Sync>> =
                HashMap::new();

            let kitco_svc = kitco::KitcoQuoteService::new();
            quote_services.insert(kitco_svc.service_id().to_owned(), Box::from(kitco_svc));

            while let Some(request) = rx.recv().await {
                for (service_id, service) in quote_services.iter() {
                    let metal = db::metal::get_metal_by_symbol(&pool, request.symbol.as_str())
                        .await
                        .unwrap()
                        .unwrap();

                    let existing_quotes_result =
                        db::metal_quote::list_metal_quotes_by_service_and_symbol(
                            &pool,
                            service_id,
                            request.symbol.as_str(),
                        )
                        .await;

                    let mut existing_quotes = if let Ok(q) = existing_quotes_result {
                        q
                    } else {
                        continue;
                    };

                    existing_quotes.sort_by_key(|k| k.date);

                    let mut dates_to_sync = vec![];
                    let mut current_date = request.start;
                    while current_date <= request.end {
                        let search_result =
                            existing_quotes.binary_search_by_key(&current_date, |k| k.date);

                        match search_result {
                            Ok(_) => {}
                            Err(_) => dates_to_sync.push(current_date),
                        };

                        current_date += Duration::days(1);
                    }

                    println!("dates need sync for {service_id}, {dates_to_sync:#?}");

                    for date in dates_to_sync {
                        let quote = service
                            .get_quote_for_date(request.symbol.as_str(), date)
                            .await;
                        let quote = if let Ok(q) = quote {
                            q
                        } else {
                            continue;
                        };

                        let avg_price = (quote.low + quote.high) / 2;
                        db::metal_quote::create_metal_quote(
                            &pool,
                            &db::metal_quote::MetalQuote {
                                id: uuid::Uuid::new_v4().to_string(),
                                metal_id: metal.id.to_owned(),
                                service_id: service_id.to_owned(),
                                price: avg_price,
                                date,
                            },
                        )
                        .await;
                    }
                }
            }
        });

        Self { tx }
    }

    pub async fn sync_symbol(&self, symbol: String, start: NaiveDateTime, end: NaiveDateTime) {
        self.tx
            .send(QuoteSyncRequest {
                symbol,
                start: start.date().and_hms_opt(0, 0, 0).unwrap(),
                end: end.date().and_hms_opt(0, 0, 0).unwrap(),
            })
            .await
            .expect("failed to send msg to quote sync thread");
    }
}
