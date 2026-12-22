CREATE TABLE IF NOT EXISTS daemon_repositories (
    repository TEXT PRIMARY KEY
);

CREATE TABLE IF NOT EXISTS daemon_webhook_deliveries (
    delivery_id TEXT PRIMARY KEY,
    repository TEXT NOT NULL,
    action TEXT NOT NULL,
    status TEXT NOT NULL,
    error TEXT
);
