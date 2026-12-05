use crate::constructive::bitcoiny::batch_container::batch_container::BatchContainer;
use crate::constructive::bitcoiny::batch_record::batch_record::BatchRecord;
use crate::constructive::core_types::valtypes::val::long_val::long_val::LongVal;
use crate::constructive::core_types::valtypes::val::short_val::short_val::ShortVal;
use crate::constructive::entry::entry::entry::Entry;
use crate::constructive::entry::entry_fees::entry_fees::EntryFees;
use crate::constructive::entry::entry_kinds::config::config::Config;
use crate::constructive::entry::entry_kinds::deploy::deploy::Deploy;
use crate::constructive::txn::ext::OutpointExt;
use crate::constructive::txout_types::payload::payload::Payload;
use crate::constructive::txout_types::projector::projector::Projector;
use crate::executive::exec_ctx::errors::batch_execution_error::BatchExecutionError;
use crate::inscriptive::archival_manager::archival_manager::ARCHIVAL_MANAGER;
use crate::inscriptive::coin_manager::coin_manager::COIN_MANAGER;
use crate::inscriptive::flame_manager::flame_manager::FLAME_MANAGER;
use crate::inscriptive::graveyard::graveyard::GRAVEYARD;
use crate::inscriptive::params_manager::params_holder::params_holder::ParamsHolder;
use crate::inscriptive::params_manager::params_manager::PARAMS_MANAGER;
use crate::inscriptive::privileges_manager::privileges_manager::PRIVILEGES_MANAGER;
use crate::inscriptive::registry::registry::REGISTRY;
use crate::inscriptive::state_manager::state_manager::STATE_MANAGER;
use crate::inscriptive::sync_manager::sync_manager::SYNC_MANAGER;
use crate::inscriptive::utxo_set::utxo_set::UTXO_SET;
use crate::transmutative::bls::verify::bls_verify_aggregate;
use crate::transmutative::codec::bitvec_ext::BitVecExt;
use crate::{
    constructive::entry::entry_kinds::liftup::liftup::Liftup,
    constructive::entry::entry_kinds::r#move::r#move::Move,
    constructive::entry::entry_kinds::swapout::swapout::Swapout,
    executive::entry_executions::config_execution::error::config_execution_error::ConfigExecutionError,
    executive::entry_executions::deploy_execution::error::deploy_execution_error::DeployExecutionError,
    executive::entry_executions::liftup_execution::error::liftup_execution_error::LiftupExecutionError,
    executive::entry_executions::move_execution::error::move_execution_error::MoveExecutionError,
    executive::entry_executions::swapout_execution::error::swapout_execution_error::SwapoutExecutionError,
    executive::exec_ctx::errors::apply_changes_error::ApplyChangesError,
};
use bit_vec::BitVec;
use bitcoin::OutPoint;
use std::sync::Arc;
use tokio::sync::Mutex;

/// `ExecCtx` contains a set of executed entries.
pub struct ExecCtx {
    // The key of the Engine.
    pub engine_key: [u8; 32],

    // The local sync manager database of the Engine.
    pub sync_manager: SYNC_MANAGER,

    // The local utxo set database of the Engine.
    pub utxo_set: UTXO_SET,

    // The local registry database of the Engine.
    pub registry: REGISTRY,

    // The local graveyard database of the Engine.
    pub graveyard: GRAVEYARD,

    // The local coin manager database of the Engine.
    pub coin_manager: COIN_MANAGER,

    // The local flame manager database of the Engine.
    pub flame_manager: FLAME_MANAGER,

    // The local state manager (contract state) of the Engine.
    pub state_manager: STATE_MANAGER,

    // The local privileges manager of the Engine.
    pub privileges_manager: PRIVILEGES_MANAGER,

    // The local params manager of the Engine.
    pub params_manager: PARAMS_MANAGER,

    /// Optional append-only archival store for full batch history (`ResourceMode::Archival`).
    pub archival_manager: Option<ARCHIVAL_MANAGER>,
}

/// Guarded `ExecCtx`.
#[allow(non_camel_case_types)]
pub type EXEC_CTX = Arc<Mutex<ExecCtx>>;

