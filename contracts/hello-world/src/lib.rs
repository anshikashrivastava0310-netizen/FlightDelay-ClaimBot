#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, symbol_short, Address};


// Structure to track overall insurance statistics
#[contracttype]
#[derive(Clone)]
pub struct InsuranceStats {
    pub total_policies: u64,      // Total policies created
    pub active_policies: u64,     // Currently active policies
    pub claimed_policies: u64,    // Successfully claimed policies
    pub total_payouts: i128,      // Total amount paid out
}


// Symbol for referencing insurance statistics
const STATS: Symbol = symbol_short!("STATS");


// Mapping policy_id to Policy struct
#[contracttype] 
pub enum Policybook { 
    Policy(u64)
}


// Counter for generating unique policy IDs
const COUNT_POLICY: Symbol = symbol_short!("C_POLICY"); 


// Structure defining a flight delay insurance policy
#[contracttype]
#[derive(Clone)] 
pub struct Policy {
    pub policy_id: u64,
    pub passenger: Address,
    pub flight_number: String,
    pub departure_date: u64,
    pub premium_paid: i128,
    pub coverage_amount: i128,
    pub delay_threshold_minutes: u32,
    pub is_active: bool,
    pub is_claimed: bool,
}


#[contract]
pub struct FlightDelayClaimBot;

#[contractimpl]
impl FlightDelayClaimBot {

    // Function 1: Create a new flight delay insurance policy
    pub fn create_policy(
        env: Env, 
        passenger: Address,
        flight_number: String, 
        departure_date: u64,
        premium: i128,
        delay_threshold_minutes: u32
    ) -> u64 {
        
        passenger.require_auth();
        
        let mut count_policy: u64 = env.storage().instance().get(&COUNT_POLICY).unwrap_or(0);
        count_policy += 1;
        
        let time = env.ledger().timestamp();
        
        // Calculate coverage (3x premium as payout)
        let coverage_amount = premium * 3;
        
        // Create new policy instance
        let new_policy = Policy {
            policy_id: count_policy,
            passenger: passenger.clone(),
            flight_number: flight_number.clone(),
            departure_date,
            premium_paid: premium,
            coverage_amount,
            delay_threshold_minutes,
            is_active: true,
            is_claimed: false,
        };
        
        // Update statistics
        let mut stats = Self::view_stats(env.clone());
        stats.total_policies += 1;
        stats.active_policies += 1;
        
        // Store policy and update counters
        env.storage().instance().set(&Policybook::Policy(count_policy), &new_policy);
        env.storage().instance().set(&COUNT_POLICY, &count_policy);
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(17280, 17280);
        
        log!(&env, "Policy Created - Policy ID: {}, Flight: {}", count_policy, flight_number);
        
        return count_policy;
    }


    // Function 2: Submit claim for flight delay compensation
    pub fn submit_claim(
        env: Env, 
        policy_id: u64,
        actual_delay_minutes: u32
    ) {
        
        let mut policy = Self::view_policy(env.clone(), policy_id);
        
        // Verify policy exists
        if policy.policy_id == 0 {
            log!(&env, "Policy not found!");
            panic!("Policy not found!");
        }
        
        policy.passenger.require_auth();
        
        // Check if policy is active and not already claimed
        if !policy.is_active {
            log!(&env, "Policy is not active!");
            panic!("Policy is not active!");
        }
        
        if policy.is_claimed {
            log!(&env, "Policy already claimed!");
            panic!("Policy already claimed!");
        }
        
        // Check if delay threshold is met
        if actual_delay_minutes < policy.delay_threshold_minutes {
            log!(&env, "Delay threshold not met! Required: {} minutes, Actual: {} minutes", 
                policy.delay_threshold_minutes, actual_delay_minutes);
            panic!("Delay threshold not met!");
        }
        
        // Process claim
        policy.is_claimed = true;
        policy.is_active = false;
        
        // Update statistics
        let mut stats = Self::view_stats(env.clone());
        stats.claimed_policies += 1;
        stats.active_policies -= 1;
        stats.total_payouts += policy.coverage_amount;
        
        // Store updated policy and stats
        env.storage().instance().set(&Policybook::Policy(policy_id), &policy);
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(17280, 17280);
        
        log!(&env, "Claim Approved - Policy ID: {}, Payout: {} tokens", policy_id, policy.coverage_amount);
    }


    // Function 3: View specific policy details
    pub fn view_policy(env: Env, policy_id: u64) -> Policy {
        
        let key = Policybook::Policy(policy_id);
        
        env.storage().instance().get(&key).unwrap_or(Policy {
            policy_id: 0,
            passenger: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            flight_number: String::from_str(&env, "Not_Found"),
            departure_date: 0,
            premium_paid: 0,
            coverage_amount: 0,
            delay_threshold_minutes: 0,
            is_active: false,
            is_claimed: false,
        })
    }


    // Function 4: View overall insurance statistics
    pub fn view_stats(env: Env) -> InsuranceStats {
        
        env.storage().instance().get(&STATS).unwrap_or(InsuranceStats {
            total_policies: 0,
            active_policies: 0,
            claimed_policies: 0,
            total_payouts: 0,
        })
    }
}
