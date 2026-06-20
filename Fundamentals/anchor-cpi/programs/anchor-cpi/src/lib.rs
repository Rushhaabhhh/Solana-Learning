use anchor_lang::prelude::*;
use callee::program::Callee;

declare_id!("CpiH33ebnXjwF8TDqLNTJorA5KF4njtTonaHkwu298H");

#[program]
pub mod anchor_cpi {
    use super::*;

    pub fn do_cpi_set_value(ctx: Context<DoCpiSetValue>, value: u64) -> Result<()> {
        // 1. Get the bump derived for caller_authority PDA
        let bump = ctx.bumps.caller_authority;
        // 2. Construct the seeds for signing
        let signer_seeds = &[b"caller-authority".as_ref(), &[bump]];
        let signer = &[signer_seeds.as_slice()];

        // 3. Create the CPI context using CpiContext::new_with_signer
        // This tells Solana to sign the CPI call with the caller_authority PDA
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.callee_program.to_account_info(),
            callee::cpi::accounts::SetValue {
                callee_data: ctx.accounts.callee_data.to_account_info(),
                authority: ctx.accounts.caller_authority.to_account_info(),
            },
            signer,
        );

        // 4. Call callee's set_value instruction
        callee::cpi::set_value(cpi_ctx, value)?;

        msg!("CPI completed successfully!");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct DoCpiSetValue<'info> {
    #[account(mut)]
    pub callee_data: Account<'info, callee::CalleeData>,

    /// CHECK: This is a Program Derived Address (PDA) derived using seeds = [b"caller-authority"]
    /// We do not have a private key for this account, so we must sign using seeds in CPI.
    #[account(
        seeds = [b"caller-authority"],
        bump
    )]
    pub caller_authority: AccountInfo<'info>,

    pub callee_program: Program<'info, Callee>,
}