impl ExecCtx {
    /// Constructs the `ExecCtx`.
    pub fn construct(
        engine_key: [u8; 32],
        sync_manager: SYNC_MANAGER,
        utxo_set: UTXO_SET,
        registry: REGISTRY,
        graveyard: GRAVEYARD,
        coin_manager: COIN_MANAGER,
        flame_manager: FLAME_MANAGER,
        state_manager: STATE_MANAGER,
        privileges_manager: PRIVILEGES_MANAGER,
        params_manager: PARAMS_MANAGER,
        archival_manager: Option<ARCHIVAL_MANAGER>,
    ) -> EXEC_CTX {
        // 1 Initialize the `ExecCtx`.
        let exec_ctx = ExecCtx {
            engine_key,
            sync_manager,
            utxo_set,
            registry,
            graveyard,
            coin_manager,
            flame_manager,
            state_manager,
            privileges_manager,
            params_manager,
            archival_manager,
        };

        // 2 Return the guarded `ExecCtx`.
        Arc::new(Mutex::new(exec_ctx))
    }

    /// Returns a snapshot of the committed params holder.
    ///
    /// Fetch once per batch (or per standalone entry execution) and pass by reference.
    pub(crate) async fn get_params_holder(&self) -> ParamsHolder {
        let _params_manager = self.params_manager.lock().await;
        _params_manager.get_params_holder()
    }

    /// Prepares the `ExecCtx` prior to each execution.
    pub async fn pre_execution(&mut self) {
        // 1 Pre-execution flame manager.
        {
            self.flame_manager.lock().await.pre_execution();
        }

        // 2 Pre-execution coin manager.
        {
            self.coin_manager.lock().await.pre_execution();
        }

        // 3 Pre-execution graveyard.
        {
            self.graveyard.lock().await.pre_execution();
        }

        // 4 Pre-execution registry.
        {
            self.registry.lock().await.pre_execution();
        }

        // 5 Pre-execution state manager.
        {
            self.state_manager.lock().await.pre_execution();
        }

        // 6 Pre-execution privileges manager.
        {
            self.privileges_manager.lock().await.pre_execution();
        }

        // 7 Pre-execution params manager.
        {
            self.params_manager.lock().await.pre_execution();
        }
    }

    /// Rolls back the last execution of the `ExecCtx` due to a failed individual Entry execution.
    pub async fn rollback_last(&mut self) {
        // 1 Rollback last flame manager.
        {
            self.flame_manager.lock().await.rollback_last();
        }

        // 2 Rollback last coin manager.
        {
            self.coin_manager.lock().await.rollback_last();
        }

        // 3 Rollback last graveyard.
        {
            self.graveyard.lock().await.rollback_last();
        }

        // 4 Rollback last registry.
        {
            self.registry.lock().await.rollback_last();
        }

        // 5 Rollback last state manager.
        {
            self.state_manager.lock().await.rollback_last();
        }

        // 6 Rollback last privileges manager.
        {
            self.privileges_manager.lock().await.rollback_last();
        }

        // 7 Rollback last params manager.
        {
            self.params_manager.lock().await.rollback_last();
        }
    }

    /// Flushes all the changes in the `ExecCtx`.
    pub async fn flush(&mut self) {
        // 1 Flush flame manager ephemerals.
        {
            self.flame_manager.lock().await.flush_delta();
        }

        // 2 Flush coin manager ephemerals.
        {
            self.coin_manager.lock().await.flush_delta();
        }

        // 3 Flush graveyard ephemerals.
        {
            self.graveyard.lock().await.flush_deltas();
        }

        // 4 Flush registry ephemerals.
        {
            self.registry.lock().await.flush_delta();
        }

        // 5 Flush state manager ephemerals.
        {
            self.state_manager.lock().await.flush_delta();
        }

        // 6 Flush privileges manager ephemerals.
        {
            self.privileges_manager.lock().await.flush_delta();
        }

        // 7 Flush params manager ephemerals.
        {
            self.params_manager.lock().await.flush_delta();
        }
    }

