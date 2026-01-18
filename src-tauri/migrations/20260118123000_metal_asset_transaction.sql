CREATE TABLE metal_asset_transaction (
    id TEXT PRIMARY KEY,
    asset_id TEXT NOT NULL REFERENCES asset(id) ON DELETE CASCADE,
    pool_id TEXT NOT NULL REFERENCES pool(id) ON DELETE CASCADE,
    transaction_type TEXT NOT NULL CHECK (transaction_type IN ('buy', 'sell')),
    transaction_date TEXT NOT NULL,
    transaction_amount INTEGER NOT NULL CHECK (transaction_amount >= 0)
);

CREATE INDEX metal_asset_transaction_asset_id_idx
    ON metal_asset_transaction(asset_id);
CREATE INDEX metal_asset_transaction_pool_id_idx
    ON metal_asset_transaction(pool_id);
CREATE INDEX metal_asset_transaction_transaction_date_idx
    ON metal_asset_transaction(transaction_date);
