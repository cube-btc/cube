#[cfg(test)]
mod key_tests {
    use cube::inscriptive::baked::genesis_contracts::governance_contract::governance_contract::genesis_governance_contract;
    use cube::inscriptive::baked::genesis_contracts::governance_contract::governance_contract::GENESIS_GOVERNANCE_CONTRACT_ID;
    use cube::inscriptive::baked::genesis_contracts::lp_contract::lp_contract::genesis_lp_contract;
    use cube::inscriptive::baked::genesis_contracts::lp_contract::lp_contract::GENESIS_LP_CONTRACT_ID;

    #[test]
    /// Check if the genesis contract IDs match to the hardcoded values.
    fn check_genesis_contract_ids() -> Result<(), String> {
        // 1. Check if the Genesis governance contract ID matches the hardcoded value.
        let genesis_governance_contract = genesis_governance_contract();
        let genesis_governance_contract_id = genesis_governance_contract.contract_id();
        assert_eq!(
            genesis_governance_contract_id,
            GENESIS_GOVERNANCE_CONTRACT_ID
        );

        // 2. Check if the Genesis LP contract ID matches the hardcoded value.
        let genesis_lp_contract = genesis_lp_contract();
        let genesis_lp_contract_id = genesis_lp_contract.contract_id();
        assert_eq!(genesis_lp_contract_id, GENESIS_LP_CONTRACT_ID);

        // 3. Return success.
        Ok(())
    }
}
