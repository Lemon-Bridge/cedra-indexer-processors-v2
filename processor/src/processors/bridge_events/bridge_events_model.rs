#![allow(clippy::extra_unused_lifetimes)]

use crate::schema::bridge_events;
use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};
use field_count::FieldCount;

/// In-memory representation of a bridge event (from Cedra protobuf + parsed JSON).
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BridgeEvent {
    pub transaction_version: i64,
    pub event_index: i64,
    pub transaction_block_height: i64,
    pub block_timestamp: chrono::NaiveDateTime,
    pub sequence_number: i64,
    pub creation_number: i64,
    pub account_address: String,
    pub event_type: String,
    pub kind: String,
    pub asset: String,
    pub from_address: Option<String>,
    pub to_address: Option<String>,
    pub remote_recipient: Option<String>,
    pub amount: BigDecimal,
    pub nonce: BigDecimal,
}

/// DB representation mapped to Diesel `bridge_events` table.
#[derive(Clone, Debug, Deserialize, FieldCount, Identifiable, Insertable, Serialize)]
#[diesel(primary_key(transaction_version, event_index))]
#[diesel(table_name = bridge_events)]
pub struct PostgresBridgeEvent {
    pub transaction_version: i64,
    pub event_index: i64,
    pub transaction_block_height: i64,
    pub block_timestamp: chrono::NaiveDateTime,
    pub sequence_number: i64,
    pub creation_number: i64,
    pub account_address: String,
    pub event_type: String,
    pub kind: String,
    pub asset: String,
    pub from_address: Option<String>,
    pub to_address: Option<String>,
    pub remote_recipient: Option<String>,
    pub amount: BigDecimal,
    pub nonce: BigDecimal,
}

impl From<BridgeEvent> for PostgresBridgeEvent {
    fn from(e: BridgeEvent) -> Self {
        PostgresBridgeEvent {
            transaction_version: e.transaction_version,
            event_index: e.event_index,
            transaction_block_height: e.transaction_block_height,
            block_timestamp: e.block_timestamp,
            sequence_number: e.sequence_number,
            creation_number: e.creation_number,
            account_address: e.account_address,
            event_type: e.event_type,
            kind: e.kind,
            asset: e.asset,
            from_address: e.from_address,
            to_address: e.to_address,
            remote_recipient: e.remote_recipient,
            amount: e.amount,
            nonce: e.nonce,
        }
    }
}