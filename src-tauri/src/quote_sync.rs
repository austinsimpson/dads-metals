use chrono::NaiveDateTime;
use tokio::sync::mpsc::{Receiver, Sender};

use crate::db::DbPool;

#[derive(Clone, Debug)]
pub struct QuoteSyncRequest {
    symbol: String,
    start: NaiveDateTime,
    end: NaiveDateTime,
}

pub struct QuoteSync {
    tx: Sender<QuoteSyncRequest>,
    pool: DbPool,
}

impl QuoteSync {
    pub fn spawn(pool: DbPool) -> Self {
        let (tx, rx) = tokio::sync::mpsc::channel(1024);

        tokio::spawn(async move {
            let mut rx = rx;
            while let Some(request) = rx.recv().await {
                println!("got request to sync data");
                println!("{request:#?}");
            }
        });

        Self { tx, pool }
    }
}
