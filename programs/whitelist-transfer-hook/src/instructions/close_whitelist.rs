use anchor_lang::prelude::*;

use crate::state::{Whitelist, WhitelistConfig};

#[derive(Accounts)]
pub struct CloseWhitelist<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    /// CHECK: user account
    pub user: UncheckedAccount<'info>,

    #[account(
        seeds = [b"whitelist_config"],
        bump = whitelist_config.bump,
        constraint = whitelist_config.admin.key() == admin.key()
    )]
    pub whitelist_config: Account<'info, WhitelistConfig>,

    #[account(
        mut,
        close = admin,
        seeds=[b"whitelist",whitelist_config.key().as_ref(),user.key().as_ref()],
        bump = whitelist.bump
    )]
    pub whitelist: Account<'info, Whitelist>,

    pub system_program: Program<'info, System>,
}

impl<'info> CloseWhitelist<'info> {
    pub fn close_whitelist(&mut self) -> Result<()> {
        Ok(())
    }
}