    /// Applies the changes to the `ExecCtx` collectively for all entries in the batch record.
    ///
    /// Called at the end of `execute_batch` only.
    async fn apply_changes(&mut self, batch_record: &BatchRecord) -> Result<(), ApplyChangesError> {
        // 1 Get the new batch height.
        let new_batch_height = batch_record.batch_container.batch_height();

        // 2 Get the new payload.
        let new_payload = batch_record.new_payload.clone();

        // 3 Get the spent Bitcoin transaction inputs.
        let spent_bitcoin_tx_inputs = batch_record.batch_container.bitcoin_tx_inputs();

        // 4 Get the projector expiry gap from params manager: Placeholder for the time being.
        let projector_expiry_gap = 1024;

        // 5 Calculate the projector expiry height.
        let projector_expiry_height = new_batch_height + projector_expiry_gap;

        // 6 Apply changes to the flame manager.
        {
            // 6.1 Lock the flame manager.
            let mut _flame_manager = self.flame_manager.lock().await;

            // 6.2 Apply changes to the flame manager.
            if let Err(error) = _flame_manager
                .apply_changes(
                    &self.coin_manager,
                    &self.registry,
                    new_batch_height,
                    projector_expiry_height,
                )
                .await
            {
                return Err(ApplyChangesError::FlameManagerApplyChangesError(error));
            }
        }

        // 7 Apply changes to the coin manager.
        {
            // 7.1 Lock the coin manager.
            let mut _coin_manager = self.coin_manager.lock().await;

            // 7.2 Apply changes to the coin manager.
            if let Err(error) = _coin_manager.apply_changes() {
                return Err(ApplyChangesError::CoinManagerApplyChangesError(error));
            }
        }

        // 8 Apply changes to the graveyard.
        {
            // 8.1 Lock the graveyard.
            let mut _graveyard = self.graveyard.lock().await;

            // 8.2 Apply changes to the graveyard.
            if let Err(error) = _graveyard.apply_changes() {
                return Err(ApplyChangesError::GraveyardApplyChangesError(error));
            }
        }

        // 9 Apply changes to the registry.
        {
            // 9.1 Lock the registry.
            let mut _registry = self.registry.lock().await;

            // 9.2 Apply changes to the registry.
            if let Err(error) = _registry.apply_changes() {
                return Err(ApplyChangesError::RegistryApplyChangesError(error));
            }
        }

        // 10 Apply changes to the state manager.
        {
            // 10.1 Lock the state manager.
            let mut _state_manager = self.state_manager.lock().await;

            // 10.2 Apply changes to the state manager.
            if let Err(error) = _state_manager.apply_changes() {
                return Err(ApplyChangesError::StateManagerApplyChangesError(error));
            }
        }

        // 11 Apply changes to the privileges manager.
        {
            let mut _privileges_manager = self.privileges_manager.lock().await;
            if let Err(error) = _privileges_manager.apply_changes() {
                return Err(ApplyChangesError::PrivilegesManagerApplyChangesError(error));
            }
        }

        // 12 Apply changes to the params manager.
        {
            let mut _params_manager = self.params_manager.lock().await;
            if let Err(error) = _params_manager.apply_changes() {
                return Err(ApplyChangesError::ParamsManagerApplyChangesError(error));
            }
        }

        // 13 Update tips in the sync manager.
        {
            // 13.1 Lock the sync manager.
            let mut _sync_manager = self.sync_manager.lock().await;

            // 13.2 Update the cube batch sync height tip.
            _sync_manager.set_cube_batch_sync_height_tip(new_batch_height);

            // 13.3 Update the payload tip.
            _sync_manager.set_payload_tip(new_payload);
        }

        // 14 Safe-remove spent lift tx inputs from the utxo set (as this may be in-flight execution).
        {
            // 14.1 Lock the utxo set.
            let mut _utxo_set = self.utxo_set.lock().await;

            // 14.2 Safe-remove spent lift tx inputs from the utxo set.
            _utxo_set.safe_remove_utxos(spent_bitcoin_tx_inputs);
        }

        // 15 Insert the batch record into the archival manager.
        if let Some(archival_manager) = self.archival_manager.as_ref() {
            archival_manager
                .lock()
                .await
                .insert_batch_record(batch_record.clone())
                .map_err(ApplyChangesError::ArchivalManagerInsertBatchRecordError)?;
        }

        // 16 Flush the changes.
        {
            self.flush().await;
        }

        // 17 Return Ok.
        Ok(())
    }

