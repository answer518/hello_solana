use pinocchio::{account_info::AccountInfo, entrypoint, pubkey::Pubkey, ProgramResult};
use solana_program::declare_id;

entrypoint!(process_instruction);
pub mod instructions;
pub use instructions::{helpers::*, make::*, refund::*, take::*};

pub mod state;
pub use state::*;

// 22222222222222222222222222222222222222222222
declare_id!("22222222222222222222222222222222222222222222");

fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    match instruction_data.split_first() {
        Some((instruction_byte, data)) => match *instruction_byte {
            0 => Make::try_from((data, accounts))?.process(),
            1 => Take::try_from(accounts)?.process(),
            2 => Refund::try_from(accounts)?.process(),
            _ => Err(pinocchio::program_error::ProgramError::InvalidInstructionData),
        },
        _ => Err(pinocchio::program_error::ProgramError::InvalidInstructionData),
    }
}

