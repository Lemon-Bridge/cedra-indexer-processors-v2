// processor/src/processors/bridge_events/bridge_events_extractor.rs
use crate::processors::bridge_events::{
    bridge_events_model::PostgresBridgeEvent,
    parse_bridge_events,
};
use cedra_indexer_processor_sdk::{
    cedra_protos::transaction::v1::Transaction,
    traits::{async_step::AsyncRunType, AsyncStep, NamedStep, Processable},
    types::transaction_context::TransactionContext,
    utils::errors::ProcessorError,
};
use async_trait::async_trait;
use rayon::prelude::*;

pub struct BridgeEventsExtractor
where
    Self: Sized + Send + 'static,
{}

#[async_trait]
impl Processable for BridgeEventsExtractor {
    type Input = Vec<Transaction>;
    type Output = Vec<PostgresBridgeEvent>;
    type RunType = AsyncRunType;

    async fn process(
        &mut self,
        item: TransactionContext<Vec<Transaction>>,
    ) -> Result<Option<TransactionContext<Vec<PostgresBridgeEvent>>>, ProcessorError> {
        let bridge_events: Vec<PostgresBridgeEvent> = item
            .data
            .par_iter()
            .map(|txn| parse_bridge_events(txn, self.name().as_str()))
            .flatten()
            .map(|e| e.into())
            .collect();

        Ok(Some(TransactionContext {
            data: bridge_events,
            metadata: item.metadata,
        }))
    }
}

impl AsyncStep for BridgeEventsExtractor {}

impl NamedStep for BridgeEventsExtractor {
    fn name(&self) -> String {
        "BridgeEventsExtractor".to_string()
    }
}