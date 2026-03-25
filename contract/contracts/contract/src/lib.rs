#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, Env, Symbol, Vec, Map, Address,
};

// ==========================
// DATA STRUCTURES
// ==========================

#[derive(Clone)]
#[contracttype]
pub struct Candidate {
    pub name: Symbol,
    pub vote_count: u32,
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    Candidates,
    Voted(Address),
    VotingOpen,
}

// ==========================
// CONTRACT
// ==========================

#[contract]
pub struct ScholarshipDAO;

#[contractimpl]
impl ScholarshipDAO {

    // Initialize contract with admin
    pub fn init(env: Env, admin: Address) {
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::VotingOpen, &true);

        let candidates: Vec<Candidate> = Vec::new(&env);
        env.storage().instance().set(&DataKey::Candidates, &candidates);
    }

    // Add candidate (only admin)
    pub fn add_candidate(env: Env, name: Symbol) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let mut candidates: Vec<Candidate> = env.storage().instance().get(&DataKey::Candidates).unwrap();

        let candidate = Candidate {
            name,
            vote_count: 0,
        };

        candidates.push_back(candidate);
        env.storage().instance().set(&DataKey::Candidates, &candidates);
    }

    // Vote for candidate
    pub fn vote(env: Env, voter: Address, index: u32) {
        voter.require_auth();

        let voting_open: bool = env.storage().instance().get(&DataKey::VotingOpen).unwrap();
        if !voting_open {
            panic!("Voting closed");
        }

        // Check if already voted
        let voted_key = DataKey::Voted(voter.clone());
        if env.storage().instance().has(&voted_key) {
            panic!("Already voted");
        }

        let mut candidates: Vec<Candidate> = env.storage().instance().get(&DataKey::Candidates).unwrap();

        if index >= candidates.len() {
            panic!("Invalid candidate");
        }

        let mut candidate = candidates.get(index).unwrap();
        candidate.vote_count += 1;

        candidates.set(index, candidate);

        env.storage().instance().set(&DataKey::Candidates, &candidates);

        // mark as voted
        env.storage().instance().set(&voted_key, &true);
    }

    // Close voting (admin only)
    pub fn close_voting(env: Env) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        env.storage().instance().set(&DataKey::VotingOpen, &false);
    }

    // Get all candidates
    pub fn get_candidates(env: Env) -> Vec<Candidate> {
        env.storage().instance().get(&DataKey::Candidates).unwrap()
    }

    // Get winner
    pub fn get_winner(env: Env) -> Symbol {
        let candidates: Vec<Candidate> = env.storage().instance().get(&DataKey::Candidates).unwrap();

        let mut max_votes = 0;
        let mut winner = Symbol::short("NONE");

        for i in 0..candidates.len() {
            let c = candidates.get(i).unwrap();
            if c.vote_count > max_votes {
                max_votes = c.vote_count;
                winner = c.name;
            }
        }

        winner
    }
}