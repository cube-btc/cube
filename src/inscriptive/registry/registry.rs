use crate::constructive::entity::account::account::account::Account;
use crate::constructive::entity::account::account::registered_account::registered_account::RegisteredAccount;
use crate::constructive::entity::contract::contract::Contract;
use crate::executive::executable::compiler::compiler::ProgramCompiler;
use crate::executive::executable::executable::Executable;
use crate::inscriptive::flame_manager::flame_config::flame_config::FMAccountFlameConfig;
use crate::inscriptive::registry::bodies::account_body::account_body::RMAccountBody;
use crate::inscriptive::registry::bodies::contract_body::contract_body::RMContractBody;
use crate::inscriptive::registry::delta::delta::RMDelta;
use crate::inscriptive::baked::genesis_contracts::genesis_contracts::genesis_contracts;
use crate::inscriptive::registry::errors::apply_changes_error::RMApplyChangesError;
use crate::inscriptive::registry::errors::construction_error::RMConstructionError;
use crate::inscriptive::registry::errors::erase_account_error::RMEraseAccountError;
use crate::inscriptive::registry::errors::erase_contract_error::RMEraseContractError;
use crate::inscriptive::registry::errors::register_account_error::RMRegisterAccountError;
use crate::inscriptive::registry::errors::register_contract_error::RMRegisterContractError;
use crate::inscriptive::registry::errors::update_account_bls_key_error::RMUpdateAccountBLSKeyError;
use crate::inscriptive::registry::errors::update_account_call_counter_and_last_activity_timestamp_error::RMUpdateAccountCallCounterAndLastActivityTimestampError;
use crate::inscriptive::registry::errors::update_account_flame_config_error::RMUpdateAccountFlameConfigError;
use crate::inscriptive::registry::errors::update_account_projector_config_error::RMUpdateAccountProjectorConfigError;
use crate::inscriptive::registry::errors::update_account_secondary_aggregation_key_error::RMUpdateAccountSecondaryAggregationKeyError;
use crate::inscriptive::registry::errors::update_contract_call_counter_and_last_activity_timestamp_error::RMUpdateContractCallCounterAndLastActivityTimestampError;
use crate::operative::run_args::chain::Chain;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Account Key.
type AccountKey = [u8; 32];

/// BLS key of an account.
type AccountBLSKey = [u8; 48];

/// Secondary aggregation key of an account (in case needed for post-quantum security).
type AccountSecondaryAggregationKey = Vec<u8>;

/// Projector config key of an account.
type AccountProjectorConfig = [u8; 32];

/// Contract ID.
type ContractId = [u8; 32];

/// Rank of an account or contract.
type Rank = u32;

/// Registry index of an account.
type RegistryIndex = u64;

/// Special db key for the registry index (0x00..).
const REGISTRY_INDEX_SPECIAL_DB_KEY: [u8; 1] = [0x00; 1];

/// Special db key for the call counter (0x01..).
const CALL_COUNTER_SPECIAL_DB_KEY: [u8; 1] = [0x01; 1];

/// Special db key for the program (0x02..).
const PROGRAM_BYTES_SPECIAL_DB_KEY: [u8; 1] = [0x02; 1];

/// Special db key for the primary BLS key (0x03..).
const BLS_KEY_SPECIAL_DB_KEY: [u8; 1] = [0x03; 1];

/// Special db key for the secondary aggregation key (0x04..).
const SECONDARY_AGGREGATION_KEY_SPECIAL_DB_KEY: [u8; 1] = [0x04; 1];

/// Special db key for last activity timestamp (0x05..).
const LAST_ACTIVITY_TIMESTAMP_SPECIAL_DB_KEY: [u8; 1] = [0x05; 1];

/// Special db key for account flame config (0x06..).
const ACCOUNT_FLAME_CONFIG_SPECIAL_DB_KEY: [u8; 1] = [0x06; 1];

/// Special db key for projector config (0x07..).
const PROJECTOR_CONFIG_SPECIAL_DB_KEY: [u8; 1] = [0x07; 1];

/// A struct for managing the registry of accounts and contracts.
#[allow(dead_code)]
pub struct Registry {
    // In-memory list of account & contract bodies.
    in_memory_accounts: HashMap<AccountKey, RMAccountBody>,
    in_memory_contracts: HashMap<ContractId, RMContractBody>,

    // In-memory list of account & contract ranks for fast access.
    in_memory_account_ranks: HashMap<Rank, AccountKey>,
    in_memory_contract_ranks: HashMap<Rank, ContractId>,

    // On-disk dbs for storing the account & contract bodies and ranks.
    on_disk_accounts: sled::Db,
    on_disk_contracts: sled::Db,

    // State differences to be applied.
    delta: RMDelta,

    // Backup of state differences in case of rollback.
    backup_of_delta: RMDelta,
}

/// Guarded 'RegistryManager'.
#[allow(non_camel_case_types)]
pub type REGISTRY = Arc<Mutex<Registry>>;

