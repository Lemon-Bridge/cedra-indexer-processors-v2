CREATE TABLE bridge_events (
    transaction_version       BIGINT NOT NULL,
    event_index               BIGINT NOT NULL,
    transaction_block_height  BIGINT NOT NULL,
    block_timestamp           TIMESTAMPTZ NOT NULL,

    -- generic event info
    sequence_number           BIGINT NOT NULL,
    creation_number           BIGINT NOT NULL,
    account_address           TEXT   NOT NULL,
    event_type                TEXT   NOT NULL,  -- full Move type: 0x...::bridge::Deposit/Withdraw
    kind                      TEXT   NOT NULL,  -- "deposit" | "withdraw"

    -- bridge-specific payload
    asset                     TEXT   NOT NULL,
    from_address              TEXT,             -- only for Deposit
    to_address                TEXT,             -- only for Withdraw
    remote_recipient          TEXT,             -- ETH address hex, only for Deposit
    amount                    NUMERIC(39,0) NOT NULL,
    nonce                     NUMERIC(39,0) NOT NULL,

    inserted_at               TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (transaction_version, event_index)
);

CREATE INDEX bridge_events_by_from ON bridge_events (from_address);
CREATE INDEX bridge_events_by_to ON bridge_events (to_address);
CREATE INDEX bridge_events_by_asset ON bridge_events (asset);
CREATE INDEX bridge_events_by_nonce ON bridge_events (nonce);