use std::{collections::HashMap, sync::Arc};

use chrono::NaiveDateTime;
use tokio::sync::mpsc::{Receiver, Sender};

use crate::{
    db::DbPool,
    quote_service::{kitco, QuoteService},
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
            let mut rx = rx;
            let pool = pool;

            let mut quote_services: HashMap<String, Box<dyn QuoteService + Send + Sync>> =
                HashMap::new();

            let kitco_svc = kitco::KitcoQuoteService::new();
            quote_services.insert(kitco_svc.service_id().to_owned(), Box::from(kitco_svc));

            while let Some(request) = rx.recv().await {
                println!("got request to sync data");
                println!("{request:#?}");
            }
        });

        Self { tx }
    }

    pub async fn sync_symbol(&self, symbol: String, start: NaiveDateTime, end: NaiveDateTime) {
        self.tx.send(QuoteSyncRequest { symbol, start, end }).await;
    }
}