    /// Executes a batch.
    pub async fn execute_batch(
        &mut self,
        batch_container: &BatchContainer,
    ) -> Result<BatchRecord, BatchExecutionError> {
        // 1 Get the batch height.
        let new_batch_height = batch_container.batch_height();

        // 2 Get params from the params manager: Placeholder for now.
        let (encode_account_rank_as_longval, encode_contract_rank_as_longval) = (false, false);

        // 2.1 Get the params holder once for the whole batch.
        // Passed by reference into every entry execution and the periodic termination.
        let params_holder = self.get_params_holder().await;

        // 3 Check if the new batch height is valid.
        {
            // 3.1 Get the current batch sync height tip.
            let current_batch_sync_height_tip = {
                // 3.1.1 Lock the sync manager.
                let _sync_manager = self.sync_manager.lock().await;

                // 3.1.2 Get the current batch sync height tip.
                _sync_manager.cube_batch_sync_height_tip()
            };

            // 3.2 Check if the new batch height is one plus of the current batch sync height tip.
            if new_batch_height != current_batch_sync_height_tip + 1 {
                return Err(BatchExecutionError::InvalidNewBatchHeightError(
                    current_batch_sync_height_tip,
                    new_batch_height,
                ));
            }
        }

        // 4 Get the payload bytes.
        let new_payload_bytes = batch_container.new_payload_bytes();

        // 5 Get the Bitcoin transaction inputs.
        let bitcoin_tx_inputs = batch_container.bitcoin_tx_inputs();

        // 6 Get the Bitcoin transaction outputs.
        let bitcoin_tx_outputs = batch_container.bitcoin_tx_outputs();

        // 7 Convert the payload bytes to APE bits.
        let payload_ape_bits = BitVec::from_ape_payload_bytes(new_payload_bytes.clone()).ok_or(
            BatchExecutionError::BatchTemplatePayloadBitsConversionError(new_payload_bytes.clone()),
        )?;

        // 8 Turn the APE bits into an iterator.
        let mut ape_bitstream = payload_ape_bits.iter();

        // 9 Turn the Bitcoin transaction inputs into an iterator.
        let mut bitcoin_tx_inputs_iter = bitcoin_tx_inputs.into_iter();

        // 10 Turn the Bitcoin transaction outputs into an iterator.
        let mut bitcoin_tx_outputs_iter = bitcoin_tx_outputs.iter();

        // 11 Return params from the params manager: TODO
        let base_ops_price = 100;

        // 12 Decode payload version as as shortcal and session timestamp as a longval.
        let payload_version: u32 = ShortVal::decode_ape(&mut ape_bitstream)
            .map_err(BatchExecutionError::DecodePayloadVersionError)?
            .value();

        // 13 Decode batch timestamp as a longval used as the execution timestamp for all entries.
        let batch_timestamp: u64 = LongVal::decode_ape(&mut ape_bitstream)
            .map_err(BatchExecutionError::DecodeBatchTimestampError)?
            .value();

        // 14 Decode aggregate BLS signature as a byte array.
        let aggregate_bls_signature: [u8; 96] = {
            // 14.1 Collect 768 bits from the APE bitstream.
            let aggregate_bls_signature_bits: BitVec = ape_bitstream.by_ref().take(768).collect();
            if aggregate_bls_signature_bits.len() != 768 {
                return Err(BatchExecutionError::DecodeAggregateBLSSignatureError);
            }

            // 14.2 Convert the aggregate BLS signature bits to a byte array.
            let bytes = aggregate_bls_signature_bits.to_bytes();
            bytes
                .try_into()
                .map_err(|_| BatchExecutionError::DecodeAggregateBLSSignatureError)?
        };

        // 15 Decode the expired projectors count as a shortval.
        let expired_projectors_count: u32 = ShortVal::decode_ape(&mut ape_bitstream)
            .map_err(BatchExecutionError::DecodeExpiredProjectorsCountError)?
            .value();

        // 16 Collect the projector presence bit.
        let projector_presence_bit: bool = ape_bitstream
            .next()
            .ok_or(BatchExecutionError::FailedToCollectProjectorPresenceBitError)?;

        // 17 Iterate one tx input to get the prev payload outpoint.
        let prev_payload_outpoint = {
            // 17.1 Iterate one tx input for the payload.

            // 17.2 Return the payload outpoint.
            bitcoin_tx_inputs_iter
                .next()
                .ok_or(BatchExecutionError::FailedToIterAndGetPayloadTxInputError)?
        };

        // 18 Check if the prev payload outpoint matches to the payload tip outpoint in the sync manager.
        {
            // 18.2 Get the current tx id tip.
            let payload_tip = {
                // 18.2.1 Lock the sync manager.
                let _sync_manager = self.sync_manager.lock().await;

                // 18.2.2 Get the current payload tip.
                _sync_manager.payload_tip()
            };

            // 18.3 Get the payload tip outpoint.
            let payload_tip_outpoint = payload_tip
                .outpoint()
                .ok_or(BatchExecutionError::PayloadTipLocationNotFoundError)?;

            // 18.4 Check if the prev payload outpoint matches to the payload tip outpoint.
            if prev_payload_outpoint != payload_tip_outpoint {
                return Err(BatchExecutionError::PayloadOutpointMismatchError(
                    payload_tip_outpoint,
                    prev_payload_outpoint,
                ));
            }
        }

        // 19 Iterate one tx output and get the new payload tx output.
        let new_payload_txout = {
            let bitcoin_tx_output = bitcoin_tx_outputs_iter
                .next()
                .ok_or(BatchExecutionError::FailedToIterAndGetPayloadTxOutputError)?;

            bitcoin_tx_output.clone()
        };
        let mut tx_output_index_cursor: u32 = 1;

        // 20 Construct the new payload.
        let new_payload: Payload = {
            // 20.1 Get the new payload outpoint.
            let new_payload_outpoint =
                OutPoint::from_txid_and_vout(batch_container.signed_batch_txn.txid(), 0);

            // 20.2 Construct the new payload.
            Payload::new(
                self.engine_key,
                new_payload_bytes.clone(),
                Some((new_payload_outpoint, new_payload_txout)),
            )
        };

        // 21 Initialize the expired projector outpoints list.
        let mut expired_projector_outpoints: Vec<OutPoint> = Vec::new();

        // 22 Iterate expired projectors: Placeholder for the time being.
        // Expired projectors logic is not supported for the time being.
        {
            for _ in 0..expired_projectors_count {
                // 22.1 Iterate one tx input for the expired projector.
                let expired_projector_outpoint = bitcoin_tx_inputs_iter
                    .next()
                    .ok_or(BatchExecutionError::FailedToIterateExpiredProjectorsError)?;

                // 22.2 Add the expired projector outpoint to the expired projector outpoints list.
                expired_projector_outpoints.push(expired_projector_outpoint);
            }
        }

        // 23 If projector is present, iterate one output to get the projector tx output.
        // Not yet supported for the time being.
        let new_projector: Option<Projector> = {
            match projector_presence_bit {
                // 23.a The projector is present.
                true => {
                    // 23.a.1 Iterate one tx output for the projector.
                    let bitcoin_tx_output = bitcoin_tx_outputs_iter
                        .next()
                        .ok_or(BatchExecutionError::FailedToIterAndGetProjectorTxOutputError)?;

                    // 23.a.2 Get the new projector outpoint.
                    let new_projector_outpoint = OutPoint::from_txid_and_vout(
                        batch_container.signed_batch_txn.txid(),
                        tx_output_index_cursor,
                    );

                    // 23.a.3 Construct the projector.
                    let projector = Some(Projector {
                        scriptpubkey: bitcoin_tx_output.script_pubkey.as_bytes().to_vec(),
                        satoshi_amount: bitcoin_tx_output.value.to_sat(),
                        location: Some((new_projector_outpoint, bitcoin_tx_output.clone())),
                    });

                    // 23.a.4 Return the projector.
                    tx_output_index_cursor += 1;
                    projector
                }

                // 23.b The projector is not present.
                false => None,
            }
        };

        // 24 Initialize the executed entries list to collect the executed entries.
        let mut executed_entries: Vec<Entry> = Vec::new();

        // 25 Initialize the executed entry sighashes list.
        let mut executed_entry_sighashes: Vec<[u8; 32]> = Vec::new();
        let mut executed_entry_fees: Vec<EntryFees> = Vec::new();

        // 26 Initialize the executed entry account BLS keys list.
        let mut executed_entry_account_bls_keys: Vec<[u8; 48]> = Vec::new();
        let collect_entry_ape_bits = self.archival_manager.is_some();
        let mut collected_entry_ape_bits: Option<Vec<String>> =
            collect_entry_ape_bits.then(Vec::new);

        let batch_txid = batch_container.signed_batch_txn.txid();
        let remaining_tx_outputs_for_entries: Vec<(OutPoint, bitcoin::TxOut)> =
            bitcoin_tx_outputs_iter
                .cloned()
                .enumerate()
                .map(|(i, txout)| {
                    (
                        OutPoint::from_txid_and_vout(batch_txid, tx_output_index_cursor + i as u32),
                        txout,
                    )
                })
                .collect();
        let mut remaining_tx_outputs_for_entries_iter =
            remaining_tx_outputs_for_entries.into_iter();

        // 27 Decode entries from the payload one by one and execute them.
        while ape_bitstream.len() > 0 {
            // 27.1 Decode Entry from the APE bitstream.
            let entry = Entry::decode_ape(
                self.engine_key,
                new_batch_height,
                &mut ape_bitstream,
                &mut bitcoin_tx_inputs_iter,
                &mut remaining_tx_outputs_for_entries_iter,
                collect_entry_ape_bits,
                encode_account_rank_as_longval,
                encode_contract_rank_as_longval,
                base_ops_price,
                &self.utxo_set,
                &self.registry,
            )
            .await
            .map_err(BatchExecutionError::DecodeEntryError)?;
            let (entry, collected_bits) = entry;
            let collected_bits_text = collected_bits
                .as_ref()
                .map(|bits| {
                    bits.iter()
                        .map(|bit| if bit { '1' } else { '0' })
                        .collect::<String>()
                })
                .unwrap_or_default();

            // 27.2 Execute the decoded `Entry`.
            match entry {
                // 27.2.a The `Entry` is a `Liftup`.
                Entry::Liftup(liftup) => {
                    // 27.2.a.1 Execute the `Liftup` `Entry`.
                    match self
                        .execute_liftup_internal(&liftup, batch_timestamp, &params_holder)
                        .await
                    {
                        // 27.2.a.1.a Success.
                        Ok(fees) => {
                            // 27.2.a.1.a.1 Add the liftup entry to the executed entries.
                            executed_entries.push(Entry::new_liftup(liftup.clone()));
                            executed_entry_fees.push(fees);
                            if let Some(all_collected_bits) = collected_entry_ape_bits.as_mut() {
                                all_collected_bits.push(collected_bits_text.clone());
                            }

                            // 27.2.a.1.a.2 Add the sighash of the `Liftup`.
                            {
                                let sighash = liftup
                                    .sighash()
                                    .map_err(BatchExecutionError::LiftupSighashError)?;
                                executed_entry_sighashes.push(sighash);
                            }

                            // 27.2.a.1.a.3 Add the BLS key of the `RootAccount` of the `Liftup`.
                            {
                                let account_bls_key = liftup.root_account.bls_key();
                                executed_entry_account_bls_keys.push(account_bls_key);
                            }
                        }
                        // 27.2.a.1.b Error.
                        Err(error) => return Err(BatchExecutionError::LiftupExecutionError(error)),
                    }
                }
                // 27.2.b The `Entry` is a `Move`.
                Entry::Move(move_entry) => {
                    // 27.2.b.1 Execute the `Move` `Entry`.
                    match self
                        .execute_move_internal(&move_entry, batch_timestamp, &params_holder)
                        .await
                    {
                        // 27.2.b.1.a Success.
                        Ok(fees) => {
                            // 27.2.b.1.a.1 Add the move entry to the executed entries.
                            executed_entries.push(Entry::new_move(move_entry.clone()));
                            executed_entry_fees.push(fees);
                            if let Some(all_collected_bits) = collected_entry_ape_bits.as_mut() {
                                all_collected_bits.push(collected_bits_text.clone());
                            }

                            // 27.2.b.1.a.2 Add the sighash of the `Move`.
                            {
                                let sighash = move_entry
                                    .sighash()
                                    .map_err(BatchExecutionError::MoveSighashError)?;
                                executed_entry_sighashes.push(sighash);
                            }

                            // 27.2.b.1.a.3 Add the BLS key of the sender `RootAccount` of the `Move`.
                            {
                                let account_bls_key = move_entry.from.bls_key();
                                executed_entry_account_bls_keys.push(account_bls_key);
                            }
                        }
                        // 27.2.b.1.b Error.
                        Err(error) => return Err(BatchExecutionError::MoveExecutionError(error)),
                    }
                }
                Entry::Swapout(swapout) => {
                    match self
                        .execute_swapout_internal(&swapout, batch_timestamp, &params_holder)
                        .await
                    {
                        Ok(fees) => {
                            executed_entries.push(Entry::new_swapout(swapout.clone()));
                            executed_entry_fees.push(fees);
                            if let Some(all_collected_bits) = collected_entry_ape_bits.as_mut() {
                                all_collected_bits.push(collected_bits_text.clone());
                            }
                            let sighash = swapout
                                .sighash()
                                .map_err(|_| BatchExecutionError::SwapoutSighashError)?;
                            executed_entry_sighashes.push(sighash);
                            executed_entry_account_bls_keys.push(swapout.root_account.bls_key());
                        }
                        Err(error) => {
                            return Err(BatchExecutionError::SwapoutExecutionError(error))
                        }
                    }
                }
                Entry::Deploy(deploy) => {
                    match self
                        .execute_deploy_internal(&deploy, batch_timestamp, &params_holder)
                        .await
                    {
                        Ok(fees) => {
                            executed_entries.push(Entry::new_deploy(deploy.clone()));
                            executed_entry_fees.push(fees);
                            if let Some(all_collected_bits) = collected_entry_ape_bits.as_mut() {
                                all_collected_bits.push(collected_bits_text.clone());
                            }
                            let sighash = deploy
                                .sighash()
                                .map_err(BatchExecutionError::DeploySighashError)?;
                            executed_entry_sighashes.push(sighash);
                            executed_entry_account_bls_keys.push(deploy.root_account.bls_key());
                        }
                        Err(error) => return Err(BatchExecutionError::DeployExecutionError(error)),
                    }
                }
                Entry::Config(config) => {
                    match self
                        .execute_config_internal(&config, batch_timestamp, &params_holder)
                        .await
                    {
                        Ok(fees) => {
                            executed_entries.push(Entry::new_config(config.clone()));
                            executed_entry_fees.push(fees);
                            if let Some(all_collected_bits) = collected_entry_ape_bits.as_mut() {
                                all_collected_bits.push(collected_bits_text.clone());
                            }
                            let sighash = config
                                .sighash()
                                .map_err(BatchExecutionError::ConfigSighashError)?;
                            executed_entry_sighashes.push(sighash);
                            executed_entry_account_bls_keys.push(config.root_account.bls_key());
                        }
                        Err(error) => return Err(BatchExecutionError::ConfigExecutionError(error)),
                    }
                }
                _ => panic!("Not implemented yet."),
            }
        }

        // 29 Sum post-subsidy fees across all executed entries.
        let total_batch_fees_post_subsidy: u64 = executed_entry_fees
            .iter()
            .map(EntryFees::total_fees_post_subsidy)
            .sum();

        // 30 Verify the aggregate BLS signature.
        if !bls_verify_aggregate(
            executed_entry_account_bls_keys,
            executed_entry_sighashes,
            aggregate_bls_signature,
        ) {
            return Err(BatchExecutionError::AggregateBLSSignatureVerificationError);
        }

        // 31 Split batch fees between the LP and Governance contracts by `fee_distribution_ratio_ppm`.
        // `fee_distribution_ratio_ppm / 1_000_000` goes to the LP contract; the remainder goes to Governance.
        // Then deduct the Bitcoin miner fee from the Governance contract.
        // Ephemeral coin-manager balance updates are persisted by `apply_changes` below.
        let lp_contract_fees_split = (total_batch_fees_post_subsidy as u128
            * params_holder.fee_distribution_ratio_ppm as u128
            / 1_000_000u128) as u64;
        let governance_contract_fees_split = total_batch_fees_post_subsidy - lp_contract_fees_split;
        let bitcoin_miner_fee_in_satoshis = batch_container
            .signed_batch_txn
            .bitcoin_miner_fee_in_satoshis()
            .ok_or(BatchExecutionError::BitcoinMinerFeeCalculationError)?;

        {
            let mut _coin_manager = self.coin_manager.lock().await;

            if lp_contract_fees_split > 0 {
                _coin_manager
                    .contract_balance_up(params_holder.lp_contract_id, lp_contract_fees_split)
                    .map_err(BatchExecutionError::FeeDistributionLpContractBalanceUpError)?;
            }

            if governance_contract_fees_split > 0 {
                _coin_manager
                    .contract_balance_up(
                        params_holder.governance_contract_id,
                        governance_contract_fees_split,
                    )
                    .map_err(
                        BatchExecutionError::FeeDistributionGovernanceContractBalanceUpError,
                    )?;
            }

            if bitcoin_miner_fee_in_satoshis > 0 {
                _coin_manager
                    .contract_balance_down(
                        params_holder.governance_contract_id,
                        bitcoin_miner_fee_in_satoshis,
                    )
                    .map_err(
                        BatchExecutionError::GovernanceContractBitcoinMinerFeeDeductionError,
                    )?;
            }
        }

        // 32 Run periodic account/contract termination (tax, mark, destroy).
        // Mutations land in manager deltas and are persisted by apply_changes below.
        let (lp_contract_vitality_tax_split, governance_contract_vitality_tax_split) = self
            .periodic_termination(new_batch_height, batch_timestamp, &params_holder)
            .await
            .map_err(BatchExecutionError::PeriodicTerminationError)?;

        // 33 Construct the batch record (includes historical fee / tax / miner-fee splits).
        let batch_record = BatchRecord::new(
            batch_container.clone(),
            batch_timestamp,
            payload_version,
            aggregate_bls_signature,
            executed_entries,
            executed_entry_fees,
            collected_entry_ape_bits,
            expired_projector_outpoints.clone(),
            new_payload.clone(),
            new_projector.clone(),
            lp_contract_fees_split,
            governance_contract_fees_split,
            lp_contract_vitality_tax_split,
            governance_contract_vitality_tax_split,
            bitcoin_miner_fee_in_satoshis,
        )
        .ok_or(BatchExecutionError::ExecutedEntryIdError)?;

        // 34 Apply the batch record (and fee-distribution / termination deltas) to local managers,
        // sync tips, utxo, and archival store.
        {
            self.apply_changes(&batch_record)
                .await
                .map_err(BatchExecutionError::ApplyChangesError)?;
        }

        // 35 Return the batch record.
        Ok(batch_record)
    }

