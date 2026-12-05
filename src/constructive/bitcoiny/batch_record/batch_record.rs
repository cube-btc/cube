use crate::constructive::bitcoiny::batch_container::batch_container::BatchContainer;
use crate::constructive::entry::entry::entry::Entry;
use crate::constructive::entry::entry_fees::entry_fees::EntryFees;
use crate::constructive::txn::ext::OutpointExt;
use crate::constructive::txout_types::payload::payload::Payload;
use crate::constructive::txout_types::projector::projector::Projector;
use crate::transmutative::bls::bls_ser::{deserialize_bls_signature, serialize_bls_signature};
use bitcoin::OutPoint;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Represents an entry ID.
type EntryID = [u8; 32];

/// Represents a batch record.
#[derive(Clone, Serialize, Deserialize)]
pub struct BatchRecord {
    pub batch_height: u64,
    pub batch_txid: [u8; 32],
    pub batch_timestamp: u64,
    pub payload_version: u32,
    #[serde(
        serialize_with = "serialize_bls_signature",
        deserialize_with = "deserialize_bls_signature"
    )]
    pub aggregate_bls_signature: [u8; 96],
    pub entries: Vec<(EntryID, Entry)>,
    pub entry_fees: Vec<EntryFees>,
    pub collected_entry_ape_bits: Option<Vec<String>>,
    pub expired_projector_outpoints: Vec<OutPoint>,
    pub new_payload: Payload,
    pub new_projector: Option<Projector>,
    pub batch_container: BatchContainer,
    /// Entry-fee share credited to the LP contract (satoshis).
    pub lp_contract_fees_split: u64,
    /// Entry-fee share credited to the Governance contract (satoshis).
    pub governance_contract_fees_split: u64,
    /// Vitality-tax share credited to the LP contract (satoshis).
    pub lp_contract_vitality_tax_split: u64,
    /// Vitality-tax share credited to the Governance contract (satoshis).
    pub governance_contract_vitality_tax_split: u64,
    /// Bitcoin miner fee deducted from the Governance contract (satoshis).
    pub bitcoin_miner_fee_in_satoshis: u64,
}

impl BatchRecord {
    /// Constructs a batch record.
    pub fn new(
        batch_container: BatchContainer,
        batch_timestamp: u64,
        payload_version: u32,
        aggregate_bls_signature: [u8; 96],
        executed_entries: Vec<Entry>,
        entry_fees: Vec<EntryFees>,
        collected_entry_ape_bits: Option<Vec<String>>,
        expired_projector_outpoints: Vec<OutPoint>,
        new_payload: Payload,
        new_projector: Option<Projector>,
        lp_contract_fees_split: u64,
        governance_contract_fees_split: u64,
        lp_contract_vitality_tax_split: u64,
        governance_contract_vitality_tax_split: u64,
        bitcoin_miner_fee_in_satoshis: u64,
    ) -> Option<Self> {
        // 1 Get the batch height.
        let batch_height = batch_container.batch_height();

        // 2 Construct the entries.
        let mut entries = Vec::with_capacity(executed_entries.len());

        // 3 Push the entries to the vector.
        for (entry_index_in_batch, entry) in executed_entries.into_iter().enumerate() {
            let entry_id = entry.entry_id(batch_height, entry_index_in_batch as u32)?;
            entries.push((entry_id, entry));
        }

        // 4 Return the batch record.
        let batch_record = BatchRecord {
            batch_height,
            batch_txid: batch_container.batch_txid(),
            batch_container,
            batch_timestamp,
            payload_version,
            aggregate_bls_signature,
            entries,
            entry_fees,
            collected_entry_ape_bits,
            expired_projector_outpoints,
            new_payload,
            new_projector,
            lp_contract_fees_split,
            governance_contract_fees_split,
            lp_contract_vitality_tax_split,
            governance_contract_vitality_tax_split,
            bitcoin_miner_fee_in_satoshis,
        };

        // 5 Return the batch record.
        Some(batch_record)
    }

    /// Serializes this value with bincode.
    pub fn serialize(&self) -> Option<Vec<u8>> {
        bincode::serde::encode_to_vec(self, bincode::config::standard()).ok()
    }

    /// Deserializes a batch record from bincode bytes.
    pub fn deserialize(bytes: &[u8]) -> Option<Self> {
        bincode::serde::decode_from_slice::<Self, _>(bytes, bincode::config::standard())
            .ok()
            .map(|(batch_record, _)| batch_record)
    }

    /// Returns this batch record as a JSON object.
    pub fn json(&self) -> Value {
        let mut obj = Map::new();

        obj.insert(
            "batch_height".to_string(),
            Value::Number(self.batch_height.into()),
        );

        obj.insert(
            "timestamp".to_string(),
            Value::Number(self.batch_timestamp.into()),
        );

        obj.insert(
            "txid".to_string(),
            Value::String(self.batch_container.signed_batch_txn.txid().to_string()),
        );

        obj.insert(
            "payload_version".to_string(),
            Value::Number(self.payload_version.into()),
        );

        obj.insert(
            "aggregate_bls_signature".to_string(),
            Value::String(hex::encode(self.aggregate_bls_signature)),
        );

        obj.insert(
            "entries".to_string(),
            Value::Array(
                self.entries
                    .iter()
                    .enumerate()
                    .map(|(idx, (entry_id, entry))| {
                        let mut e = Map::new();
                        e.insert("entry_id".to_string(), Value::String(hex::encode(entry_id)));
                        e.insert("entry".to_string(), entry.json());
                        e.insert(
                            "fees".to_string(),
                            self.entry_fees
                                .get(idx)
                                .map(|fees| fees.json())
                                .unwrap_or(Value::Null),
                        );
                        e.insert(
                            "collected_ape_bits".to_string(),
                            self.collected_entry_ape_bits
                                .as_ref()
                                .and_then(|all_bits| all_bits.get(idx))
                                .map(|bits| Value::String(bits.clone()))
                                .unwrap_or(Value::Null),
                        );
                        Value::Object(e)
                    })
                    .collect(),
            ),
        );

        obj.insert(
            "expired_projector_outpoints".to_string(),
            Value::Array(
                self.expired_projector_outpoints
                    .iter()
                    .map(json_outpoint)
                    .collect(),
            ),
        );

        obj.insert("new_payload".to_string(), self.new_payload.json());

        obj.insert(
            "new_projector".to_string(),
            match self.new_projector.as_ref() {
                Some(projector) => projector.json(),
                None => Value::Null,
            },
        );

        obj.insert(
            "lp_contract_fees_split".to_string(),
            Value::Number(self.lp_contract_fees_split.into()),
        );
        obj.insert(
            "governance_contract_fees_split".to_string(),
            Value::Number(self.governance_contract_fees_split.into()),
        );
        obj.insert(
            "lp_contract_vitality_tax_split".to_string(),
            Value::Number(self.lp_contract_vitality_tax_split.into()),
        );
        obj.insert(
            "governance_contract_vitality_tax_split".to_string(),
            Value::Number(self.governance_contract_vitality_tax_split.into()),
        );
        obj.insert(
            "bitcoin_miner_fee_in_satoshis".to_string(),
            Value::Number(self.bitcoin_miner_fee_in_satoshis.into()),
        );

        Value::Object(obj)
    }
}

fn json_outpoint(outpoint: &OutPoint) -> Value {
    let mut o = Map::new();
    o.insert(
        "txid".to_string(),
        Value::String(hex::encode(outpoint.txhash())),
    );
    o.insert("vout".to_string(), Value::Number(outpoint.vout.into()));
    Value::Object(o)
}
