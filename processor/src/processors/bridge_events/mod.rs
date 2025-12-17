// processor/src/processors/bridge_events/mod.rs

pub mod bridge_events_extractor;
pub mod bridge_events_processor;
pub mod bridge_events_storer;
pub mod bridge_events_model;

pub use bridge_events_extractor::BridgeEventsExtractor;
pub use bridge_events_storer::BridgeEventsStorer;

use crate::{
    processors::bridge_events::bridge_events_model::BridgeEvent,
    utils::counters::PROCESSOR_UNKNOWN_TYPE_COUNT,
};
use cedra_indexer_processor_sdk::{
    cedra_indexer_transaction_stream::utils::time::parse_timestamp,
    cedra_protos::transaction::v1::{transaction::TxnData, Event as EventPB, Transaction},
    utils::convert::standardize_address,
};
use serde::Deserialize;
use tracing::warn;
use bigdecimal::BigDecimal;

/// Move struct layout (as indexer JSON usually serializes it)
#[derive(Debug, Deserialize)]
struct DepositEventData {
    asset: String,
    from: String,
    remote_recipient: String,
    amount: String,
    nonce: String,
}

#[derive(Debug, Deserialize)]
struct WithdrawEventData {
    asset: String,
    to: String,
    amount: String,
    nonce: String,
}

/// Filter + parse only bridge::bridge Deposit/Withdraw events
pub fn parse_bridge_events(txn: &Transaction, processor_name: &str) -> Vec<BridgeEvent> {
    let txn_version = txn.version as i64;
    let block_height = txn.block_height as i64;
    let block_timestamp =
        parse_timestamp(txn.timestamp.as_ref().unwrap(), txn_version).naive_utc();

    let txn_data = match txn.txn_data.as_ref() {
        Some(data) => data,
        None => {
            warn!(
                transaction_version = txn_version,
                "Transaction data doesn't exist"
            );
            PROCESSOR_UNKNOWN_TYPE_COUNT
                .with_label_values(&[processor_name])
                .inc();
            return vec![];
        },
    };

    let default = vec![];
    let raw_events = match txn_data {
        TxnData::BlockMetadata(tx_inner) => &tx_inner.events,
        TxnData::Genesis(tx_inner) => &tx_inner.events,
        TxnData::User(tx_inner) => &tx_inner.events,
        TxnData::Validator(tx_inner) => &tx_inner.events,
        _ => &default,
    };

    raw_events
        .iter()
        .enumerate()
        .filter_map(|(index, event)| map_bridge_event(event, index as i64, txn_version, block_height, block_timestamp))
        .collect()
}

fn map_bridge_event(
    event: &EventPB,
    event_index: i64,
    txn_version: i64,
    block_height: i64,
    block_timestamp: chrono::NaiveDateTime,
) -> Option<BridgeEvent> {
    let event_type = event.type_str.as_str();

    // You can tighten this to full type if you know @bridge address:
    // e.g. const DEPOSIT_TYPE: &str = "0xBRIDGE...::bridge::Deposit";
    if event_type.ends_with("::bridge::Deposit") {
        parse_deposit_event(event, event_index, txn_version, block_height, block_timestamp)
    } else if event_type.ends_with("::bridge::Withdraw") {
        parse_withdraw_event(event, event_index, txn_version, block_height, block_timestamp)
    } else {
        None
    }
}

fn parse_deposit_event(
    event: &EventPB,
    event_index: i64,
    txn_version: i64,
    block_height: i64,
    block_timestamp: chrono::NaiveDateTime,
) -> Option<BridgeEvent> {
    let key = event.key.as_ref()?;
    let account_address = standardize_address(key.account_address.as_str());

    let payload: DepositEventData = match serde_json::from_str(&event.data) {
        Ok(d) => d,
        Err(e) => {
            warn!(
                "Failed to parse Deposit event data at tx={} index={}: {:?}",
                txn_version, event_index, e
            );
            return None;
        }
    };

    let amount = payload.amount.parse::<i64>().unwrap_or(0);
    let nonce = payload.nonce.parse::<i64>().unwrap_or(0);

    Some(BridgeEvent {
        transaction_version: txn_version,
        transaction_block_height: block_height,
        block_timestamp,
        event_index,

        sequence_number: event.sequence_number as i64,
        creation_number: key.creation_number as i64,
        account_address,
        event_type: event.type_str.clone(),
        kind: "deposit".to_string(),

        asset: payload.asset,
        from_address: Some(payload.from),
        to_address: None,
        remote_recipient: Some(payload.remote_recipient),
        amount: BigDecimal::from(amount),
        nonce: BigDecimal::from(nonce),
    })
}

fn parse_withdraw_event(
    event: &EventPB,
    event_index: i64,
    txn_version: i64,
    block_height: i64,
    block_timestamp: chrono::NaiveDateTime,
) -> Option<BridgeEvent> {
    let key = event.key.as_ref()?;
    let account_address = standardize_address(key.account_address.as_str());

    let payload: WithdrawEventData = match serde_json::from_str(&event.data) {
        Ok(d) => d,
        Err(e) => {
            warn!(
                "Failed to parse Withdraw event data at tx={} index={}: {:?}",
                txn_version, event_index, e
            );
            return None;
        }
    };

    let amount = payload.amount.parse::<i64>().unwrap_or(0);
    let nonce = payload.nonce.parse::<i64>().unwrap_or(0);

    Some(BridgeEvent {
        transaction_version: txn_version,
        transaction_block_height: block_height,
        block_timestamp,
        event_index,

        sequence_number: event.sequence_number as i64,
        creation_number: key.creation_number as i64,
        account_address,
        event_type: event.type_str.clone(),
        kind: "withdraw".to_string(),

        asset: payload.asset,
        from_address: None,
        to_address: Some(payload.to),
        remote_recipient: None,
        amount: BigDecimal::from(amount),
        nonce: BigDecimal::from(nonce),
    })
}