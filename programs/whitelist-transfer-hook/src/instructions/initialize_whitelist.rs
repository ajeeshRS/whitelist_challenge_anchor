use anchor_lang::prelude::*;

use crate::state::{Whitelist, WhitelistConfig};

#[derive(Accounts)]
pub struct InitializeWhitelist<'info> {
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
        init,
        payer=admin,
        space =8 + 32 + 1+ 32 + 1,
        seeds=[b"whitelist", whitelist_config.key().as_ref(), user.key().as_ref()],
        bump
    )]
    pub whitelist: Account<'info, Whitelist>,

    pub system_program: Program<'info, System>,
}

impl<'info> InitializeWhitelist<'info> {
    pub fn initialize_whitelist_for_user(&mut self,bumps: InitializeWhitelistBumps) -> Result<()> {
        self.whitelist.set_inner(Whitelist {
            user: self.user.key(),
            status: false,
            config: self.whitelist_config.key(),
            bump: bumps.whitelist,
        });
        Ok(())
    }
}
