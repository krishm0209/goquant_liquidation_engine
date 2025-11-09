use anchor_lang::prelude::*;

declare_id!("NuJ7T7s1h6vn4JTruNTchoN5Snjdt1XjLjVVyvHXTiD");

#[program]
pub mod goquant_liquidation_engine {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
