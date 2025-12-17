-- Then drop bridge events
DROP TABLE IF EXISTS bridge_events;
DROP INDEX IF EXISTS bridge_events_by_from;
DROP INDEX IF EXISTS bridge_events_by_to;
DROP INDEX IF EXISTS bridge_events_by_asset;
DROP INDEX IF EXISTS bridge_events_by_nonce;