use anchor_lang::prelude::*;

use crate::state::{whitelist::Whitelist, WhitelistConfig};

#[derive(Accounts)]
pub struct WhitelistOperations<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    /// CHECK: user account
    pub user: UncheckedAccount<'info>,

    #[account(
        seeds = [b"whitelist_config"],
        bump = whitelist_config.bump
    )]
    pub whitelist_config: Account<'info, WhitelistConfig>,

    #[account(
        mut,
        seeds=[b"whitelist",whitelist_config.key().as_ref(),user.key().as_ref()],
        bump = whitelist.bump
    )]
    pub whitelist: Account<'info, Whitelist>,
}

impl<'info> WhitelistOperations<'info> {
    pub fn add_whitelist(&mut self) -> Result<()> {
        self.whitelist.status = true;
        Ok(())
    }

    pub fn remove_whitelist(&mut self) -> Result<()> {
        self.whitelist.status = false;
        Ok(())
    }
}