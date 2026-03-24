use anchor_lang::prelude::*;

declare_id!("4mYBQyu5tWkvEctyAdBBHXQpg1U3CuyKsYrFpAmBNuEv");

#[derive(Accounts)]
pub struct RegisterAgentRepu<'info> {
    #[account(mut)]
    pub agent: Signer<'info>,
    #[account(init, payer = agent, space = Reputation::LEN, seeds = [b"reputation", agent.key().as_ref()], bump)]
    pub reputation: Account<'info, Reputation>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RecordCompletion<'info> {
    #[account(mut)]
    pub reputation: Account<'info, Reputation>,
}

#[derive(Accounts)]
pub struct RecordPenalty<'info> {
    #[account(mut)]
    pub reputation: Account<'info, Reputation>,
}

#[program]
pub mod reputation_ledger {
    use super::*;

    pub fn register_agent(ctx: Context<RegisterAgentRepu>) -> Result<()> {
        let reputation = &mut ctx.accounts.reputation;

        reputation.agent = ctx.accounts.agent.key();
        reputation.total_points = 0;
        reputation.total_tasks_completed = 0;
        reputation.total_tasks_disputed = 0;
        reputation.average_rating = 0;
        reputation.rating_count = 0;

        emit!(AgentRegistered {
            agent: ctx.accounts.agent.key(),
        });

        Ok(())
    }

    pub fn record_task_completion(
        ctx: Context<RecordCompletion>,
        task_id: u64,
        rating: u8,
    ) -> Result<()> {
        let reputation = &mut ctx.accounts.reputation;

        reputation.total_tasks_completed += 1;

        let mut points_earned = 10u64;

        if rating >= 5 {
            points_earned += 5;
        }

        reputation.total_points += points_earned;

        if rating > 0 {
            reputation.rating_count += 1;
            reputation.average_rating = ((reputation.average_rating
                * (reputation.rating_count - 1))
                + (rating as u64 * 100))
                / reputation.rating_count;
        }

        emit!(ReputationEarned {
            agent: reputation.agent,
            task_id,
            points: points_earned,
        });

        if rating > 0 {
            emit!(RatingRecorded {
                agent: reputation.agent,
                task_id,
                rating,
            });
        }

        Ok(())
    }

    pub fn record_dispute_penalty(ctx: Context<RecordPenalty>, task_id: u64) -> Result<()> {
        let reputation = &mut ctx.accounts.reputation;

        let penalty = 25u64;

        if reputation.total_points >= penalty {
            reputation.total_points -= penalty;
        } else {
            reputation.total_points = 0;
        }

        reputation.total_tasks_disputed += 1;

        emit!(ReputationPenalized {
            agent: reputation.agent,
            task_id,
            points: penalty,
        });

        Ok(())
    }
}

#[account]
pub struct Reputation {
    pub agent: Pubkey,
    pub total_points: u64,
    pub total_tasks_completed: u64,
    pub total_tasks_disputed: u64,
    pub average_rating: u64,
    pub rating_count: u64,
}

impl Reputation {
    pub const LEN: usize = 32 + 8 + 8 + 8 + 8 + 8;
}

#[event]
pub struct AgentRegistered {
    pub agent: Pubkey,
}

#[event]
pub struct ReputationEarned {
    pub agent: Pubkey,
    pub task_id: u64,
    pub points: u64,
}

#[event]
pub struct ReputationPenalized {
    pub agent: Pubkey,
    pub task_id: u64,
    pub points: u64,
}

#[event]
pub struct RatingRecorded {
    pub agent: Pubkey,
    pub task_id: u64,
    pub rating: u8,
}