impl Registry {
    /// Constructs a fresh new registry.
    pub fn new(chain: Chain) -> Result<REGISTRY, RMConstructionError> {
        // 1 Open the accounts db.
        let accounts_db_path = format!("storage/{}/registry/accounts", chain);
        let accounts_db =
            sled::open(accounts_db_path).map_err(RMConstructionError::AccountsDBOpenError)?;

        // 2 Open the contracts db.
        let contracts_db_path = format!("storage/{}/registry/contracts", chain);
        let contracts_db =
            sled::open(contracts_db_path).map_err(RMConstructionError::ContractsDBOpenError)?;

        // 3 Initialize the in-memory lists of account & contract bodies.
        let mut in_memory_accounts = HashMap::<AccountKey, RMAccountBody>::new();
        let mut in_memory_contracts = HashMap::<ContractId, RMContractBody>::new();

        // 4 Iterate over all items in the accounts db to collect the account bodies.
        for tree_name in accounts_db.tree_names() {
            // 4.1 Convert the tree name to a account key.
            let account_key: [u8; 32] = match tree_name.as_ref().try_into() {
                Ok(account_key) => account_key,
                Err(_) => {
                    // Tree name is probably '__sled__default'. Skip it.
                    continue;
                }
            };

            // 4.2 Initialize the registry index and call counter to zero.
            let mut registry_index = 0;

            // 4.3 Initialize the call counter to zero.
            let mut call_counter = 0;

            // 4.3 Initialize the last activity timestamp to zero.
            let mut last_activity_timestamp = 0;

            // 4.3 Initialize the BLS key to an empty byte array.
            let mut bls_key: Option<AccountBLSKey> = None;

            // 4.4 Initialize the secondary aggregation key to None.
            let mut secondary_aggregation_key: Option<Vec<u8>> = None;

            // 4.5 Initialize the flame config to None.
            let mut flame_config: Option<FMAccountFlameConfig> = None;

            // 4.6 Initialize the projector config to None.
            let mut projector_config: Option<AccountProjectorConfig> = None;

            // 4.5 Open the tree associated with the account.
            let tree = accounts_db
                .open_tree(&tree_name)
                .map_err(|e| RMConstructionError::AccountsTreeOpenError(account_key, e))?;

            // 4.4 Iterate over all items in the tree.
            // NOTE: There should be only two iterations in the tree, one for the registry index and one for the call counter.
            for item in tree.iter() {
                // 4.4.1 Get the key and value.
                let (key, value) = match item {
                    Ok((k, v)) => (k, v),
                    Err(e) => {
                        return Err(RMConstructionError::AccountsTreeIterError(account_key, e));
                    }
                };

                // 4.4.2 Convert the tree key to the single db key byte.
                let key_byte: [u8; 1] = key.as_ref().try_into().map_err(|_| {
                    RMConstructionError::UnableToDeserializeAccountDbKeyByteFromTreeKey(
                        account_key,
                        key.to_vec(),
                    )
                })?;

                // 4.4.3 Match the db key byte.
                match key_byte {
                    // 0x00 key byte represents the registry index.
                    REGISTRY_INDEX_SPECIAL_DB_KEY => {
                        // Convert the value to a registry index bytes.
                        let registry_index_bytes: [u8; 8] = value.as_ref().try_into().map_err(|_| {
                        RMConstructionError::UnableToDeserializeAccountRegistryIndexBytesFromTreeValue(account_key, value.to_vec())
                    })?;

                        // Update the registry index.
                        registry_index = u64::from_le_bytes(registry_index_bytes);
                    }
                    // 0x01 key byte represents the call counter.
                    CALL_COUNTER_SPECIAL_DB_KEY => {
                        // Convert the value to a call counter bytes.
                        let call_counter_bytes: [u8; 8] = value.as_ref().try_into().map_err(|_| {
                        RMConstructionError::UnableToDeserializeAccountCallCounterBytesFromTreeValue(account_key, value.to_vec())
                    })?;

                        // Update the call counter.
                        call_counter = u64::from_le_bytes(call_counter_bytes);
                    }
                    // 0x03 key byte represents the primary BLS key.
                    BLS_KEY_SPECIAL_DB_KEY => {
                        if !value.as_ref().is_empty() {
                            // Get the primary BLS key bytes.
                            let bls_key_bytes: [u8; 48] = value.as_ref().try_into().map_err(|_| {
                                RMConstructionError::UnableToDeserializeAccountPrimaryBLSKeyBytesFromTreeValue(account_key, value.to_vec())
                            })?;

                            // Update the primary BLS key.
                            bls_key = Some(bls_key_bytes);
                        }
                    }
                    // 0x04 key byte represents the secondary aggregation key.
                    SECONDARY_AGGREGATION_KEY_SPECIAL_DB_KEY => {
                        if !value.as_ref().is_empty() {
                            // Convert the value to a secondary aggregation key bytes.
                            let secondary_aggregation_key_bytes: Vec<u8> = value.as_ref().to_vec();

                            // If the secondary aggregation key bytes are not empty, update the secondary aggregation key.
                            if !secondary_aggregation_key_bytes.is_empty() {
                                secondary_aggregation_key = Some(secondary_aggregation_key_bytes);
                            }
                        }
                    }
                    // 0x05 key byte represents the last activity timestamp.
                    LAST_ACTIVITY_TIMESTAMP_SPECIAL_DB_KEY => {
                        let last_activity_timestamp_bytes: [u8; 8] =
                            value.as_ref().try_into().map_err(|_| {
                                RMConstructionError::UnableToDeserializeAccountLastActivityTimestampBytesFromTreeValue(
                                    account_key,
                                    value.to_vec(),
                                )
                            })?;

                        last_activity_timestamp = u64::from_le_bytes(last_activity_timestamp_bytes);
                    }
                    // 0x06 key byte represents the account flame config.
                    ACCOUNT_FLAME_CONFIG_SPECIAL_DB_KEY => {
                        if !value.as_ref().is_empty() {
                            let flame_config_deserialized = FMAccountFlameConfig::from_bytes(value.as_ref())
                                .ok_or(
                                    RMConstructionError::UnableToDeserializeAccountFlameConfigBytesFromTreeValue(
                                        account_key,
                                        value.to_vec(),
                                    ),
                                )?;
                            flame_config = Some(flame_config_deserialized);
                        }
                    }
                    // 0x07 key byte represents the projector config.
                    PROJECTOR_CONFIG_SPECIAL_DB_KEY => {
                        if !value.as_ref().is_empty() {
                            let projector_config_bytes: [u8; 32] =
                                value.as_ref().try_into().map_err(|_| {
                                    RMConstructionError::UnableToDeserializeAccountProjectorConfigBytesFromTreeValue(
                                        account_key,
                                        value.to_vec(),
                                    )
                                })?;
                            projector_config = Some(projector_config_bytes);
                        }
                    }
                    // Invalid db key byte.
                    _ => {
                        return Err(RMConstructionError::InvalidAccountDbKeyByte(
                            account_key,
                            key.to_vec(),
                        ));
                    }
                }
            }

            // 4.5 Construct the account body with the collected registry index and call counter values.
            let account_body = RMAccountBody::new(
                registry_index,
                call_counter,
                last_activity_timestamp,
                bls_key,
                secondary_aggregation_key,
                projector_config,
                flame_config,
            );

            // 4.6 Insert the account body into the in-memory list of accounts.
            in_memory_accounts.insert(account_key, account_body);
        }

        // 5 Iterate over all items in the contracts db to collect the contract bodies.
        for tree_name in contracts_db.tree_names() {
            // 5.1 Convert the tree name to a contract id.
            let contract_id: [u8; 32] = match tree_name.as_ref().try_into() {
                Ok(contract_id) => contract_id,
                Err(_) => {
                    // Tree name is probably '__sled__default'. Skip it.
                    continue;
                }
            };

            // 5.2 Initialize the registry index and call counter to zero.
            let mut registry_index = 0;

            // 5.3 Initialize the call counter to zero.
            let mut call_counter = 0;

            // 5.4 Initialize the last activity timestamp to zero.
            let mut last_activity_timestamp = 0;

            // 5.5 Construct a placeholder executable.
            let mut executable = Executable::placeholder_program();

            // 5.5 Open the tree associated with the contract.
            let tree = contracts_db
                .open_tree(&tree_name)
                .map_err(|e| RMConstructionError::ContractsTreeOpenError(contract_id, e))?;

            // 5.6 Iterate over all items in the tree.
            // NOTE: There should be only two iterations in the tree, one for the registry index and one for the call counter.
            for item in tree.iter() {
                // 5.6.1 Get the key and value.
                let (key, value) = match item {
                    Ok((k, v)) => (k, v),
                    Err(e) => {
                        return Err(RMConstructionError::ContractsTreeIterError(contract_id, e));
                    }
                };

                // 5.6.2 Convert the tree key to the single db key byte.
                let key_byte: [u8; 1] = key.as_ref().try_into().map_err(|_| {
                    RMConstructionError::UnableToDeserializeContractDbKeyByteFromTreeKey(
                        contract_id,
                        key.to_vec(),
                    )
                })?;

                // 5.6.3 Match the db key byte.
                match key_byte {
                    // 0x00 key byte represents the registry index.
                    REGISTRY_INDEX_SPECIAL_DB_KEY => {
                        // Convert the value to a registry index bytes.
                        let registry_index_bytes: [u8; 8] = value.as_ref().try_into().map_err(|_| {
                            RMConstructionError::UnableToDeserializeContractRegistryIndexBytesFromTreeValue(contract_id, value.to_vec())
                        })?;

                        // Update the registry index.
                        registry_index = u64::from_le_bytes(registry_index_bytes);
                    }
                    // 0x01 key byte represents the call counter.
                    CALL_COUNTER_SPECIAL_DB_KEY => {
                        // Convert the value to a call counter bytes.
                        let call_counter_bytes: [u8; 8] = value.as_ref().try_into().map_err(|_| {
                            RMConstructionError::UnableToDeserializeContractCallCounterBytesFromTreeValue(contract_id, value.to_vec())
                        })?;

                        // Update the call counter.
                        call_counter = u64::from_le_bytes(call_counter_bytes);
                    }
                    // 0x02 key byte represents the program.
                    PROGRAM_BYTES_SPECIAL_DB_KEY => {
                        // Convert the value to a executable bytes.
                        let program_bytes: Vec<u8> = value.as_ref().to_vec();

                        // Decompile the executable from bytecode and update the executable.
                        executable = Executable::decompile(&mut program_bytes.into_iter())
                            .map_err(|e| {
                                RMConstructionError::ContractProgramDecompileError(contract_id, e)
                            })?;
                    }
                    // 0x05 key byte represents the last activity timestamp.
                    LAST_ACTIVITY_TIMESTAMP_SPECIAL_DB_KEY => {
                        let last_activity_timestamp_bytes: [u8; 8] =
                            value.as_ref().try_into().map_err(|_| {
                                RMConstructionError::UnableToDeserializeContractLastActivityTimestampBytesFromTreeValue(
                                    contract_id,
                                    value.to_vec(),
                                )
                            })?;

                        last_activity_timestamp = u64::from_le_bytes(last_activity_timestamp_bytes);
                    }
                    // Invalid db key byte.
                    _ => {
                        return Err(RMConstructionError::InvalidContractDbKeyByte(
                            contract_id,
                            key.to_vec(),
                        ));
                    }
                }
            }

            // 5.7 Construct the contract body with the collected registry index and call counter values.
            let contract_body = RMContractBody::new(
                registry_index,
                call_counter,
                last_activity_timestamp,
                executable,
            );

            // 5.8 Insert the contract body into the in-memory list of contracts.
            in_memory_contracts.insert(contract_id, contract_body);
        }

        // 6 Register the genesis contracts by default (if they are not already in the db).
        for (contract_id, executable) in genesis_contracts() {
            // 6.1 The contract id is the hardcoded one (guarded by `tests/genesis_contract_ids.rs`).

            // 6.2 Skip if the genesis contract is already present.
            if in_memory_contracts.contains_key(&contract_id) {
                continue;
            }

            // 6.3 Compile the genesis executable to bytes (only needed for a fresh insertion).
            let program_bytes = executable.compile().map_err(|e| {
                RMConstructionError::GenesisContractProgramCompileError(
                    executable.program_name().to_string(),
                    e,
                )
            })?;

            // 6.4 Genesis contracts start with a zero call counter and zero last activity timestamp.
            let registry_index = in_memory_contracts.len() as u64;
            let call_counter = 0u64;
            let last_activity_timestamp = 0u64;

            // 6.5 On-disk insertion.
            {
                let tree = contracts_db.open_tree(contract_id).map_err(|e| {
                    RMConstructionError::GenesisContractTreeOpenError(contract_id, e)
                })?;

                tree.insert(
                    REGISTRY_INDEX_SPECIAL_DB_KEY,
                    registry_index.to_le_bytes().to_vec(),
                )
                .map_err(|e| RMConstructionError::GenesisContractDbInsertError(contract_id, e))?;

                tree.insert(
                    CALL_COUNTER_SPECIAL_DB_KEY,
                    call_counter.to_le_bytes().to_vec(),
                )
                .map_err(|e| RMConstructionError::GenesisContractDbInsertError(contract_id, e))?;

                tree.insert(
                    LAST_ACTIVITY_TIMESTAMP_SPECIAL_DB_KEY,
                    last_activity_timestamp.to_le_bytes().to_vec(),
                )
                .map_err(|e| RMConstructionError::GenesisContractDbInsertError(contract_id, e))?;

                tree.insert(PROGRAM_BYTES_SPECIAL_DB_KEY, program_bytes.as_slice())
                    .map_err(|e| {
                        RMConstructionError::GenesisContractDbInsertError(contract_id, e)
                    })?;
            }

            // 6.6 In-memory insertion.
            in_memory_contracts.insert(
                contract_id,
                RMContractBody::new(
                    registry_index,
                    call_counter,
                    last_activity_timestamp,
                    executable,
                ),
            );
        }

        // 7 Rank accounts.
        let in_memory_account_ranks = Self::rank_accounts(&in_memory_accounts);

        // 8 Rank contracts.
        let in_memory_contract_ranks = Self::rank_contracts(&in_memory_contracts);

        // 9 Construct the registry manager.
        let registry = Registry {
            in_memory_accounts,
            in_memory_contracts,
            in_memory_account_ranks,
            in_memory_contract_ranks,
            on_disk_accounts: accounts_db,
            on_disk_contracts: contracts_db,
            delta: RMDelta::fresh_new(),
            backup_of_delta: RMDelta::fresh_new(),
        };

        // 10 Guard the registry manager.
        let guarded_registry = Arc::new(Mutex::new(registry));

        // 11 Return the guarded registry manager.
        Ok(guarded_registry)
    }

