use crate::executive::executable::method::method_type::MethodType;
use crate::executive::executable::method::program_method::ProgramMethod;
use crate::executive::executable::program::Program;
use crate::executive::opcode::opcode::Opcode;
use crate::executive::opcode::opcodes::push::op_true::OP_TRUE;
use crate::executive::opcode::opcodes::stack::op_2drop::OP_2DROP;
use crate::executive::opcode::opcodes::stack::op_drop::OP_DROP;
use crate::executive::opcode::opcodes::stack::op_dup::OP_DUP;

// Genesis governance contract ID.
// The matching test coverage is added in 'tests/genesis_contract_ids.rs'.
pub const GENESIS_GOVERNANCE_CONTRACT_ID: [u8; 32] = [
    0x2a, 0xab, 0x84, 0x1d, 0xd6, 0x30, 0x55, 0xbf, 0x44, 0xb3, 0x54, 0x7d, 0x88, 0xec, 0xfc, 0xe7,
    0x5b, 0x03, 0x81, 0x2c, 0xdd, 0xab, 0xc0, 0x29, 0x9f, 0x25, 0x73, 0xe8, 0x19, 0x89, 0x19, 0xe0,
];

/// Initial on-disk / in-memory satoshi balance of the genesis Governance contract.
/// Seeded at 1 BTC (100_000_000 sats).
pub const GENESIS_GOVERNANCE_CONTRACT_INITIAL_BALANCE_IN_SATOSHIS: u64 = 1_000;

// PLACEHOLDER GOVERNANCE CONTRACT
pub fn genesis_governance_contract() -> Program {
    let method = ProgramMethod::new(
        "run".to_string(),
        MethodType::Callable,
        Vec::new(),
        vec![
            Opcode::OP_TRUE(OP_TRUE),
            Opcode::OP_DUP(OP_DUP),
            Opcode::OP_DUP(OP_DUP),
            Opcode::OP_DUP(OP_DUP),
            Opcode::OP_DUP(OP_DUP),
            Opcode::OP_2DROP(OP_2DROP),
            Opcode::OP_DROP(OP_DROP),
            Opcode::OP_DROP(OP_DROP),
        ],
    )
    .expect("placeholder governance contract method must be valid");

    Program::new("governance_contract".to_string(), None, vec![method])
        .expect("placeholder governance contract must be valid")
}
