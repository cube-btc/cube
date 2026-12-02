use crate::executive::stack::{
    stack_error::StackError,
    stack_holder::StackHolder,
    stack_item::StackItem,
    stack_uint::{SafeConverter, StackItemUintExt, StackUint},
};
use crate::inscriptive::params_manager::params_holder::opcode_ops_params::OpcodeOpsParams;
use serde::{Deserialize, Serialize};

/// Push the ops budget and ops counter to the stack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[allow(non_camel_case_types)]
pub struct OP_OPSINFO;

/// The number of ops for the `OP_OPSINFO` opcode.
impl OP_OPSINFO {
    pub fn execute(stack_holder: &mut StackHolder) -> Result<(), StackError> {
        // If this is not the active execution, return immediately.
        if !stack_holder.active_execution() {
            return Ok(());
        }

        // 1 Push the ops budget.
        let ops_budget_as_u32 = stack_holder.ops_budget();
        let ops_budget_as_stack_uint = StackUint::from_u32(ops_budget_as_u32);
        let ops_budget_as_stack_item = StackItem::from_stack_uint(ops_budget_as_stack_uint);
        stack_holder.push(ops_budget_as_stack_item)?;

        // 2 Push the ops counter (stack top after this opcode).
        let ops_counter_as_u32 = stack_holder.internal_ops_counter();
        let ops_counter_as_stack_uint = StackUint::from_u32(ops_counter_as_u32);
        let ops_counter_as_stack_item = StackItem::from_stack_uint(ops_counter_as_stack_uint);
        stack_holder.push(ops_counter_as_stack_item)?;

        // 3 Increment the ops counter.
        stack_holder.increment_ops(OpcodeOpsParams::as_u32(
            stack_holder.opcode_ops().op_opsinfo,
        ))?;

        Ok(())
    }

    /// Returns the bytecode for the `OP_OPSINFO` opcode (0xbb).
    pub fn bytecode() -> Vec<u8> {
        vec![0xbb]
    }
}