    /// Ranks accounts by call counter (descending) and registry index (ascending as tiebreaker).
    /// Returns a HashMap where keys are ranks starting from 1.
    fn rank_accounts(accounts: &HashMap<AccountKey, RMAccountBody>) -> HashMap<Rank, AccountKey> {
        // 1 Collect the ranking triples (account key, registry index, call counter).
        let mut ranking_triples: Vec<(AccountKey, u64, u64)> = accounts
            .iter()
            .map(|(account_key, account_body)| {
                (
                    account_key.to_owned(),
                    account_body.registry_index,
                    account_body.call_counter,
                )
            })
            .collect();

        // 2 Sort the ranking triples by call counter (descending), then by registry index (ascending) as tiebreaker.
        ranking_triples.sort_by(
            |(_, registry_index_a, call_counter_a), (_, registry_index_b, call_counter_b)| {
                // 2.1 Primary sort: call counter (descending).
                call_counter_b
                    .cmp(call_counter_a)
                    // 2.2 Secondary sort: registry index (ascending) as tiebreaker.
                    .then(registry_index_a.cmp(registry_index_b))
            },
        );

        // 3 Initialize the ranked accounts list.
        let mut ranked_accounts = HashMap::<Rank, AccountKey>::new();

        // 4 Calculate the ranks and insert the account keys and ranks into the ranked list.
        for (index, (account_key, _, _)) in ranking_triples.into_iter().enumerate() {
            // 4.1 Calculate the rank.
            // NOTE: Ranking count starts from 1.
            let rank = (index + 1) as Rank;

            // 4.2 Insert the account key and rank into the ranked list.
            ranked_accounts.insert(rank, account_key.to_owned());
        }

        // 5 Return the ranked accounts list.
        ranked_accounts
    }

    /// Ranks contracts by call counter (descending) and registry index (ascending as tiebreaker).
    /// Returns a HashMap where keys are ranks starting from 1.
    fn rank_contracts(
        contracts: &HashMap<ContractId, RMContractBody>,
    ) -> HashMap<Rank, ContractId> {
        // 1 Collect the ranking triples (contract id, registry index, call counter).
        let mut ranking_triples: Vec<(ContractId, u64, u64)> = contracts
            .iter()
            .map(|(contract_id, contract_body)| {
                (
                    contract_id.to_owned(),
                    contract_body.registry_index,
                    contract_body.call_counter,
                )
            })
            .collect();

        // 2 Sort the ranking triples by call counter (descending), then by registry index (ascending) as tiebreaker.
        ranking_triples.sort_by(
            |(_, registry_index_a, call_counter_a), (_, registry_index_b, call_counter_b)| {
                // 2.1 Primary sort: call counter (descending).
                call_counter_b
                    .cmp(call_counter_a)
                    // 2.2 Secondary sort: registry index (ascending) as tiebreaker.
                    .then(registry_index_a.cmp(registry_index_b))
            },
        );

        // 3 Initialize the ranked contracts list.
        let mut ranked_contracts = HashMap::<Rank, ContractId>::new();

        // 4 Calculate the ranks and insert the contract ids and ranks into the ranked list.
        for (index, (contract_id, _, _)) in ranking_triples.into_iter().enumerate() {
            // 4.1 Calculate the rank.
            // NOTE: Ranking count starts from 1.
            let rank = (index + 1) as Rank;

            // 4.2 Insert the contract id and rank into the ranked list.
            ranked_contracts.insert(rank, contract_id.to_owned());
        }

        // 5 Return the ranked contracts list.
        ranked_contracts
    }

    /// Clones the delta into the backup.
    fn backup_delta(&mut self) {
        self.backup_of_delta = self.delta.clone();
    }

    /// Restores the delta from the backup.
    fn restore_delta(&mut self) {
        self.delta = self.backup_of_delta.clone();
    }

    /// Prepares the registry manager prior to each execution.
    ///
    /// NOTE: Used by the Engine.
    pub fn pre_execution(&mut self) {
        self.backup_delta();
    }

    /// Checks if an account is permanently registered.
    pub fn is_account_permanently_registered(&self, account_key: [u8; 32]) -> bool {
        self.in_memory_accounts.contains_key(&account_key)
    }

    /// Checks if an account has just been ephemerally registered in the delta.
    pub fn is_account_ephemerally_registered(&self, account_key: [u8; 32]) -> bool {
        self.delta.is_account_ephemerally_registered(account_key)
    }

    /// Checks if an account is registered.
    pub fn is_account_registered(&self, account_key: [u8; 32]) -> bool {
        self.is_account_ephemerally_registered(account_key)
            || self.is_account_permanently_registered(account_key)
    }

