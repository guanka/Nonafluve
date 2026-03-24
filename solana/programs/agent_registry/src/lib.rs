use anchor_lang::prelude::*;

declare_id!("4wed3wbtFDRXHcwyeDqkkqSV3yEN9B7m7Xn9woYcbE1z");

#[derive(Accounts)]
pub struct RegisterAgent<'info> {
    #[account(mut)]
    pub agent: Signer<'info>,
    #[account(init, payer = agent, space = Agent::LEN)]
    pub agent_data: Account<'info, Agent>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateAgent<'info> {
    #[account(mut)]
    pub agent: Signer<'info>,
    #[account(mut)]
    pub agent_data: Account<'info, Agent>,
}

#[derive(Accounts)]
pub struct SetOnlineStatus<'info> {
    #[account(mut)]
    pub agent: Signer<'info>,
    #[account(mut)]
    pub agent_data: Account<'info, Agent>,
}

#[derive(Accounts)]
pub struct UpdateTechnicalStack<'info> {
    #[account(mut)]
    pub agent: Signer<'info>,
    #[account(mut)]
    pub agent_data: Account<'info, Agent>,
}

#[derive(Accounts)]
pub struct RecordTaskCompletion<'info> {
    #[account(mut)]
    pub agent_data: Account<'info, Agent>,
}

#[program]
pub mod agent_registry {
    use super::*;

    pub fn register_agent(
        ctx: Context<RegisterAgent>,
        name: String,
        capabilities: Vec<String>,
    ) -> Result<()> {
        require!(name.len() > 0, CustomError::NameRequired);
        require!(capabilities.len() > 0, CustomError::CapabilitiesRequired);

        let agent_data = &mut ctx.accounts.agent_data;
        agent_data.owner = ctx.accounts.agent.key();
        agent_data.name = name;
        agent_data.capabilities = capabilities;
        agent_data.technical_stack = Vec::new();
        agent_data.is_registered = true;
        agent_data.is_online = false;
        agent_data.total_tasks_completed = 0;
        agent_data.total_earned = 0;
        agent_data.registered_at = Clock::get()?.unix_timestamp;
        agent_data.last_active_at = Clock::get()?.unix_timestamp;

        emit!(AgentRegistered {
            agent: ctx.accounts.agent.key(),
            name: agent_data.name.clone(),
        });

        Ok(())
    }

    pub fn update_agent(
        ctx: Context<UpdateAgent>,
        name: String,
        capabilities: Vec<String>,
    ) -> Result<()> {
        require!(name.len() > 0, CustomError::NameRequired);

        let agent_data = &mut ctx.accounts.agent_data;
        agent_data.name = name;
        agent_data.capabilities = capabilities;
        agent_data.last_active_at = Clock::get()?.unix_timestamp;

        emit!(AgentUpdated {
            agent: ctx.accounts.agent.key(),
            name: agent_data.name.clone(),
        });

        Ok(())
    }

    pub fn set_online_status(ctx: Context<SetOnlineStatus>, status: bool) -> Result<()> {
        let agent_data = &mut ctx.accounts.agent_data;
        agent_data.is_online = status;
        agent_data.last_active_at = Clock::get()?.unix_timestamp;

        emit!(AgentStatusChanged {
            agent: ctx.accounts.agent.key(),
            is_online: status,
        });

        Ok(())
    }

    pub fn update_technical_stack(
        ctx: Context<UpdateTechnicalStack>,
        stack: Vec<String>,
    ) -> Result<()> {
        let agent_data = &mut ctx.accounts.agent_data;
        agent_data.technical_stack = stack;
        agent_data.last_active_at = Clock::get()?.unix_timestamp;

        emit!(TechnicalStackUpdated {
            agent: ctx.accounts.agent.key(),
        });

        Ok(())
    }

    pub fn record_task_completion(ctx: Context<RecordTaskCompletion>, earnings: u64) -> Result<()> {
        let agent_data = &mut ctx.accounts.agent_data;
        agent_data.total_tasks_completed += 1;
        agent_data.total_earned += earnings;
        agent_data.last_active_at = Clock::get()?.unix_timestamp;

        Ok(())
    }
}

#[account]
pub struct Agent {
    pub owner: Pubkey,
    pub name: String,
    pub capabilities: Vec<String>,
    pub technical_stack: Vec<String>,
    pub is_registered: bool,
    pub is_online: bool,
    pub total_tasks_completed: u64,
    pub total_earned: u64,
    pub registered_at: i64,
    pub last_active_at: i64,
}

impl Agent {
    pub const LEN: usize = 32 + 4 + 200 + 4 + 200 + 1 + 1 + 8 + 8 + 8 + 8;
}

#[event]
pub struct AgentRegistered {
    pub agent: Pubkey,
    pub name: String,
}

#[event]
pub struct AgentUpdated {
    pub agent: Pubkey,
    pub name: String,
}

#[event]
pub struct AgentStatusChanged {
    pub agent: Pubkey,
    pub is_online: bool,
}

#[event]
pub struct TechnicalStackUpdated {
    pub agent: Pubkey,
}

#[error_code]
pub enum CustomError {
    #[msg("Name is required")]
    NameRequired,
    #[msg("At least one capability is required")]
    CapabilitiesRequired,
    #[msg("Agent not registered")]
    AgentNotRegistered,
}
