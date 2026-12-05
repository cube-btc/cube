use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::inscriptive::privileges_manager::elements::exemption::exemption::ExemptionSubsidyBreakdown;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryFees {
    Move {
        base_fee: u64,
        liquidity_fee: u64,
        total_fees_pre_subsidy: u64,
        total_fees_post_subsidy: u64,
        subsidy_breakdown: Option<ExemptionSubsidyBreakdown>,
    },
    Liftup {
        base_fee: u64,
        per_lifts_sum_fee: u64,
        total_fees_pre_subsidy: u64,
        total_fees_post_subsidy: u64,
        subsidy_breakdown: Option<ExemptionSubsidyBreakdown>,
    },
    Call {
        base_fee: u64,
        total_fees_pre_subsidy: u64,
        total_fees_post_subsidy: u64,
        subsidy_breakdown: ExemptionSubsidyBreakdown,
    },
    Swapout {
        base_fee: u64,
        total_fees_pre_subsidy: u64,
        total_fees_post_subsidy: u64,
        subsidy_breakdown: Option<ExemptionSubsidyBreakdown>,
    },
    Config {
        base_fee: u64,
        config_byte_fee: u64,
        total_fees_pre_subsidy: u64,
        total_fees_post_subsidy: u64,
        subsidy_breakdown: Option<ExemptionSubsidyBreakdown>,
    },
    Deploy {
        base_fee: u64,
        program_bytes_fee: u64,
        total_fees_pre_subsidy: u64,
        total_fees_post_subsidy: u64,
        subsidy_breakdown: Option<ExemptionSubsidyBreakdown>,
    },
}

impl EntryFees {
    /// Returns the entry's total fees after subsidy (or the pre-subsidy total when no subsidy applied).
    pub fn total_fees_post_subsidy(&self) -> u64 {
        match self {
            EntryFees::Move {
                total_fees_post_subsidy,
                ..
            }
            | EntryFees::Liftup {
                total_fees_post_subsidy,
                ..
            }
            | EntryFees::Call {
                total_fees_post_subsidy,
                ..
            }
            | EntryFees::Swapout {
                total_fees_post_subsidy,
                ..
            }
            | EntryFees::Config {
                total_fees_post_subsidy,
                ..
            }
            | EntryFees::Deploy {
                total_fees_post_subsidy,
                ..
            } => *total_fees_post_subsidy,
        }
    }

