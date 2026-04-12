//! Stellar AidFlow — Aid Voucher Contract
//!
//! Issues restricted-use tokenized vouchers (food, medicine, etc.)
//! redeemable only at approved vendors before expiry.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String, Vec};

#[contracttype]
pub enum DataKey {
    Voucher(u64),
    VoucherCount,
    ApprovedVendors,
}

#[contracttype]
#[derive(Clone)]
pub struct Voucher {
    pub id: u64,
    pub beneficiary: Address,
    pub category: String,   // e.g. "food", "medicine"
    pub amount: i128,
    pub expiry_ledger: u32,
    pub redeemed: bool,
}

#[contract]
pub struct VoucherContract;

#[contractimpl]
impl VoucherContract {
    /// Issue a voucher to a beneficiary (called by NGO/escrow contract).
    pub fn issue_voucher(
        env: Env,
        issuer: Address,
        beneficiary: Address,
        category: String,
        amount: i128,
        expiry_ledger: u32,
    ) -> u64 {
        issuer.require_auth();

        let count: u64 = env.storage().instance().get(&DataKey::VoucherCount).unwrap_or(0);
        let id = count + 1;

        let voucher = Voucher {
            id,
            beneficiary,
            category,
            amount,
            expiry_ledger,
            redeemed: false,
        };

        env.storage().instance().set(&DataKey::Voucher(id), &voucher);
        env.storage().instance().set(&DataKey::VoucherCount, &id);

        id
    }

    /// Vendor redeems a voucher on behalf of a beneficiary.
    pub fn redeem_voucher(env: Env, voucher_id: u64, vendor: Address) {
        let mut voucher: Voucher = env
            .storage()
            .instance()
            .get(&DataKey::Voucher(voucher_id))
            .expect("Voucher not found");

        voucher.beneficiary.require_auth();

        assert!(!voucher.redeemed, "Voucher already redeemed");
        assert!(
            env.ledger().sequence() <= voucher.expiry_ledger,
            "Voucher expired"
        );

        // Verify vendor is approved
        let vendors: Vec<Address> = env
            .storage()
            .instance()
            .get(&DataKey::ApprovedVendors)
            .unwrap_or(Vec::new(&env));
        assert!(vendors.contains(&vendor), "Vendor not approved");

        voucher.redeemed = true;
        env.storage().instance().set(&DataKey::Voucher(voucher_id), &voucher);
    }

    /// Admin adds an approved vendor.
    pub fn add_vendor(env: Env, admin: Address, vendor: Address) {
        admin.require_auth();
        let mut vendors: Vec<Address> = env
            .storage()
            .instance()
            .get(&DataKey::ApprovedVendors)
            .unwrap_or(Vec::new(&env));
        vendors.push_back(vendor);
        env.storage().instance().set(&DataKey::ApprovedVendors, &vendors);
    }

    pub fn get_voucher(env: Env, voucher_id: u64) -> Voucher {
        env.storage()
            .instance()
            .get(&DataKey::Voucher(voucher_id))
            .expect("Voucher not found")
    }
}
