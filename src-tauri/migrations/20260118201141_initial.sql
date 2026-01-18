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
    pool_id TEXT NOT NULL REFERENCES pool(id) ON DELETE CASCADE,
    metal_id TEXT NOT NULL REFERENCES metal(id) ON DELETE RESTRICT,
    name TEXT,
    form TEXT NOT NULL CHECK (form IN ('coin', 'bar', 'round', 'ingot', 'jewelry', 'raw', 'other')),
    purity REAL NOT NULL CHECK (purity >= 0 AND purity <= 1),
    weight REAL NOT NULL CHECK (weight > 0),
    weight_unit TEXT NOT NULL CHECK (weight_unit IN ('ounce', 'troy_ounce', 'gram', 'pennyweight')),
    purchase_date TEXT NOT NULL,
    purchase_price_cents INTEGER NOT NULL CHECK (purchase_price_cents >= 0),
    notes TEXT
);

CREATE INDEX asset_pool_id_idx ON asset(pool_id);
CREATE INDEX asset_metal_id_idx ON asset(metal_id);
CREATE INDEX asset_purchase_date_idx ON asset(purchase_date);

INSERT INTO metal(id, name, symbol) VALUES ('817a5f3a-1a2d-41e9-9637-00c19a0fe2b0', 'Gold', 'AU');
INSERT INTO metal(id, name, symbol) VALUES ('419b1554-9872-4a47-b7f1-30f25a0b6c76', 'Silver', 'AG');