    /// Executes a `Liftup` Entry.
    pub async fn execute_liftup(
        &mut self,
        liftup: &Liftup,
        execution_timestamp: u64,
    ) -> Result<Entry, LiftupExecutionError> {
        // 1 Execute the liftup.
        let params_holder = self.get_params_holder().await;
        match self
            .execute_liftup_internal(liftup, execution_timestamp, &params_holder)
            .await
        {
            // 1.a Success.
            Ok(_) => {
                // 1.a.1 Construct the Liftup entry.
                let liftup_entry = Entry::new_liftup(liftup.clone());

                // 1.a.2 Return the liftup entry.
                Ok(liftup_entry)
            }
            // 1.b Error.
            Err(error) => Err(error),
        }
    }

    /// Executes a `Move` Entry.
    pub async fn execute_move(
        &mut self,
        move_entry: &Move,
        execution_timestamp: u64,
    ) -> Result<Entry, MoveExecutionError> {
        let params_holder = self.get_params_holder().await;
        match self
            .execute_move_internal(move_entry, execution_timestamp, &params_holder)
            .await
        {
            // 1.a Success.
            Ok(_) => {
                // 1.a.1 Construct the Move entry.
                let move_entry = Entry::new_move(move_entry.clone());

                // 1.a.2 Return the move entry.
                Ok(move_entry)
            }
            // 1.b Error.
            Err(error) => Err(error),
        }
    }

