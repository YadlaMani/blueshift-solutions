use anchor_lang::prelude::*;
#[error_code]
pub enum FlashLoanError{
   #[msg("Invalid instruction")]
   InvalidIx,
   #[msg("Invalid instruction index")]
   InvalidInstructionIndex,
   #[msg("Invalid amount")]
   InvalidAmount,
   #[msg("Not enough funds")]
    NotEnoughFunds,
    #[msg("Program Mismatch")]
    ProgramMismatch,
    #[msg("Invalid program")]
    InvalidProgram,
    #[msg("Invalid borrower ATA")]
    InvalidBorrowerAta,
    #[msg("Invalid protocol ATA")]
    InvalidProtocolAta,
    #[msg("Missing repay instruction")]
    MissingRepayInstruction,
    #[msg("Missing borrow instruction")]
    MissingBorrowInstruction,
    #[msg("Overflow")]
    Overflow,
}