use anchor_lang::prelude::*;

declare_id!("EaFYmxS1DCYAHFBHEy5i6TJ4Gq5PefSKC9ekNM9CSbw9");

#[program]
pub mod blueshift_anchor_escrow {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
