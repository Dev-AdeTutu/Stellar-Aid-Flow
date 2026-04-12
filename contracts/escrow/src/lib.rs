//! Stellar AidFlow — Escrow Smart Contract
//!
//! Handles conditional, milestone-based fund disbursement for aid campaigns.

#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, token, Address, Env, String, Vec,
};

// ── Storage Keys ────────────────────────────────────────────────────────────

#[contracttype]
pub enum DataKey {
    Campaign(u64),
    CampaignCount,
}

// ── Data Types ───────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone)]
pub struct Milestone {
    pub description: String,
    pub amount: i128,
    pub completed: bool,
}

#[contracttype]
#[derive(Clone)]
pub struct Campaign {
    pub id: u64,
    pub ngo: Address,
    pub donor: Address,
    pub token: Address,
    pub total_amount: i128,
    pub released_amount: i128,
    pub milestones: Vec<Milestone>,
    pub active: bool,
}

// ── Contract ─────────────────────────────────────────────────────────────────

#[contract]
pub struct EscrowContract;

#[contractimpl]
impl EscrowContract {
    /// Create a new aid campaign with milestones.
    /// Donor must have approved this contract to spend `total_amount` of `token`.
    pub fn create_campaign(
        env: Env,
        donor: Address,
        ngo: Address,
        token: Address,
        total_amount: i128,
        milestones: Vec<Milestone>,
    ) -> u64 {
        donor.require_auth();

        // Transfer funds into escrow
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&donor, &env.current_contract_address(), &total_amount);

        let count: u64 = env.storage().instance().get(&DataKey::CampaignCount).unwrap_or(0);
        let id = count + 1;

        let campaign = Campaign {
            id,
            ngo: ngo.clone(),
            donor: donor.clone(),
            token,
            total_amount,
            released_amount: 0,
            milestones,
            active: true,
        };

        env.storage().instance().set(&DataKey::Campaign(id), &campaign);
        env.storage().instance().set(&DataKey::CampaignCount, &id);

        id
    }

    /// NGO marks a milestone as complete; funds are released automatically.
    pub fn complete_milestone(env: Env, campaign_id: u64, milestone_index: u32) {
        let mut campaign: Campaign = env
            .storage()
            .instance()
            .get(&DataKey::Campaign(campaign_id))
            .expect("Campaign not found");

        campaign.ngo.require_auth();
        assert!(campaign.active, "Campaign is not active");

        let mut milestones = campaign.milestones.clone();
        let mut milestone = milestones.get(milestone_index).expect("Milestone not found");
        assert!(!milestone.completed, "Milestone already completed");

        // Mark complete and release funds
        milestone.completed = true;
        milestones.set(milestone_index, milestone.clone());
        campaign.milestones = milestones;
        campaign.released_amount += milestone.amount;

        let token_client = token::Client::new(&env, &campaign.token);
        token_client.transfer(
            &env.current_contract_address(),
            &campaign.ngo,
            &milestone.amount,
        );

        // Close campaign if fully disbursed
        if campaign.released_amount >= campaign.total_amount {
            campaign.active = false;
        }

        env.storage().instance().set(&DataKey::Campaign(campaign_id), &campaign);
    }

    /// Donor can reclaim undisbursed funds if campaign is cancelled.
    pub fn cancel_campaign(env: Env, campaign_id: u64) {
        let mut campaign: Campaign = env
            .storage()
            .instance()
            .get(&DataKey::Campaign(campaign_id))
            .expect("Campaign not found");

        campaign.donor.require_auth();
        assert!(campaign.active, "Campaign already closed");

        let remaining = campaign.total_amount - campaign.released_amount;
        if remaining > 0 {
            let token_client = token::Client::new(&env, &campaign.token);
            token_client.transfer(
                &env.current_contract_address(),
                &campaign.donor,
                &remaining,
            );
        }

        campaign.active = false;
        env.storage().instance().set(&DataKey::Campaign(campaign_id), &campaign);
    }

    /// Read campaign details.
    pub fn get_campaign(env: Env, campaign_id: u64) -> Campaign {
        env.storage()
            .instance()
            .get(&DataKey::Campaign(campaign_id))
            .expect("Campaign not found")
    }
}