    /// Checks if a contract is permanently registered.
    pub fn is_contract_permanently_registered(&self, contract_id: [u8; 32]) -> bool {
        self.in_memory_contracts.contains_key(&contract_id)
    }

    /// Checks if a contract has just been ephemerally registered in the delta.
    pub fn is_contract_ephemerally_registered(&self, contract_id: [u8; 32]) -> bool {
        self.delta.is_contract_ephemerally_registered(contract_id)
    }

    /// Checks if a contract is registered.
    pub fn is_contract_registered(&self, contract_id: [u8; 32]) -> bool {
        self.is_contract_permanently_registered(contract_id)
            || self.is_contract_ephemerally_registered(contract_id)
    }

    /// Returns the account body by its key.
    pub fn get_account_body_by_account_key(&self, account_key: [u8; 32]) -> Option<RMAccountBody> {
        self.in_memory_accounts.get(&account_key).cloned()
    }

    /// Returns the last activity timestamp for a given account (ephemeral updates, then pending
    /// registration, then persisted in-memory body).
    pub fn get_account_last_activity_timestamp(&self, account_key: AccountKey) -> Option<u64> {
        if let Some(ts) = self
            .delta
            .updated_account_last_activity_timestamps
            .get(&account_key)
        {
            return Some(*ts);
        }

        if let Some((_, last_activity_timestamp, _, _, _, _)) = self
            .delta
            .new_accounts_to_register
            .iter()
            .find(|(key, _, _, _, _, _)| key == &account_key)
        {
            return Some(*last_activity_timestamp);
        }

        self.in_memory_accounts
            .get(&account_key)
            .map(|body| body.last_activity_timestamp)
    }

    /// Returns the flame config for a given account.
    pub fn get_account_flame_config(
        &self,
        account_key: AccountKey,
    ) -> Option<FMAccountFlameConfig> {
        // 1 Try to get from the delta first (ephemeral updates).
        if let Some(flame_config) = self.delta.updated_account_flame_configs.get(&account_key) {
            return Some(flame_config.clone());
        }

        // 2 Try to get from the delta's new accounts to register (ephemeral registrations).
        if let Some((_, _, _, _, _, Some(flame_config))) = self
            .delta
            .new_accounts_to_register
            .iter()
            .find(|(key, _, _, _, _, _)| key == &account_key)
        {
            return Some(flame_config.clone());
        }

        // 3 And then try to get from the permanent in-memory states.
        self.in_memory_accounts
            .get(&account_key)
            .and_then(|account_body| account_body.flame_config.clone())
    }

    /// Returns the contract body by its identifier.
    pub fn get_contract_body_by_contract_id(
        &self,
        contract_id: [u8; 32],
    ) -> Option<RMContractBody> {
        self.in_memory_contracts.get(&contract_id).cloned()
    }

    /// Returns the compiled program (binsize) byte length for a contract.
    pub fn get_contract_binsize_in_bytes(&self, contract_id: [u8; 32]) -> Option<u64> {
        use crate::executive::executable::compiler::compiler::ProgramCompiler;

        let contract_body = self.get_contract_body_by_contract_id(contract_id)?;
        let program_bytes = contract_body.executable.compile().ok()?;
        Some(program_bytes.len() as u64)
    }

    /// Returns the account key by its rank.
    pub fn get_account_key_by_rank(&self, rank: Rank) -> Option<AccountKey> {
        self.in_memory_account_ranks.get(&rank).cloned()
    }

    /// Returns the contract id by its rank.
    pub fn get_contract_id_by_rank(&self, rank: Rank) -> Option<ContractId> {
        self.in_memory_contract_ranks.get(&rank).cloned()
    }

    /// Returns the account body by its rank.
    pub fn get_account_body_by_rank(&self, rank: Rank) -> Option<RMAccountBody> {
        self.in_memory_account_ranks
            .get(&rank)
            .and_then(|account_key| self.in_memory_accounts.get(account_key).cloned())
    }

    /// Returns the account info by its rank.
    pub fn get_account_info_by_rank(
        &self,
        rank: Rank,
    ) -> Option<(AccountKey, Option<AccountBLSKey>, RegistryIndex, Rank)> {
        // 1 Get the account key by its rank.
        let account_key = self.get_account_key_by_rank(rank)?;

        // 2 Get the account body by its key.
        let account_body = self.get_account_body_by_account_key(account_key)?;

        // 3 Return the account info.
        Some((
            account_key,
            account_body.primary_bls_key,
            account_body.registry_index,
            rank,
        ))
    }

    /// Returns the account info by its account key.
    pub fn get_account_info_by_account_key(
        &self,
        account_key: [u8; 32],
    ) -> Option<(AccountKey, Option<AccountBLSKey>, RegistryIndex, Rank)> {
        // 1 Get the rank by its account key.
        let rank = self.get_rank_by_account_key(account_key)?;

        // 2 Get the account body by its key.
        let account_body = self.get_account_body_by_account_key(account_key)?;

        // 3 Return the account info.
        Some((
            account_key,
            account_body.primary_bls_key,
            account_body.registry_index,
            rank,
        ))
    }

    /// Returns the contract body by its rank.
    pub fn get_contract_body_by_rank(&self, rank: Rank) -> Option<RMContractBody> {
        self.in_memory_contract_ranks
            .get(&rank)
            .and_then(|contract_id| self.in_memory_contracts.get(contract_id).cloned())
    }

    /// Returns the rank by its account key.
    ///
    /// NOTE: Used by the Engine.
    pub fn get_rank_by_account_key(&self, account_key: [u8; 32]) -> Option<Rank> {
        self.in_memory_account_ranks
            .iter()
            .find(|(_, key)| *key == &account_key)
            .map(|(rank, _)| *rank)
    }

    /// Returns the rank by its contract id.
    ///
    /// NOTE: Used by the Engine.
    pub fn get_rank_by_contract_id(&self, contract_id: [u8; 32]) -> Option<Rank> {
        self.in_memory_contract_ranks
            .iter()
            .find(|(_, key)| *key == &contract_id)
            .map(|(rank, _)| *rank)
    }

    /// Returns the account by its key.
    pub fn get_account_by_key(&self, account_key: [u8; 32]) -> Option<Account> {
        // 1 Get the account body by its key.
        let account_body = self.get_account_body_by_account_key(account_key)?;

        // 2 Construct registered account.
        let registered_account = RegisteredAccount::new(account_key, account_body.registry_index);

        // 3 Construct the account.
        let account = Account::RegisteredAccount(registered_account);

        // 4 Return the account.
        Some(account)
    }

    /// Returns the contract by its id.
    pub fn get_contract_by_contract_id(&self, contract_id: [u8; 32]) -> Option<Contract> {
        let contract_body = self.get_contract_body_by_contract_id(contract_id)?;

        Some(Contract::new(contract_id, contract_body.registry_index))
    }

    /// Returns the number of methods on a contract's executable.
    pub fn get_contract_methods_len_by_contract_id(&self, contract_id: [u8; 32]) -> Option<usize> {
        self.get_contract_body_by_contract_id(contract_id)
            .map(|body| body.executable.methods_len())
    }

    /// Returns calldata argument types for a contract method.
    pub fn get_contract_method_arg_types_by_contract_id_and_method_index(
        &self,
        contract_id: [u8; 32],
        method_index: u16,
    ) -> Option<Vec<crate::constructive::calldata::element_type::CalldataElementType>> {
        self.get_contract_body_by_contract_id(contract_id)
            .and_then(|body| body.executable.method_by_index(method_index))
            .map(|method| method.arg_types())
    }

    /// Returns the account by its rank.
    pub fn get_account_by_rank(&self, rank: Rank) -> Option<Account> {
        // 1 Get the account key by its rank.
        let account_key = self.get_account_key_by_rank(rank)?;

        // 2 Get the account body by its key.
        let account = self.get_account_by_key(account_key)?;

        // 3 Return the account.
        Some(account)
    }

    /// Returns the contract by its rank.
    pub fn get_contract_by_rank(&self, rank: Rank) -> Option<Contract> {
        // 1 Get the contract id by its rank.
        let contract_id = self.get_contract_id_by_rank(rank)?;

        // 2 Get the contract body by its id.
        let contract = self.get_contract_by_contract_id(contract_id)?;

        // 3 Return the contract.
        Some(contract)
    }

