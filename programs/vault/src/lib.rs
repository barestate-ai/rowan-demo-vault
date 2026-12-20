use anchor_lang::prelude::*;

declare_id!("3MgzCq7sQYabVN2n29hurbYBftMjBc9JEcyTjbeenGBi");

#[program]
pub mod vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.owner = ctx.accounts.owner.key();
        vault.bump = ctx.bumps.vault;
        vault.total_deposited = 0;
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        require!(amount > 0, VaultError::ZeroAmount);

        let transfer_accounts = anchor_lang::system_program::Transfer {
            from: ctx.accounts.payer.to_account_info(),
            to: ctx.accounts.vault.to_account_info(),
        };
        let transfer_ctx = CpiContext::new(anchor_lang::system_program::ID, transfer_accounts);
        anchor_lang::system_program::transfer(transfer_ctx, amount)?;

        let vault = &mut ctx.accounts.vault;
        vault.total_deposited = vault
            .total_deposited
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        require!(amount > 0, VaultError::ZeroAmount);

        let vault = &ctx.accounts.vault;
        let owner = &ctx.accounts.owner;
        require!(vault.owner == owner.key(), VaultError::Unauthorized);

        // Keep the vault rent-exempt: a withdrawal must never drain it below
        // the minimum balance required for its account data.
        let rent = Rent::get()?;
        let min_rent = rent.minimum_balance(vault.to_account_info().data_len());
        let withdrawable = vault
            .to_account_info()
            .lamports()
            .checked_sub(min_rent)
            .ok_or(VaultError::InsufficientFunds)?;
        require!(amount <= withdrawable, VaultError::InsufficientFunds);

        let transfer_accounts = anchor_lang::system_program::Transfer {
            from: vault.to_account_info(),
            to: owner.to_account_info(),
        };
        let transfer_ctx = CpiContext::new_with_signer(
            anchor_lang::system_program::ID,
            transfer_accounts,
            &[&[b"vault", vault.owner.as_ref(), &[vault.bump]][..]],
        );
        anchor_lang::system_program::transfer(transfer_ctx, amount)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = 8 + Vault::INIT_SPACE,
        seeds = [b"vault", owner.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"vault", vault.owner.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [b"vault", vault.owner.as_ref()],
        bump = vault.bump
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub owner: Pubkey,
    pub bump: u8,
    pub total_deposited: u64,
}

#[error_code]
pub enum VaultError {
    #[msg("Amount must be greater than zero")]
    ZeroAmount,
    #[msg("Total deposited overflowed")]
    Overflow,
    #[msg("Only the vault owner can withdraw")]
    Unauthorized,
    #[msg("Insufficient funds in the vault")]
    InsufficientFunds,
}