    pub async fn execute_swapout(
        &mut self,
        swapout: &Swapout,
        execution_timestamp: u64,
    ) -> Result<Entry, SwapoutExecutionError> {
        let params_holder = self.get_params_holder().await;
        match self
            .execute_swapout_internal(swapout, execution_timestamp, &params_holder)
            .await
        {
            Ok(_) => Ok(Entry::new_swapout(swapout.clone())),
            Err(error) => Err(error),
        }
    }

    pub async fn execute_config(
        &mut self,
        config: &Config,
        execution_timestamp: u64,
    ) -> Result<Entry, ConfigExecutionError> {
        let params_holder = self.get_params_holder().await;
        match self
            .execute_config_internal(config, execution_timestamp, &params_holder)
            .await
        {
            Ok(_) => Ok(Entry::new_config(config.clone())),
            Err(error) => Err(error),
        }
    }

    pub async fn execute_deploy(
        &mut self,
        deploy: &Deploy,
        execution_timestamp: u64,
    ) -> Result<Entry, DeployExecutionError> {
        let params_holder = self.get_params_holder().await;
        match self
            .execute_deploy_internal(deploy, execution_timestamp, &params_holder)
            .await
        {
            Ok(_) => Ok(Entry::new_deploy(deploy.clone())),
            Err(error) => Err(error),
        }
    }
}