    /// Checks if a BLS key is conflicting with an already registered BLS key.
    pub fn bls_key_is_conflicting_with_an_already_registered_bls_key(
        &self,
        bls_key: AccountBLSKey,
    ) -> bool {
        // 1 Iterate over the in-memory accounts and check if the BLS key is conflicting with an already registered BLS key.
        for (_, account_body) in self.in_memory_accounts.iter() {
            if account_body.primary_bls_key == Some(bls_key) {
                return true;
            }
        }

        // 2 Return false.
        false
    }

    /// Epheremally registers an account.
    ///
    /// NOTE: These changes are saved with the use of the `apply_changes` function.
    pub fn register_account(
        &mut self,
        account_key: AccountKey,
        last_activity_timestamp: u64,
        bls_key: Option<AccountBLSKey>,
        secondary_aggregation_key: Option<AccountSecondaryAggregationKey>,
        projector_config: Option<AccountProjectorConfig>,
        flame_config: Option<FMAccountFlameConfig>,
    ) -> Result<(), RMRegisterAccountError> {
        // 1 Check if the account has just been ephemerally registered in the delta.
        if self.delta.is_account_ephemerally_registered(account_key) {
            return Err(
                RMRegisterAccountError::AccountHasJustBeenEphemerallyRegistered(account_key),
            );
        }

        // 2 Check if the account is already permanently registered.
        if self.is_account_permanently_registered(account_key) {
            return Err(RMRegisterAccountError::AccountIsAlreadyPermanentlyRegistered(account_key));
        }

        // 3 Check if BLS key is conflicting with an already registered BLS key.
        if let Some(bls_key) = bls_key {
            if self.bls_key_is_conflicting_with_an_already_registered_bls_key(bls_key) {
                return Err(
                    RMRegisterAccountError::BLSKeyIsConflictingWithAnAlreadyRegisteredBLSKey(
                        bls_key,
                    ),
                );
            }
        }

        // 3 Epheremally register the account in the delta.
        self.delta.ephemerally_register_account(
            account_key,
            last_activity_timestamp,
            bls_key,
            secondary_aggregation_key,
            projector_config,
            flame_config,
        );

        // 4 Return the result.
        Ok(())
    }

    /// Epheremally registers a contract.
    ///
    /// NOTE: These changes are saved with the use of the `apply_changes` function.
    pub fn register_contract(
        &mut self,
        contract_id: ContractId,
        last_activity_timestamp: u64,
        executable: Executable,
    ) -> Result<(), RMRegisterContractError> {
        // 1 Check if the contract has just been ephemerally registered in the delta.
        if self.delta.is_contract_ephemerally_registered(contract_id) {
            return Err(
                RMRegisterContractError::ContractHasJustBeenEphemerallyRegistered(contract_id),
            );
        }

        // 2 Check if the contract is already permanently registered.
        if self.is_contract_permanently_registered(contract_id) {
            return Err(
                RMRegisterContractError::ContractIsAlreadyPermanentlyRegistered(contract_id),
            );
        }

        // 3 Epheremally register the contract in the delta.
        self.delta
            .ephemerally_register_contract(contract_id, last_activity_timestamp, executable);

        // 4 Return the result.
        Ok(())
    }

    /// Epheremally erases an account.
    ///
    /// NOTE: These changes are saved with the use of the `apply_changes` function.
    pub fn erase_account(&mut self, account_key: AccountKey) -> Result<(), RMEraseAccountError> {
        // 1 Check if the account is permanently registered.
        if !self.is_account_permanently_registered(account_key) {
            return Err(RMEraseAccountError::AccountIsNotRegistered(account_key));
        }

        // 2 Check if the account has just been ephemerally marked for erasure in the delta.
        if self.delta.is_account_ephemerally_erased(account_key) {
            return Err(RMEraseAccountError::AccountHasJustBeenEphemerallyErased(
                account_key,
            ));
        }

        // 3 Epheremally mark the account for erasure in the delta.
        self.delta.ephemerally_erase_account(account_key);

        // 4 Return the result.
        Ok(())
    }

    /// Epheremally erases a contract.
    ///
    /// NOTE: These changes are saved with the use of the `apply_changes` function.
    pub fn erase_contract(&mut self, contract_id: ContractId) -> Result<(), RMEraseContractError> {
        // 1 Check if the contract is permanently registered.
        if !self.is_contract_permanently_registered(contract_id) {
            return Err(RMEraseContractError::ContractIsNotRegistered(contract_id));
        }

        // 2 Check if the contract has just been ephemerally marked for erasure in the delta.
        if self.delta.is_contract_ephemerally_erased(contract_id) {
            return Err(RMEraseContractError::ContractHasJustBeenEphemerallyErased(
                contract_id,
            ));
        }

        // 3 Epheremally mark the contract for erasure in the delta.
        self.delta.ephemerally_erase_contract(contract_id);

        // 4 Return the result.
        Ok(())
    }

    /// Epheremally updates the call counter and last activity timestamp of an account.
    ///
    /// NOTE: These changes are saved with the use of the `apply_changes` function.
    pub fn update_account_call_counter_and_last_activity_timestamp(
        &mut self,
        account_key: AccountKey,
        last_activity_timestamp: u64,
    ) -> Result<(), RMUpdateAccountCallCounterAndLastActivityTimestampError> {
        // 1 Check if the account is permanently registered.
        if !self.is_account_permanently_registered(account_key) {
            return Err(
                RMUpdateAccountCallCounterAndLastActivityTimestampError::AccountIsNotRegistered(
                    account_key,
                ),
            );
        }

        // 2 Epheremally increment the call counter delta of the account by one.
        self.delta
            .ephemerally_increment_account_call_counter_delta_by_one(account_key);

        // 3 Epheremally update the last activity timestamp of the account.
        self.delta
            .ephemerally_update_account_last_activity_timestamp(
                account_key,
                last_activity_timestamp,
            );

        // 4 Return the result.
        Ok(())
    }

    /// Epheremally increments the call counter of a contract.
    ///
    /// NOTE: These changes are saved with the use of the `apply_changes` function.
    pub fn update_contract_call_counter_and_last_activity_timestamp(
        &mut self,
        contract_id: ContractId,
        last_activity_timestamp: u64,
    ) -> Result<(), RMUpdateContractCallCounterAndLastActivityTimestampError> {
        // 1 Check if the contract is permanently registered.
        if !self.is_contract_permanently_registered(contract_id) {
            return Err(
                RMUpdateContractCallCounterAndLastActivityTimestampError::ContractIsNotRegistered(
                    contract_id,
                ),
            );
        }

        // 2 Epheremally increment the call counter delta of the contract by one.
        self.delta
            .ephemerally_increment_contract_call_counter_delta_by_one(contract_id);

        // 3 Epheremally update the last activity timestamp of the contract.
        self.delta
            .ephemerally_update_contract_last_activity_timestamp(
                contract_id,
                last_activity_timestamp,
            );

        // 4 Return the result.
        Ok(())
    }

    /// Epheremally sets an account's BLS key.
    ///
    /// NOTE: These changes are saved with the use of the `apply_changes` function.
    pub fn set_account_bls_key(
        &mut self,
        account_key: AccountKey,
        bls_key: AccountBLSKey,
    ) -> Result<(), RMUpdateAccountBLSKeyError> {
        // NOTE: We allot BLS key to be set only once, and for that it should not have been set yet.

        // 1 Check if the account is permanently registered.
        let account_body = self.in_memory_accounts.get(&account_key).ok_or(
            RMUpdateAccountBLSKeyError::AccountIsNotRegistered(account_key),
        )?;

        // 2 Make sure the BLS key has not been already permanently set.
        if account_body.primary_bls_key.is_some() {
            return Err(RMUpdateAccountBLSKeyError::BLSKeyIsAlreadyPermanentlySet(
                account_key,
            ));
        }

        // 3 Check if the BLS key is conflicting with an already registered BLS key.
        if self.bls_key_is_conflicting_with_an_already_registered_bls_key(bls_key) {
            return Err(
                RMUpdateAccountBLSKeyError::BLSKeyIsConflictingWithAnAlreadyRegisteredBLSKey(
                    bls_key,
                ),
            );
        }

        // 4 Update the BLS key in the delta, and return an error if it has already been ephemerally set in the same execution.
        if let Some(existing_bls_key) = self
            .delta
            .ephemerally_set_account_bls_key(account_key, bls_key)
        {
            return Err(RMUpdateAccountBLSKeyError::BLSKeyIsAlreadyEpheremallySet(
                account_key,
                existing_bls_key,
            ));
        }

        // 5 Return the result.
        Ok(())
    }

