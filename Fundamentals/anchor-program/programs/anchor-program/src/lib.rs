#![allow(unexpected_cfgs)]
#![allow(deprecated)]

use anchor_lang::prelude::*;

declare_id!("Az5S8wj5HRYgvBJALff7GoeASeDSreF1xYHpQxLfp8VE");

#[program]
pub mod anchor_program {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, initial_data: u64) -> Result<()> {
        let state_account = &mut ctx.accounts.state_account;
        state_account.authority = ctx.accounts.user.key();
        state_account.data = initial_data;
        msg!("Initialized state account. Current Owner: {:?}", state_account.to_account_info().owner);
        Ok(())
    }

    pub fn update_data(ctx: Context<UpdateData>, new_data: u64) -> Result<()> {
        let state_account = &mut ctx.accounts.state_account;
        state_account.data = new_data;
        msg!("Updated state account data to: {}", new_data);
        Ok(())
    }

    pub fn transfer_ownership(ctx: Context<TransferOwnership>, new_owner: Pubkey) -> Result<()> {
        let state_account_info = ctx.accounts.state_account.to_account_info();
        
        // 1. Verify program ownership manually
        if state_account_info.owner != ctx.program_id {
            return err!(ErrorCode::AccountNotOwnedByProgram);
        }

        // 2. Deserialize state account to verify authority
        let mut data = state_account_info.data.borrow_mut();
        let state_account = StateAccount::try_deserialize(&mut &data[..])?;
        if state_account.authority != ctx.accounts.authority.key() {
            return err!(ErrorCode::AuthorityMismatch);
        }

        // 3. Zero out all account data.
        // The Solana runtime requires an account's data to be entirely zeroed out
        // in order to successfully reassign its owner to another program.
        data.fill(0);
        drop(data); // release mutable borrow
        
        // 4. Reassign the owner field of the account.
        state_account_info.assign(&new_owner);
        
        msg!("Transferred account ownership to: {:?}", new_owner);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = user, space = 8 + 32 + 8)]
    pub state_account: Account<'info, StateAccount>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateData<'info> {
    // Under the hood, Anchor's Account<'info, StateAccount> checks that state_account.owner == program_id
    #[account(mut, has_one = authority)]
    pub state_account: Account<'info, StateAccount>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct TransferOwnership<'info> {
    /// CHECK: We deserialize and validate this account manually to avoid
    /// Anchor's automatic write-back serialization on instruction exit.
    #[account(mut)]
    pub state_account: AccountInfo<'info>,
    pub authority: Signer<'info>,
}

#[account]
pub struct StateAccount {
    pub authority: Pubkey,
    pub data: u64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("The authority key does not match the authority stored in the state account.")]
    AuthorityMismatch,
    #[msg("The account is not owned by this program.")]
    AccountNotOwnedByProgram,
}
