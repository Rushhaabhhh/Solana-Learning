use anchor_lang::prelude::*;

declare_id!("Az5S8wj5HRYgvBJALff7GoeASeDSreF1xYHpQxLfp8VE");

#[program]
pub mod anchor_program {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        msg!("User: {:?}", ctx.accounts.user.key());
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    pub user: Signer<'info>,
}