    /// Epheremally sets or updates an account's secondary aggregation key.
    ///
    /// NOTE: These changes are saved with the use of the `apply_changes` function.
    pub fn set_or_update_account_secondary_aggregation_key(
        &mut self,
        account_key: AccountKey,
        secondary_aggregation_key: AccountSecondaryAggregationKey,
    ) -> Result<Option<AccountSecondaryAggregationKey>, RMUpdateAccountSecondaryAggregationKeyError>
    {
        // 1 Check if the account is registered and return it's body.
        let account_body = self.in_memory_accounts.get(&account_key).ok_or(
            RMUpdateAccountSecondaryAggregationKeyError::AccountIsNotRegistered(account_key),
        )?;

        // 2 Get the existing secondary aggregation key if it was set before.
        let previous_secondary_aggregation_key: Option<AccountSecondaryAggregationKey> =
            account_body.secondary_aggregation_key.to_owned();

        // 3 Update the secondary aggregation key in the delta, and return an error if it has already been ephemerally updated in the same execution.
        if let Some(secondary_aggregation_key) = self
            .delta
            .ephemerally_set_or_update_account_secondary_aggregation_key(
                account_key,
                secondary_aggregation_key,
            )
        {
            return Err(RMUpdateAccountSecondaryAggregationKeyError::SecondaryAggregationKeyIsAlreadyEpheremallyUpdated(
                    account_key,
                    secondary_aggregation_key,
                ));
        }

        // 4 Return the previous secondary aggregation key.
        Ok(previous_secondary_aggregation_key)
    }

    /// Epheremally sets or updates an account's projector config.
    ///
    /// NOTE: These changes are saved with the use of the `apply_changes` function.
    pub fn set_or_update_account_projector_config(
        &mut self,
        account_key: AccountKey,
        projector_config: AccountProjectorConfig,
    ) -> Result<Option<AccountProjectorConfig>, RMUpdateAccountProjectorConfigError> {
        // 1 Check if the account is registered and return its body.
        let account_body = self.in_memory_accounts.get(&account_key).ok_or(
            RMUpdateAccountProjectorConfigError::AccountIsNotRegistered(account_key),
        )?;

        // 2 Get the existing projector config if it was set before.
        let previous_projector_config: Option<AccountProjectorConfig> =
            account_body.projector_config;

        // 3 Update the projector config in the delta, and return an error if it has already been ephemerally updated in the same execution.
        if let Some(existing_projector_config) = self
            .delta
            .ephemerally_set_or_update_account_projector_config(account_key, projector_config)
        {
            return Err(
                RMUpdateAccountProjectorConfigError::ProjectorConfigIsAlreadyEpheremallyUpdated(
                    account_key,
                    existing_projector_config,
                ),
            );
        }

        // 4 Return the previous projector config.
        Ok(previous_projector_config)
    }

    /// Epheremally sets or updates an account's flame config.
    pub fn set_or_update_account_flame_config(
        &mut self,
        account_key: AccountKey,
        flame_config: FMAccountFlameConfig,
    ) -> Result<Option<FMAccountFlameConfig>, RMUpdateAccountFlameConfigError> {
        // 1 Check if the account is permanently registered.
        if !self.is_account_permanently_registered(account_key) {
            return Err(RMUpdateAccountFlameConfigError::AccountIsNotRegistered(
                account_key,
            ));
        }

        // 2 Check if the flame config has already been ephemerally updated in the delta.
        if self
            .delta
            .updated_account_flame_configs
            .contains_key(&account_key)
        {
            return Err(
                RMUpdateAccountFlameConfigError::AccountFlameConfigHasAlreadyEpheremallyUpdated(
                    account_key,
                ),
            );
        }

        // 3 Epheremally update the account's flame config in the delta.
        self.delta
            .ephemerally_set_or_update_account_flame_config(account_key, flame_config);

        // 4 Get the previous flame config if there is one.
        let previous_flame_config = self
            .in_memory_accounts
            .get(&account_key)
            .and_then(|body| body.flame_config.clone());

        // 5 Return the result.
        Ok(previous_flame_config)
    }

    /// Reverts the ephemeral changes associated with the last execution.
    ///
    /// NOTE: Used by the Engine.
    pub fn rollback_last(&mut self) {
        // Restore the ephemeral changes from the backup.
        self.restore_delta();
    }

