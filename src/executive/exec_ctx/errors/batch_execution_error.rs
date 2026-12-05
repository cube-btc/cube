use crate::constructive::core_types::valtypes::val::long_val::ape::decode::error::decode_error::LongValAPEDecodeError;
use crate::constructive::core_types::valtypes::val::short_val::ape::decode::error::decode_error::ShortValAPEDecodeError;
use crate::constructive::entry::entry::ext::codec::ape::decode::error::decode_error::EntryAPEDecodeError;
use crate::constructive::entry::entry_kinds::config::ext::signature::sighash::error::sighash_error::ConfigSighashError;
use crate::constructive::entry::entry_kinds::deploy::ext::signature::sighash::error::sighash_error::DeploySighashError;
use crate::constructive::entries::entry_kinds::liftup::ext::signature::sighash::error::sighash_error::LiftupSighashError;
use crate::constructive::entries::entry_kinds::r#move::ext::signature::sighash::error::sighash_error::MoveSighashError;
use crate::executive::entry_executions::config_execution::error::config_execution_error::ConfigExecutionError;
use crate::executive::entry_executions::deploy_execution::error::deploy_execution_error::DeployExecutionError;
use crate::executive::entry_executions::liftup_execution::error::liftup_execution_error::LiftupExecutionError;
use crate::executive::entry_executions::move_execution::error::move_execution_error::MoveExecutionError;
use crate::executive::entry_executions::swapout_execution::error::swapout_execution_error::SwapoutExecutionError;
use crate::executive::exec_ctx::errors::apply_changes_error::ApplyChangesError;
use crate::executive::termination::error::termination_error::TerminationError;
use crate::inscriptive::coin_manager::errors::balance_update_errors::{
    CMContractBalanceDownError, CMContractBalanceUpError,
};
use bitcoin::OutPoint;

/// A type alias for the current batch sync height tip.
type CurrentBatchSyncHeightTip = u64;

/// A type alias for the new batch height.
type NewBatchHeight = u64;

/// A type alias for the prev payload outpoint from the batch container.
type PrevPayloadOutpointFromBatchContainer = OutPoint;

/// A type alias for the payload tip outpoint.
type PayloadTipOutpoint = OutPoint;

/// Errors associated with executing a batch of entries.
#[derive(Debug, Clone)]
pub enum BatchExecutionError {
    InvalidNewBatchHeightError(CurrentBatchSyncHeightTip, NewBatchHeight),
    BatchTemplatePayloadBitsConversionError(Vec<u8>),
    DecodePayloadVersionError(ShortValAPEDecodeError),
    DecodeBatchTimestampError(LongValAPEDecodeError),
    DecodeAggregateBLSSignatureError,
    DecodeExpiredProjectorsCountError(ShortValAPEDecodeError),
    FailedToCollectProjectorPresenceBitError,
    // Iter & collect txin/out errors.
    FailedToIterAndGetPayloadTxInputError,
    PayloadTipLocationNotFoundError,
    PayloadOutpointMismatchError(PrevPayloadOutpointFromBatchContainer, PayloadTipOutpoint),
    FailedToIterAndGetPayloadTxOutputError,
    FailedToIterateExpiredProjectorsError,
    FailedToIterAndGetProjectorTxOutputError,
    //
    DecodeEntryError(EntryAPEDecodeError),
    MoveExecutionError(MoveExecutionError),
    MoveSighashError(MoveSighashError),
    LiftupExecutionError(LiftupExecutionError),
    LiftupSighashError(LiftupSighashError),
    SwapoutExecutionError(SwapoutExecutionError),
    SwapoutSighashError,
    DeployExecutionError(DeployExecutionError),
    DeploySighashError(DeploySighashError),
    ConfigExecutionError(ConfigExecutionError),
    ConfigSighashError(ConfigSighashError),
    AggregateBLSSignatureVerificationError,
    ExecutedEntryIdError,
    FeeDistributionLpContractBalanceUpError(CMContractBalanceUpError),
    FeeDistributionGovernanceContractBalanceUpError(CMContractBalanceUpError),
    BitcoinMinerFeeCalculationError,
    GovernanceContractBitcoinMinerFeeDeductionError(CMContractBalanceDownError),
    PeriodicTerminationError(TerminationError),
    ApplyChangesError(ApplyChangesError),
}
