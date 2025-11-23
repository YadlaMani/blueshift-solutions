use {
    num_derive::FromPrimitive,
    pinocchio::program_error::{ProgramError, ToStr},
    thiserror::Error,
};

#[derive(Clone, Debug, Eq, Error, FromPrimitive, PartialEq)]
pub enum EscrowError {
    #[error("Not the signer")]
    NotSigner,

    #[error("Invalid account owner")]
    InvalidOwner,

    #[error("Invalid account data")]
    InvalidAccountData,

    #[error("Invalid address")]
    InvalidAddress,
}

impl From<EscrowError> for ProgramError {
    fn from(e: EscrowError) -> Self {
        ProgramError::Custom(e as u32)
    }
}

impl TryFrom<u32> for EscrowError {
    type Error = ProgramError;
    fn try_from(error: u32) -> Result<Self, Self::Error> {
        match error {
            0 => Ok(EscrowError::NotSigner),
            1 => Ok(EscrowError::InvalidOwner),
            2 => Ok(EscrowError::InvalidAccountData),
            3 => Ok(EscrowError::InvalidAddress),
            _ => Err(ProgramError::InvalidArgument),
        }
    }
}

impl ToStr for EscrowError {
    fn to_str<E>(&self) -> &'static str {
        match self {
            EscrowError::NotSigner => "Error: Not the signer of the transaction",
            EscrowError::InvalidOwner => "Error: Invalid account owner",
            EscrowError::InvalidAccountData => "Error: Invalid account data",
            EscrowError::InvalidAddress => "Error: Invalid address",
        }
    }
}