use num_bigint::BigInt;
use num_traits::Zero;
use std::collections::HashMap;
use std::sync::RwLock;

/// ERC20 token implementation
pub struct ERC20 {
    name: String,
    symbol: String,
    decimals: u8,
    total_supply: RwLock<BigInt>,
    balances: RwLock<HashMap<String, BigInt>>,
    allowances: RwLock<HashMap<String, HashMap<String, BigInt>>>,
}

impl ERC20 {
    /// Creates a new ERC20 token with the given parameters
    pub fn new(name: String, symbol: String, decimals: u8, initial_supply: BigInt) -> Self {
        let mut balances = HashMap::new();
        balances.insert("owner".to_string(), initial_supply.clone());

        ERC20 {
            name,
            symbol,
            decimals,
            total_supply: RwLock::new(initial_supply),
            balances: RwLock::new(balances),
            allowances: RwLock::new(HashMap::new()),
        }
    }

    /// Returns the token name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the token symbol
    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    /// Returns the number of decimals
    pub fn decimals(&self) -> u8 {
        self.decimals
    }

    /// Returns the total supply
    pub fn total_supply(&self) -> BigInt {
        self.total_supply.read().unwrap().clone()
    }

    /// Returns the balance of the given account
    pub fn balance_of(&self, account: &str) -> BigInt {
        let balances = self.balances.read().unwrap();
        balances.get(account).cloned().unwrap_or_else(BigInt::zero)
    }

    /// Returns the allowance of spender for owner's tokens
    pub fn allowance(&self, owner: &str, spender: &str) -> BigInt {
        let allowances = self.allowances.read().unwrap();
        allowances
            .get(owner)
            .and_then(|spenders| spenders.get(spender))
            .cloned()
            .unwrap_or_else(BigInt::zero)
    }

    /// Transfers tokens from one account to another
    pub fn transfer(&self, from: &str, to: &str, amount: &BigInt) -> Result<(), String> {
        let mut balances = self.balances.write().unwrap();

        let from_balance = balances.get(from).cloned().unwrap_or_else(BigInt::zero);
        if from_balance < *amount {
            return Err("insufficient balance".to_string());
        }

        // Subtract from sender
        balances.insert(from.to_string(), from_balance - amount);

        // Add to recipient
        let to_balance = balances.get(to).cloned().unwrap_or_else(BigInt::zero);
        balances.insert(to.to_string(), to_balance + amount);

        Ok(())
    }

    /// Approves a spender to spend tokens on behalf of the owner
    pub fn approve(&self, owner: &str, spender: &str, amount: &BigInt) -> Result<(), String> {
        let mut allowances = self.allowances.write().unwrap();

        allowances
            .entry(owner.to_string())
            .or_insert_with(HashMap::new)
            .insert(spender.to_string(), amount.clone());

        Ok(())
    }

    /// Transfers tokens from one account to another using an allowance
    pub fn transfer_from(
        &self,
        from: &str,
        to: &str,
        spender: &str,
        amount: &BigInt,
    ) -> Result<(), String> {
        // Check allowance first
        {
            let allowances = self.allowances.read().unwrap();
            let allowed = allowances
                .get(from)
                .and_then(|spenders| spenders.get(spender))
                .cloned()
                .unwrap_or_else(BigInt::zero);

            if allowed < *amount {
                return Err("insufficient allowance".to_string());
            }
        }

        // Check balance
        {
            let balances = self.balances.read().unwrap();
            let from_balance = balances.get(from).cloned().unwrap_or_else(BigInt::zero);
            if from_balance < *amount {
                return Err("insufficient balance".to_string());
            }
        }

        // Update balances
        {
            let mut balances = self.balances.write().unwrap();
            let from_balance = balances.get(from).cloned().unwrap_or_else(BigInt::zero);
            balances.insert(from.to_string(), from_balance - amount);

            let to_balance = balances.get(to).cloned().unwrap_or_else(BigInt::zero);
            balances.insert(to.to_string(), to_balance + amount);
        }

        // Update allowance
        {
            let mut allowances = self.allowances.write().unwrap();
            if let Some(spenders) = allowances.get_mut(from) {
                if let Some(allowed) = spenders.get_mut(spender) {
                    *allowed = allowed.clone() - amount;
                }
            }
        }

        Ok(())
    }