    /// Applies the changes to the registry manager.
    ///
    /// NOTE: Used by the Engine.
    pub fn apply_changes(&mut self) -> Result<(), RMApplyChangesError> {
        // Get the current height of account registry indices.
        let account_registry_index_height = self.in_memory_accounts.len() as u64;

        // Get the current height of contract registry indices.
        let contract_registry_index_height = self.in_memory_contracts.len() as u64;

        // 1 Register new accounts.
        for (
            index,
            (
                account_key,
                last_activity_timestamp,
                bls_key,
                secondary_aggregation_key,
                projector_config,
                flame_config,
            ),
        ) in self.delta.new_accounts_to_register.iter().enumerate()
        {
            // 1.1 Calculate the registry index for the new account.
            let registry_index = account_registry_index_height + index as u64;

            // 1.2 Initial call counter value is set to zero.
            let initial_call_counter = 0u64;

            // 1.4 On-disk insertion.
            {
                // 1.4.1 Open the tree for the account.
                let tree = self
                    .on_disk_accounts
                    .open_tree(account_key)
                    .map_err(|e| RMApplyChangesError::AccountTreeOpenError(*account_key, e))?;

                // 1.4.2 Insert the registry index on-disk.
                tree.insert(
                    REGISTRY_INDEX_SPECIAL_DB_KEY,
                    registry_index.to_le_bytes().to_vec(),
                )
                .map_err(|e| {
                    RMApplyChangesError::AccountRegistryIndexInsertError(
                        *account_key,
                        registry_index,
                        e,
                    )
                })?;

                // 1.4.3 Insert the call counter on-disk.
                tree.insert(
                    CALL_COUNTER_SPECIAL_DB_KEY,
                    initial_call_counter.to_le_bytes().to_vec(),
                )
                .map_err(|e| {
                    RMApplyChangesError::AccountCallCounterInsertError(
                        *account_key,
                        initial_call_counter,
                        e,
                    )
                })?;

                // 1.4.4 Insert the last activity timestamp on-disk.
                tree.insert(
                    LAST_ACTIVITY_TIMESTAMP_SPECIAL_DB_KEY,
                    last_activity_timestamp.to_le_bytes().to_vec(),
                )
                .map_err(|e| {
                    RMApplyChangesError::AccountLastActivityTimestampInsertError(
                        *account_key,
                        *last_activity_timestamp,
                        e,
                    )
                })?;

                // 1.4.5 Insert the BLS key on-disk if present.
                if let Some(bls_key) = bls_key {
                    tree.insert(BLS_KEY_SPECIAL_DB_KEY, bls_key.as_slice())
                        .map_err(|e| {
                            RMApplyChangesError::AccountBLSKeyInsertError(*account_key, e)
                        })?;
                }

                // 1.4.6 Insert the secondary aggregation key on-disk if present.
                if let Some(secondary_aggregation_key) = secondary_aggregation_key {
                    tree.insert(
                        SECONDARY_AGGREGATION_KEY_SPECIAL_DB_KEY,
                        secondary_aggregation_key.as_slice(),
                    )
                    .map_err(|e| {
                        RMApplyChangesError::AccountSecondaryAggregationKeyInsertError(
                            *account_key,
                            e,
                        )
                    })?;
                }

                // 1.4.7 Insert the flame config on-disk if present.
                if let Some(flame_config) = flame_config {
                    let flame_config_bytes = flame_config.to_bytes();
                    tree.insert(ACCOUNT_FLAME_CONFIG_SPECIAL_DB_KEY, flame_config_bytes)
                        .map_err(|e| {
                            RMApplyChangesError::AccountFlameConfigInsertError(*account_key, e)
                        })?;
                }

                // 1.4.8 Insert the projector config on-disk if present.
                if let Some(projector_config) = projector_config {
                    tree.insert(PROJECTOR_CONFIG_SPECIAL_DB_KEY, projector_config.as_slice())
                        .map_err(|e| {
                            RMApplyChangesError::AccountProjectorConfigInsertError(*account_key, e)
                        })?;
                }
            }

            // 1.5 In-memory insertion.
            {
                // 1.5.1 Construct the account body.
                let account_body = RMAccountBody::new(
                    registry_index,
                    initial_call_counter,
                    *last_activity_timestamp,
                    *bls_key,
                    secondary_aggregation_key.clone(),
                    *projector_config,
                    flame_config.clone(),
                );

                // 1.5.2 Insert the account body into the in-memory list.
                self.in_memory_accounts.insert(*account_key, account_body);
            }
        }

        // 2 Register new contracts.
        for (index, (contract_id, registry_timestamp, executable)) in
            self.delta.new_contracts_to_register.iter().enumerate()
        {
            // 2.1 Calculate the registry index for the new contract.
            let registry_index = contract_registry_index_height + index as u64;

            // 2.2 Initial call counter value is set to zero.
            let initial_call_counter = 0u64;

            // 2.4 Compile the executable to bytes.
            let program_bytes = executable
                .compile()
                .map_err(|e| RMApplyChangesError::ProgramCompileError(*contract_id, e))?;

            // 2.5 On-disk insertion.
            {
                // 2.5.1 Open the tree for the contract.
                let tree = self
                    .on_disk_contracts
                    .open_tree(contract_id)
                    .map_err(|e| RMApplyChangesError::ContractTreeOpenError(*contract_id, e))?;

                // 2.5.2 Insert the registry index on-disk.
                tree.insert(
                    REGISTRY_INDEX_SPECIAL_DB_KEY,
                    registry_index.to_le_bytes().to_vec(),
                )
                .map_err(|e| {
                    RMApplyChangesError::ContractRegistryIndexInsertError(
                        *contract_id,
                        registry_index,
                        e,
                    )
                })?;

                // 2.5.3 Insert the call counter on-disk.
                tree.insert(
                    CALL_COUNTER_SPECIAL_DB_KEY,
                    initial_call_counter.to_le_bytes().to_vec(),
                )
                .map_err(|e| {
                    RMApplyChangesError::ContractCallCounterInsertError(
                        *contract_id,
                        initial_call_counter,
                        e,
                    )
                })?;

                // 2.5.4 Insert the last activity timestamp on-disk.
                tree.insert(
                    LAST_ACTIVITY_TIMESTAMP_SPECIAL_DB_KEY,
                    registry_timestamp.to_le_bytes().to_vec(),
                )
                .map_err(|e| {
                    RMApplyChangesError::ContractLastActivityTimestampInsertError(
                        *contract_id,
                        *registry_timestamp,
                        e,
                    )
                })?;

                // 2.5.5 Insert the program bytes on-disk.
                tree.insert(PROGRAM_BYTES_SPECIAL_DB_KEY, program_bytes.as_slice())
                    .map_err(|e| {
                        RMApplyChangesError::ContractProgramBytesInsertError(*contract_id, e)
                    })?;
            }

            // 2.6 In-memory insertion.
            {
                // 2.6.1 Construct the contract body.
                let contract_body = RMContractBody::new(
                    registry_index,
                    initial_call_counter,
                    *registry_timestamp,
                    executable.clone(),
                );

                // 2.6.2 Insert the contract body into the in-memory list.
                self.in_memory_contracts.insert(*contract_id, contract_body);
            }
        }

        // 3 Update account call counters.
        for (account_key, call_counter_delta) in self.delta.updated_account_call_counters.iter() {
            // 3.1 Get the mutable account body from the in-memory list.
            let account_body = self
                .in_memory_accounts
                .get_mut(account_key)
                .ok_or(RMApplyChangesError::AccountNotFoundInMemory(*account_key))?;

            // 3.2 Get the historical call counter.
            let historical_call_counter = account_body.call_counter;

            // 3.3 Calculate the new call counter.
            let new_call_counter = historical_call_counter + *call_counter_delta as u64;

            // 3.4 On-disk update.
            {
                // 3.4.1 Open the tree for the account.
                let tree = self
                    .on_disk_accounts
                    .open_tree(account_key)
                    .map_err(|e| RMApplyChangesError::AccountTreeOpenError(*account_key, e))?;

                // 3.4.2 Update the call counter on-disk.
                tree.insert(
                    CALL_COUNTER_SPECIAL_DB_KEY,
                    new_call_counter.to_le_bytes().to_vec(),
                )
                .map_err(|e| {
                    RMApplyChangesError::AccountCallCounterUpdateError(
                        *account_key,
                        new_call_counter,
                        e,
                    )
                })?;
            }

            // 3.5 In-memory update.
            {
                // 3.5.1 Update the call counter.
                account_body.call_counter = new_call_counter;
            }
        }

        // 4 Update contract call counters.
        for (contract_id, call_counter_delta) in self.delta.updated_contract_call_counters.iter() {
            // 4.1 Get the mutable contract body from the in-memory list.
            let contract_body = self
                .in_memory_contracts
                .get_mut(contract_id)
                .ok_or(RMApplyChangesError::ContractNotFoundInMemory(*contract_id))?;

            // 4.2 Get the historical call counter.
            let historical_call_counter = contract_body.call_counter;

            // 4.3 Calculate the new call counter.
            let new_call_counter = historical_call_counter + *call_counter_delta as u64;

            // 4.4 On-disk update.
            {
                // 4.4.1 Open the tree for the contract.
                let tree = self
                    .on_disk_contracts
                    .open_tree(contract_id)
                    .map_err(|e| RMApplyChangesError::ContractTreeOpenError(*contract_id, e))?;

                // 4.4.2 Update the call counter on-disk.
                tree.insert(
                    CALL_COUNTER_SPECIAL_DB_KEY,
                    new_call_counter.to_le_bytes().to_vec(),
                )
                .map_err(|e| {
                    RMApplyChangesError::ContractCallCounterUpdateError(
                        *contract_id,
                        new_call_counter,
                        e,
                    )
                })?;
            }

            // 4.5 In-memory update.
            {
                // 4.5.1 Update the call counter.
                contract_body.call_counter = new_call_counter;
            }
        }

        // 5 Update account last activity timestamps.
        for (account_key, last_activity_timestamp) in
            self.delta.updated_account_last_activity_timestamps.iter()
        {
            // 5.1 Get the mutable account body from the in-memory list.
            let mut_account_body = self
                .in_memory_accounts
                .get_mut(account_key)
                .ok_or(RMApplyChangesError::AccountNotFoundInMemory(*account_key))?;

            // 5.2 On-disk update.
            {
                // 5.2.1 Open the tree for the account.
                let tree = self
                    .on_disk_accounts
                    .open_tree(account_key)
                    .map_err(|e| RMApplyChangesError::AccountTreeOpenError(*account_key, e))?;

                // 5.2.2 Update the last activity timestamp on-disk.
                tree.insert(
                    LAST_ACTIVITY_TIMESTAMP_SPECIAL_DB_KEY,
                    last_activity_timestamp.to_le_bytes().to_vec(),
                )
                .map_err(|e| {
                    RMApplyChangesError::AccountLastActivityTimestampUpdateError(
                        *account_key,
                        *last_activity_timestamp,
                        e,
                    )
                })?;
            }

            // 5.3 In-memory update.
            mut_account_body.last_activity_timestamp = *last_activity_timestamp;
        }

        // 6 Update contract last activity timestamps.
        for (contract_id, last_activity_timestamp) in
            self.delta.updated_contract_last_activity_timestamps.iter()
        {
            // 6.1 Get the mutable contract body from the in-memory list.
            let mut_contract_body = self
                .in_memory_contracts
                .get_mut(contract_id)
                .ok_or(RMApplyChangesError::ContractNotFoundInMemory(*contract_id))?;

            // 6.2 On-disk update.
            {
                // 6.2.1 Open the tree for the contract.
                let tree = self
                    .on_disk_contracts
                    .open_tree(contract_id)
                    .map_err(|e| RMApplyChangesError::ContractTreeOpenError(*contract_id, e))?;

                // 6.2.2 Update the last activity timestamp on-disk.
                tree.insert(
                    LAST_ACTIVITY_TIMESTAMP_SPECIAL_DB_KEY,
                    last_activity_timestamp.to_le_bytes().to_vec(),
                )
                .map_err(|e| {
                    RMApplyChangesError::ContractLastActivityTimestampUpdateError(
                        *contract_id,
                        *last_activity_timestamp,
                        e,
                    )
                })?;
            }

            // 6.3 In-memory update.
            mut_contract_body.last_activity_timestamp = *last_activity_timestamp;
        }

        // 7 Update account BLS keys.
        for (account_key, bls_key) in self.delta.updated_bls_keys.iter() {
            // 5.1 Get the mutable account body from the in-memory list.
            let mut_account_body = self
                .in_memory_accounts
                .get_mut(account_key)
                .ok_or(RMApplyChangesError::AccountNotFoundInMemory(*account_key))?;

            // 7.2 On-disk update.
            {
                // 5.2.1 Open the tree for the account.
                let tree = self
                    .on_disk_accounts
                    .open_tree(account_key)
                    .map_err(|e| RMApplyChangesError::AccountTreeOpenError(*account_key, e))?;

                // 5.2.2 Update the BLS key on-disk.
                tree.insert(BLS_KEY_SPECIAL_DB_KEY, bls_key.as_slice())
                    .map_err(|e| RMApplyChangesError::AccountBLSKeyInsertError(*account_key, e))?;
            }

            // 7.3 In-memory update.
            {
                // 5.3.1 Update the BLS key.
                mut_account_body.primary_bls_key = Some(*bls_key);
            }
        }

        // 8 Update account secondary aggregation keys.
        for (account_key, secondary_aggregation_key) in
            self.delta.updated_secondary_aggregation_keys.iter()
        {
            // 6.1 Get the mutable account body from the in-memory list.
            let mut_account_body = self
                .in_memory_accounts
                .get_mut(account_key)
                .ok_or(RMApplyChangesError::AccountNotFoundInMemory(*account_key))?;

            // 8.2 On-disk update.
            {
                // 6.2.1 Open the tree for the account.
                let tree = self
                    .on_disk_accounts
                    .open_tree(account_key)
                    .map_err(|e| RMApplyChangesError::AccountTreeOpenError(*account_key, e))?;

                // 6.2.2 Update the secondary aggregation key on-disk.
                tree.insert(
                    SECONDARY_AGGREGATION_KEY_SPECIAL_DB_KEY,
                    secondary_aggregation_key.as_slice(),
                )
                .map_err(|e| {
                    RMApplyChangesError::AccountSecondaryAggregationKeyInsertError(*account_key, e)
                })?;
            }

            // 8.3 In-memory update.
            {
                // 6.3.1 Update the secondary aggregation key.
                mut_account_body.secondary_aggregation_key =
                    Some(secondary_aggregation_key.clone());
            }
        }

        // 9 Update account projector configs.
        for (account_key, projector_config) in self.delta.updated_projector_configs.iter() {
            // 9.1 Get the mutable account body from the in-memory list.
            let mut_account_body = self
                .in_memory_accounts
                .get_mut(account_key)
                .ok_or(RMApplyChangesError::AccountNotFoundInMemory(*account_key))?;

            // 9.2 On-disk update.
            {
                // 9.2.1 Open the tree for the account.
                let tree = self
                    .on_disk_accounts
                    .open_tree(account_key)
                    .map_err(|e| RMApplyChangesError::AccountTreeOpenError(*account_key, e))?;

                // 9.2.2 Update the projector config on-disk.
                tree.insert(PROJECTOR_CONFIG_SPECIAL_DB_KEY, projector_config.as_slice())
                    .map_err(|e| {
                        RMApplyChangesError::AccountProjectorConfigInsertError(*account_key, e)
                    })?;
            }

            // 9.3 In-memory update.
            mut_account_body.projector_config = Some(*projector_config);
        }

        // 10 Update account flame configs.
        for (account_key, flame_config) in self.delta.updated_account_flame_configs.iter() {
            // 10.1 Get the mutable account body from the in-memory list.
            let mut_account_body = self
                .in_memory_accounts
                .get_mut(account_key)
                .ok_or(RMApplyChangesError::AccountNotFoundInMemory(*account_key))?;

            // 10.2 On-disk update.
            {
                // 10.2.1 Open the tree for the account.
                let tree = self
                    .on_disk_accounts
                    .open_tree(account_key)
                    .map_err(|e| RMApplyChangesError::AccountTreeOpenError(*account_key, e))?;

                // 10.2.2 Update the flame config on-disk.
                tree.insert(ACCOUNT_FLAME_CONFIG_SPECIAL_DB_KEY, flame_config.to_bytes())
                    .map_err(|e| {
                        RMApplyChangesError::AccountFlameConfigInsertError(*account_key, e)
                    })?;
            }

            // 10.3 In-memory update.
            mut_account_body.flame_config = Some(flame_config.clone());
        }

        // 11 Erase accounts.
        for account_key in self.delta.accounts_to_erase.iter() {
            // 11.1 On-disk removal.
            self.on_disk_accounts
                .drop_tree(account_key)
                .map_err(|e| RMApplyChangesError::AccountTreeDropError(*account_key, e))?;

            // 11.2 In-memory removal.
            self.in_memory_accounts.remove(account_key);
        }

        // 12 Erase contracts.
        for contract_id in self.delta.contracts_to_erase.iter() {
            // 12.1 On-disk removal.
            self.on_disk_contracts
                .drop_tree(contract_id)
                .map_err(|e| RMApplyChangesError::ContractTreeDropError(*contract_id, e))?;

            // 12.2 In-memory removal.
            self.in_memory_contracts.remove(contract_id);
        }

        // 13 Re-rank accounts after all changes.
        {
            self.in_memory_account_ranks = Self::rank_accounts(&self.in_memory_accounts);
        }

        // 14 Re-rank contracts after all changes.
        {
            self.in_memory_contract_ranks = Self::rank_contracts(&self.in_memory_contracts);
        }

        // 15 Return the result.
        Ok(())
    }

