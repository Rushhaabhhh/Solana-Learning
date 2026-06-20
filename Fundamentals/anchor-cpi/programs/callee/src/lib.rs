use anchor_lang::prelude::*;

declare_id!("EaURfo37LEPoh4BdnCwFDGAnmupqoD6TDXQgFmEJZgpT");

#[program]
pub mod callee {
    use super::*;

    pub fn initialize_data(ctx: Context<InitializeData>, initial_value: u64) -> Result<()> {
        let callee_data = &mut ctx.accounts.callee_data;
        callee_data.value = initial_value;
        msg!("Callee data initialized to: {}", initial_value);
        Ok(())
    }

    pub fn set_value(ctx: Context<SetValue>, value: u64) -> Result<()> {
        let callee_data = &mut ctx.accounts.callee_data;
        callee_data.value = value;
        msg!("Callee data updated to: {} by authority: {:?}", value, ctx.accounts.authority.key());
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeData<'info> {
    #[account(init, payer = user, space = 8 + 8)]
    pub callee_data: Account<'info, CalleeData>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetValue<'info> {
    #[account(mut)]
    pub callee_data: Account<'info, CalleeData>,
    pub authority: Signer<'info>,
}

#[account]
pub struct CalleeData {
    pub value: u64,
}