    /// Mints new tokens to an account
    pub fn mint(&self, to: &str, amount: &BigInt) {
        let mut balances = self.balances.write().unwrap();
        let mut total_supply = self.total_supply.write().unwrap();

        let to_balance = balances.get(to).cloned().unwrap_or_else(BigInt::zero);
        balances.insert(to.to_string(), to_balance + amount);

        *total_supply = total_supply.clone() + amount;
    }

    /// Burns tokens from an account
    pub fn burn(&self, from: &str, amount: &BigInt) -> Result<(), String> {
        let mut balances = self.balances.write().unwrap();
        let mut total_supply = self.total_supply.write().unwrap();

        let from_balance = balances.get(from).cloned().unwrap_or_else(BigInt::zero);
        if from_balance < *amount {
            return Err("insufficient balance to burn".to_string());
        }

        balances.insert(from.to_string(), from_balance - amount);
        *total_supply = total_supply.clone() - amount;

        Ok(())
    }
}

fn main() {
    // Create a new ERC20 token
    let initial_supply = BigInt::from(1_000_000);
    let token = ERC20::new(
        "MyToken".to_string(),
        "MTK".to_string(),
        18,
        initial_supply,
    );

    println!("Token Name: {}", token.name());
    println!("Token Symbol: {}", token.symbol());
    println!("Token Decimals: {}", token.decimals());
    println!("Total Supply: {}", token.total_supply());
    println!("Owner Balance: {}", token.balance_of("owner"));

    // Transfer 100 tokens from owner to alice
    let amount = BigInt::from(100);
    match token.transfer("owner", "alice", &amount) {
        Ok(_) => println!("\nTransferred 100 tokens from owner to alice"),
        Err(e) => println!("Transfer failed: {}", e),
    }
    println!("Owner Balance: {}", token.balance_of("owner"));
    println!("Alice Balance: {}", token.balance_of("alice"));

    // Approve bob to spend 50 tokens from alice
    let approve_amount = BigInt::from(50);
    match token.approve("alice", "bob", &approve_amount) {
        Ok(_) => println!("\nAlice approved bob to spend 50 tokens"),
        Err(e) => println!("Approval failed: {}", e),
    }
    println!("Allowance (alice -> bob): {}", token.allowance("alice", "bob"));

    // Bob transfers 30 tokens from alice to charlie
    let transfer_amount = BigInt::from(30);
    match token.transfer_from("alice", "charlie", "bob", &transfer_amount) {
        Ok(_) => println!("\nBob transferred 30 tokens from alice to charlie"),
        Err(e) => println!("TransferFrom failed: {}", e),
    }
    println!("Alice Balance: {}", token.balance_of("alice"));
    println!("Charlie Balance: {}", token.balance_of("charlie"));
    println!("Remaining Allowance (alice -> bob): {}", token.allowance("alice", "bob"));

    // Mint 200 new tokens to alice
    let mint_amount = BigInt::from(200);
    token.mint("alice", &mint_amount);
    println!("\nMinted 200 tokens to alice");
    println!("Alice Balance: {}", token.balance_of("alice"));
    println!("Total Supply: {}", token.total_supply());

    // Burn 50 tokens from alice
    let burn_amount = BigInt::from(50);
    match token.burn("alice", &burn_amount) {
        Ok(_) => println!("\nBurned 50 tokens from alice"),
        Err(e) => println!("Burn failed: {}", e),
    }
    println!("Alice Balance: {}", token.balance_of("alice"));
    println!("Total Supply: {}", token.total_supply());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_token() -> ERC20 {
        ERC20::new(
            "TestToken".to_string(),
            "TT".to_string(),
            18,
            BigInt::from(1_000_000),
        )
    }

    #[test]
    fn test_new_erc20() {
        let token = create_token();
        assert_eq!(token.name(), "TestToken");
        assert_eq!(token.symbol(), "TT");
        assert_eq!(token.decimals(), 18);
        assert_eq!(token.total_supply(), BigInt::from(1_000_000));
        assert_eq!(token.balance_of("owner"), BigInt::from(1_000_000));
    }

    #[test]
    fn test_balance_of() {
        let token = create_token();
        assert_eq!(token.balance_of("owner"), BigInt::from(1_000_000));
        assert_eq!(token.balance_of("nonexistent"), BigInt::zero());
    }

    #[test]
    fn test_transfer() {
        let token = create_token();
        let result = token.transfer("owner", "alice", &BigInt::from(100));
        assert!(result.is_ok());
        assert_eq!(token.balance_of("owner"), BigInt::from(999_900));
        assert_eq!(token.balance_of("alice"), BigInt::from(100));
    }

    #[test]
    fn test_transfer_insufficient_balance() {
        let token = create_token();
        let result = token.transfer("owner", "alice", &BigInt::from(2_000_000));
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "insufficient balance");
    }

    #[test]
    fn test_approve() {
        let token = create_token();
        let result = token.approve("owner", "spender", &BigInt::from(100));
        assert!(result.is_ok());
        assert_eq!(token.allowance("owner", "spender"), BigInt::from(100));
    }

    #[test]
    fn test_allowance() {
        let token = create_token();
        assert_eq!(token.allowance("owner", "spender"), BigInt::zero());
        token.approve("owner", "spender", &BigInt::from(100)).unwrap();
        assert_eq!(token.allowance("owner", "spender"), BigInt::from(100));
    }

    #[test]
    fn test_transfer_from() {
        let token = create_token();
        token.transfer("owner", "alice", &BigInt::from(100)).unwrap();
        token.approve("alice", "bob", &BigInt::from(50)).unwrap();

        let result = token.transfer_from("alice", "charlie", "bob", &BigInt::from(30));
        assert!(result.is_ok());
        assert_eq!(token.balance_of("alice"), BigInt::from(70));
        assert_eq!(token.balance_of("charlie"), BigInt::from(30));
        assert_eq!(token.allowance("alice", "bob"), BigInt::from(20));
    }

    #[test]
    fn test_transfer_from_insufficient_allowance() {
        let token = create_token();
        token.transfer("owner", "alice", &BigInt::from(100)).unwrap();
        token.approve("alice", "bob", &BigInt::from(50)).unwrap();

        let result = token.transfer_from("alice", "charlie", "bob", &BigInt::from(60));
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "insufficient allowance");
    }

    #[test]
    fn test_transfer_from_no_approval() {
        let token = create_token();
        token.transfer("owner", "alice", &BigInt::from(100)).unwrap();

        let result = token.transfer_from("alice", "charlie", "bob", &BigInt::from(30));
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "insufficient allowance");
    }

    #[test]
    fn test_transfer_from_insufficient_balance() {
        let token = create_token();
        token.transfer("owner", "alice", &BigInt::from(100)).unwrap();
        token.approve("alice", "bob", &BigInt::from(200)).unwrap();

        let result = token.transfer_from("alice", "charlie", "bob", &BigInt::from(150));
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "insufficient balance");
    }

    #[test]
    fn test_mint() {
        let token = create_token();
        token.mint("alice", &BigInt::from(100));
        assert_eq!(token.balance_of("alice"), BigInt::from(100));
        assert_eq!(token.total_supply(), BigInt::from(1_000_100));
    }

    #[test]
    fn test_burn() {
        let token = create_token();
        let result = token.burn("owner", &BigInt::from(100));
        assert!(result.is_ok());
        assert_eq!(token.balance_of("owner"), BigInt::from(999_900));
        assert_eq!(token.total_supply(), BigInt::from(999_900));
    }

    #[test]
    fn test_burn_insufficient_balance() {
        let token = create_token();
        let result = token.burn("owner", &BigInt::from(2_000_000));
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "insufficient balance to burn");
    }

    #[test]
    fn test_burn_nonexistent_account() {
        let token = create_token();
        let result = token.burn("nonexistent", &BigInt::from(100));
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "insufficient balance to burn");
    }

    #[test]
    fn test_multiple_transfers() {
        let token = create_token();

        // Owner transfers to alice
        token.transfer("owner", "alice", &BigInt::from(500)).unwrap();
        assert_eq!(token.balance_of("owner"), BigInt::from(999_500));
        assert_eq!(token.balance_of("alice"), BigInt::from(500));

        // Alice transfers to bob
        token.transfer("alice", "bob", &BigInt::from(200)).unwrap();
        assert_eq!(token.balance_of("alice"), BigInt::from(300));
        assert_eq!(token.balance_of("bob"), BigInt::from(200));

        // Bob transfers to charlie
        token.transfer("bob", "charlie", &BigInt::from(100)).unwrap();
        assert_eq!(token.balance_of("bob"), BigInt::from(100));
        assert_eq!(token.balance_of("charlie"), BigInt::from(100));

        // Verify total supply unchanged
        assert_eq!(token.total_supply(), BigInt::from(1_000_000));
    }
}
