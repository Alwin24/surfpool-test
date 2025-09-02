use anchor_lang::prelude::*;

declare_id!("3H6BFtdGuy7wHNvfUjBHU4weVAtx3KsKUVtQRTCMCx3p");

#[program]
pub mod surfpool_test {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
