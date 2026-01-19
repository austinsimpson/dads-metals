PRAGMA foreign_keys = ON;

CREATE TABLE metal (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    symbol TEXT NOT NULL UNIQUE
);

CREATE TABLE pool (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    notes TEXT
);

CREATE TABLE asset (
    id TEXT PRIMARY KEY,
    metal_id TEXT NOT NULL REFERENCES metal(id) ON DELETE RESTRICT,
    name TEXT,
    form TEXT NOT NULL CHECK (form IN ('coin', 'bar', 'round', 'ingot', 'jewelry', 'raw', 'other')),
    purity REAL NOT NULL CHECK (purity >= 0 AND purity <= 1),
    weight REAL NOT NULL CHECK (weight > 0),
    weight_unit TEXT NOT NULL CHECK (weight_unit IN ('ounce', 'troy_ounce', 'gram', 'pennyweight')),
    notes TEXT
);

CREATE INDEX asset_metal_id_idx ON asset(metal_id);

CREATE TABLE metal_asset_transaction (
    id TEXT PRIMARY KEY,
    asset_id TEXT NOT NULL REFERENCES asset(id) ON DELETE CASCADE,
    pool_id TEXT NOT NULL REFERENCES pool(id) ON DELETE CASCADE,
    transaction_type TEXT NOT NULL CHECK (transaction_type IN ('buy', 'sell')),
    date TEXT NOT NULL,
    unit_price INTEGER NOT NULL CHECK (unit_price >= 0),
    quantity REAL NOT NULL CHECK (quantity >= 0)
);

CREATE INDEX metal_asset_transaction_asset_id_idx
    ON metal_asset_transaction(asset_id);
CREATE INDEX metal_asset_transaction_pool_id_idx
    ON metal_asset_transaction(pool_id);
CREATE INDEX metal_asset_transaction_date_idx
    ON metal_asset_transaction(date);

CREATE TABLE quote_service (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);

CREATE TABLE metal_quote (
    id TEXT PRIMARY KEY,
    metal_id TEXT NOT NULL REFERENCES metal(id) ON DELETE RESTRICT,
    service_id TEXT NOT NULL REFERENCES quote_service(id) ON DELETE CASCADE,
    price INTEGER NOT NULL CHECK (price >= 0),
    date TEXT NOT NULL
);

CREATE INDEX metal_quote_metal_id_idx
    ON metal_quote(metal_id);
CREATE INDEX metal_quote_service_id_idx
    ON metal_quote(service_id);
CREATE INDEX metal_quote_date_idx
    ON metal_quote(date);

INSERT INTO metal(id, name, symbol) VALUES ('817a5f3a-1a2d-41e9-9637-00c19a0fe2b0', 'Gold', 'AU');
INSERT INTO metal(id, name, symbol) VALUES ('419b1554-9872-4a47-b7f1-30f25a0b6c76', 'Silver', 'AG');

INSERT INTO quote_service(id, name) VALUES ('kitco', 'Kitco');

INSERT INTO pool(id, name) VALUES ('90b829c0-c075-47c9-b1ae-dded3fc6dd15', 'Austin''s Test Pool');

INSERT INTO asset(id, metal_id, name, form, purity, weight, weight_unit) VALUES ('bb23b023-967a-4895-a98b-eb7b59a04cc5', '817a5f3a-1a2d-41e9-9637-00c19a0fe2b0', 'Gold Eagle', 'coin', 1.0, 1, 'ounce');

INSERT INTO metal_asset_transaction(id, asset_id, pool_id, transaction_type, date, unit_price, quantity)
VALUES (
  'da050ed3-28c2-42ea-b36a-52ca8e3f5856', 
  'bb23b023-967a-4895-a98b-eb7b59a04cc5',
  '90b829c0-c075-47c9-b1ae-dded3fc6dd15',
  'buy',
  '2026-01-01T00:00:00.0',
  1500,
  10.0
);
