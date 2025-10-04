use anchor_lang::prelude::*;

use anchor_lang::system_program::{transfer,Transfer};
declare_id!("22222222222222222222222222222222222222222222");

#[program]
pub mod blueshift_anchor_vault {
    use super::*;

    pub fn deposit(ctx:Context<Deposit>,amount:u64)->Result<()>{
        require_eq!(ctx.accounts.vault.lamports(),0,VaultError::VaultAlreadyExists);
        require_gt!(ctx.accounts.user.lamports(),amount,VaultError::InvalidAmount);
        transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                Transfer{
                    from:ctx.accounts.user.to_account_info(),
                to:ctx.accounts.vault.to_account_info(),
                }
            ),
            amount,
        )?;
        Ok(())
    }
    pub fn withdraw(ctx:Context<Withdraw>)->Result<()>{
        require_neq!(ctx.accounts.vault.lamports(),0,VaultError::InvalidAmount);
        let signer_key=ctx.accounts.user.key();
        let signer_seeds=&[b"vault",signer_key.as_ref(),&[ctx.bumps.vault]];
        transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                Transfer{
                    from:ctx.accounts.vault.to_account_info(),
                    to:ctx.accounts.user.to_account_info(),
                },
                &[&signer_seeds[..]]
            ),
            ctx.accounts.vault.lamports(),
        )?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Deposit<'info>{
    #[account(mut)]
    pub user:Signer<'info>,
    #[account(
        mut,
        seeds=[b"vault",user.key().as_ref()],
        bump,
    )]
    pub vault:SystemAccount<'info>,
    pub system_program:Program<'info,System>,

}
#[derive(Accounts)]
pub struct Withdraw<'info>{
    #[account(mut)]
    pub user:Signer<'info>,
    #[account(
        mut,
        seeds=[b"vault",user.key().as_ref()],
        bump,
    )]
    pub vault:SystemAccount<'info>,
    pub system_program:Program<'info,System>,
}
#[error_code]
pub enum VaultError{
    #[msg("Insufficient Funds")]
    InsufficientFunds,
    #[msg("Vault already exists")]
    VaultAlreadyExists,
    #[msg("Invalid amount")]
    InvalidAmount,

}