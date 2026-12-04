use super::governance_contract::governance_contract::genesis_governance_contract;
use super::governance_contract::governance_contract::GENESIS_GOVERNANCE_CONTRACT_ID;
use super::lp_contract::lp_contract::genesis_lp_contract;
use super::lp_contract::lp_contract::GENESIS_LP_CONTRACT_ID;
use crate::executive::executable::executable::Executable;

/// Returns the genesis contracts (hardcoded contract id, executable) that come by default with the registry, in registry index order.
pub fn genesis_contracts() -> Vec<([u8; 32], Executable)> {
    vec![
        (
            GENESIS_GOVERNANCE_CONTRACT_ID,
            genesis_governance_contract(),
        ),
        (GENESIS_LP_CONTRACT_ID, genesis_lp_contract()),
    ]
}

/// Returns the contract ids of the genesis contracts, in registry index order.
///
/// NOTE: Used by the inscriptive managers that hold per-contract data (coin, state, privileges).
pub fn genesis_contract_ids() -> Vec<[u8; 32]> {
    vec![GENESIS_GOVERNANCE_CONTRACT_ID, GENESIS_LP_CONTRACT_ID]
}
