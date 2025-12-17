-- Your SQL goes here
CREATE TABLE relayer_status (
  relayer              TEXT PRIMARY KEY,
  last_success_version BIGINT NOT NULL,
  updated_at           TIMESTAMPTZ NOT NULL DEFAULT now()
);