    /// Clears all ephemeral changes from the delta.
    pub fn flush_delta(&mut self) {
        // Clear the ephemeral changes from the delta.
        self.delta.flush();

        // Clear the ephemeral changes from the backup.
        self.backup_of_delta.flush();
    }

    /// Returns the registry manager as a JSON object.
    pub fn json(&self) -> Value {
        // 1 Construct the registry manager JSON object.
        let mut obj = Map::new();

        // 2 Insert the in-memory accounts.
        obj.insert(
            "accounts".to_string(),
            Value::Object(
                self.in_memory_accounts
                    .iter()
                    .map(|(account_key, account_body)| {
                        (hex::encode(account_key), account_body.json())
                    })
                    .collect(),
            ),
        );

        // 3 Insert the in-memory contracts.
        obj.insert(
            "contracts".to_string(),
            Value::Object(
                self.in_memory_contracts
                    .iter()
                    .map(|(contract_id, contract_body)| {
                        (hex::encode(contract_id), contract_body.json())
                    })
                    .collect(),
            ),
        );

        // 4 Return the registry manager JSON object.
        Value::Object(obj)
    }
}

/// Erases the registry manager by db paths.
pub fn erase_registry(chain: Chain) {
    // Accounts db path.
    let accounts_db_path = format!("storage/{}/registry/accounts", chain);

    // Erase the accounts db path.
    let _ = std::fs::remove_dir_all(accounts_db_path);

    // Contracts db path.
    let contracts_db_path = format!("storage/{}/registry/contracts", chain);

    // Erase the contracts db path.
    let _ = std::fs::remove_dir_all(contracts_db_path);
}
