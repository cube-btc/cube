use crate::executive::executable::method::method_type::MethodType;
use crate::executive::executable::method::program_method::ProgramMethod;
use crate::executive::executable::program::Program;
use crate::executive::opcode::opcode::Opcode;
use crate::executive::opcode::opcodes::push::op_true::OP_TRUE;
use crate::executive::opcode::opcodes::stack::op_2drop::OP_2DROP;
use crate::executive::opcode::opcodes::stack::op_drop::OP_DROP;
use crate::executive::opcode::opcodes::stack::op_dup::OP_DUP;

// Genesis LP contract ID.
// The matching test coverage is added in 'tests/genesis_contract_ids.rs'.
pub const GENESIS_LP_CONTRACT_ID: [u8; 32] = [
    0xf7, 0x55, 0xec, 0xaa, 0xdc, 0x1d, 0xbb, 0x66, 0x54, 0xf5, 0x8e, 0x05, 0xc7, 0x27, 0x7e, 0xf1,
    0xad, 0xc0, 0x52, 0xd6, 0x61, 0xee, 0x3d, 0x99, 0xff, 0x18, 0xfb, 0x25, 0xd6, 0x3a, 0x18, 0xd1,
];

// PLACEHOLDER LP CONTRACT
pub fn genesis_lp_contract() -> Program {
    let method = ProgramMethod::new(
        "run".to_string(),
        MethodType::Callable,
        Vec::new(),
        vec![
            Opcode::OP_TRUE(OP_TRUE),
            Opcode::OP_DUP(OP_DUP),
            Opcode::OP_DUP(OP_DUP),
            Opcode::OP_DUP(OP_DUP),
            Opcode::OP_2DROP(OP_2DROP),
            Opcode::OP_DROP(OP_DROP),
        ],
    )
    .expect("placeholder LP contract method must be valid");

    Program::new("lp_contract".to_string(), None, vec![method])
        .expect("placeholder LP contract must be valid")
}
