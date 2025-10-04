use anchor_lang::prelude::*;
use anchor_spl::{
    token::{Token,TokenAccount,Mint,Transfer,transfer},
    associated_token::AssociatedToken,
};
use anchor_lang::{
    Discriminator,
    solana_program::sysvar::instructions::{
        ID as INSTRUCTIONS_SYSVAR_ID,
        load_instruction_at_checked,
    }
};
mod errors;
declare_id!("22222222222222222222222222222222222222222222");
#[program]
pub mod blueshift_anchor_flash_loan{
    use super::*;
    pub fn borrow(ctx:Context<Loan>,borrow_amount:u64)->Result<()>{
        require!(borrow_amount>0,errors::FlashLoanError::InvalidAmount);
        let seeds=&[
            b"protocol".as_ref(),
            &[ctx.bumps.protocol_account]
        ];
        let signer_seeds=&[&seeds[..]];
        transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer{
                    from:ctx.accounts.protocol_ata.to_account_info(),
                    to:ctx.accounts.borrower_ata.to_account_info(),
                    authority:ctx.accounts.protocol_account.to_account_info(),
                },
                signer_seeds
            ),
            borrow_amount
        )?;
        let ixs=ctx.accounts.instructions.to_account_info();
        let instruction_sysvar=ixs.try_borrow_data()?;
        let len=u16::from_le_bytes(instruction_sysvar[0..2].try_into().unwrap());
        if let Ok(repay_ix)=load_instruction_at_checked(len as usize-1,&ixs){
            require_keys_eq!(repay_ix.program_id,ID,errors::FlashLoanError::InvalidProgram);
            require!(repay_ix.data[0..8].eq(instruction::Repay::DISCRIMINATOR),errors::FlashLoanError::InvalidIx);
require_keys_eq!(repay_ix.accounts.get(3).ok_or(errors::FlashLoanError::InvalidBorrowerAta)?.pubkey,ctx.accounts.borrower_ata.key(),errors::FlashLoanError::InvalidBorrowerAta);
require_keys_eq!(repay_ix.accounts.get(4).ok_or(errors::FlashLoanError::InvalidProtocolAta)?.pubkey,ctx.accounts.protocol_ata.key(),errors::FlashLoanError::InvalidProtocolAta);
        }else{
            return Err(errors::FlashLoanError::MissingRepayInstruction.into());
        }


        Ok(())
    }
    pub fn repay(ctx:Context<Loan>)->Result<()>{
        let ixs=ctx.accounts.instructions.to_account_info();
        let mut amount_borrowed:u64;
        if let Ok(borrow_ix)=load_instruction_at_checked(0,&ixs){
            let mut borrowed_amount:[u8;8]=[0u8;8];
            borrowed_amount.copy_from_slice(&borrow_ix.data[8..16]);
            amount_borrowed=u64::from_le_bytes(borrowed_amount);
        }
        else{
            return Err(errors::FlashLoanError::MissingBorrowInstruction.into());
        }
        let fee:u64=(amount_borrowed as u128).checked_mul(500).unwrap().checked_div(10_000).ok_or(errors::FlashLoanError::Overflow)? as u64;
        amount_borrowed=amount_borrowed.checked_add(fee).ok_or(errors::FlashLoanError::Overflow)?;
        transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer{
                    from:ctx.accounts.borrower_ata.to_account_info(),
                    to:ctx.accounts.protocol_ata.to_account_info(),
                    authority:ctx.accounts.borrower.to_account_info(),
                },
               
            ),
            amount_borrowed
        )?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Loan<'info>{
    #[account(mut)]
    pub borrower:Signer<'info>,
    #[account(
        mut,
        seeds=[b"protocol".as_ref()],
        bump,
    )]
    pub protocol_account:SystemAccount<'info>,
    pub mint:Account<'info,Mint>,
    #[account(
        init_if_needed,
        payer=borrower,
        associated_token::mint=mint,
        associated_token::authority=borrower,
        
    )]
    pub borrower_ata:Account<'info,TokenAccount>,
    #[account(
        mut,
        associated_token::mint=mint,
        associated_token::authority=protocol_account,

    )
    ]
    pub protocol_ata:Account<'info,TokenAccount>,
    #[account(address=INSTRUCTIONS_SYSVAR_ID)]
    ///CHECK: InstructionsSysvar account
    instructions:UncheckedAccount<'info>,
    pub token_program:Program<'info,Token>,
    pub associated_token_program:Program<'info,AssociatedToken>,
    pub system_program:Program<'info,System>,

}