    pub fn json(&self) -> Value {
        let mut obj = Map::new();
        match self {
            EntryFees::Move {
                base_fee,
                liquidity_fee,
                total_fees_pre_subsidy,
                total_fees_post_subsidy,
                subsidy_breakdown,
            } => {
                obj.insert("entry_kind".to_string(), Value::String("move".to_string()));
                obj.insert("base_fee".to_string(), Value::Number((*base_fee).into()));
                obj.insert(
                    "liquidity_fee".to_string(),
                    Value::Number((*liquidity_fee).into()),
                );
                obj.insert(
                    "total_fees_pre_subsidy".to_string(),
                    Value::Number((*total_fees_pre_subsidy).into()),
                );
                obj.insert(
                    "total_fees_post_subsidy".to_string(),
                    Value::Number((*total_fees_post_subsidy).into()),
                );
                obj.insert(
                    "subsidy_breakdown".to_string(),
                    match subsidy_breakdown {
                        Some(b) => b.json(),
                        None => Value::Null,
                    },
                );
            }
            EntryFees::Liftup {
                base_fee,
                per_lifts_sum_fee,
                total_fees_pre_subsidy,
                total_fees_post_subsidy,
                subsidy_breakdown,
            } => {
                obj.insert(
                    "entry_kind".to_string(),
                    Value::String("liftup".to_string()),
                );
                obj.insert("base_fee".to_string(), Value::Number((*base_fee).into()));
                obj.insert(
                    "per_lifts_sum_fee".to_string(),
                    Value::Number((*per_lifts_sum_fee).into()),
                );
                obj.insert(
                    "total_fees_pre_subsidy".to_string(),
                    Value::Number((*total_fees_pre_subsidy).into()),
                );
                obj.insert(
                    "total_fees_post_subsidy".to_string(),
                    Value::Number((*total_fees_post_subsidy).into()),
                );
                obj.insert(
                    "subsidy_breakdown".to_string(),
                    match subsidy_breakdown {
                        Some(b) => b.json(),
                        None => Value::Null,
                    },
                );
            }
            EntryFees::Call {
                base_fee,
                total_fees_pre_subsidy,
                total_fees_post_subsidy,
                subsidy_breakdown,
            } => {
                obj.insert("entry_kind".to_string(), Value::String("call".to_string()));
                obj.insert("base_fee".to_string(), Value::Number((*base_fee).into()));
                obj.insert(
                    "total_fees_pre_subsidy".to_string(),
                    Value::Number((*total_fees_pre_subsidy).into()),
                );
                obj.insert(
                    "total_fees_post_subsidy".to_string(),
                    Value::Number((*total_fees_post_subsidy).into()),
                );
                obj.insert("subsidy_breakdown".to_string(), subsidy_breakdown.json());
            }
            EntryFees::Swapout {
                base_fee,
                total_fees_pre_subsidy,
                total_fees_post_subsidy,
                subsidy_breakdown,
            } => {
                obj.insert(
                    "entry_kind".to_string(),
                    Value::String("swapout".to_string()),
                );
                obj.insert("base_fee".to_string(), Value::Number((*base_fee).into()));
                obj.insert(
                    "total_fees_pre_subsidy".to_string(),
                    Value::Number((*total_fees_pre_subsidy).into()),
                );
                obj.insert(
                    "total_fees_post_subsidy".to_string(),
                    Value::Number((*total_fees_post_subsidy).into()),
                );
                obj.insert(
                    "subsidy_breakdown".to_string(),
                    match subsidy_breakdown {
                        Some(b) => b.json(),
                        None => Value::Null,
                    },
                );
            }
            EntryFees::Config {
                base_fee,
                config_byte_fee,
                total_fees_pre_subsidy,
                total_fees_post_subsidy,
                subsidy_breakdown,
            } => {
                obj.insert(
                    "entry_kind".to_string(),
                    Value::String("config".to_string()),
                );
                obj.insert("base_fee".to_string(), Value::Number((*base_fee).into()));
                obj.insert(
                    "config_byte_fee".to_string(),
                    Value::Number((*config_byte_fee).into()),
                );
                obj.insert(
                    "total_fees_pre_subsidy".to_string(),
                    Value::Number((*total_fees_pre_subsidy).into()),
                );
                obj.insert(
                    "total_fees_post_subsidy".to_string(),
                    Value::Number((*total_fees_post_subsidy).into()),
                );
                obj.insert(
                    "subsidy_breakdown".to_string(),
                    match subsidy_breakdown {
                        Some(b) => b.json(),
                        None => Value::Null,
                    },
                );
            }
            EntryFees::Deploy {
                base_fee,
                program_bytes_fee,
                total_fees_pre_subsidy,
                total_fees_post_subsidy,
                subsidy_breakdown,
            } => {
                obj.insert(
                    "entry_kind".to_string(),
                    Value::String("deploy".to_string()),
                );
                obj.insert("base_fee".to_string(), Value::Number((*base_fee).into()));
                obj.insert(
                    "program_bytes_fee".to_string(),
                    Value::Number((*program_bytes_fee).into()),
                );
                obj.insert(
                    "total_fees_pre_subsidy".to_string(),
                    Value::Number((*total_fees_pre_subsidy).into()),
                );
                obj.insert(
                    "total_fees_post_subsidy".to_string(),
                    Value::Number((*total_fees_post_subsidy).into()),
                );
                obj.insert(
                    "subsidy_breakdown".to_string(),
                    match subsidy_breakdown {
                        Some(b) => b.json(),
                        None => Value::Null,
                    },
                );
            }
        }

        Value::Object(obj)
    }
}
