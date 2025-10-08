use anchor_lang::prelude::*;

#[account]
pub struct WhitelistConfig {
    pub admin: Pubkey,
    pub bump: u8,
}

#[account]
pub struct Whitelist {
    pub user: Pubkey,
    pub status: bool,
    pub config: Pubkey,
    pub bump: u8,
}
