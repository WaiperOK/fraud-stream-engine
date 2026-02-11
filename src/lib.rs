#[derive(Debug, Clone)]
pub struct Transaction {
    pub account_id: String,
    pub amount: f64,
    pub country: String,
    pub hour: u8,
}

#[derive(Debug, Clone)]
pub struct AccountProfile {
    pub home_country: String,
    pub avg_amount: f64,
    pub tx_last_hour: u32,
}

pub fn risk_score(tx: &Transaction, profile: &AccountProfile) -> u32 {
    let mut score = 0;
    if tx.country != profile.home_country {
        score += 25;
    }
    if tx.amount > profile.avg_amount * 3.0 {
        score += 30;
    }
    if profile.tx_last_hour > 12 {
        score += 25;
    }
    if tx.hour <= 5 {
        score += 10;
    }
    score.min(100)
}

pub fn decision(score: u32) -> &'static str {
    if score >= 70 {
        "decline"
    } else if score >= 45 {
        "review"
    } else {
        "approve"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foreign_high_amount_is_declined() {
        let tx = Transaction {
            account_id: "a1".to_string(),
            amount: 900.0,
            country: "DE".to_string(),
            hour: 2,
        };
        let p = AccountProfile {
            home_country: "US".to_string(),
            avg_amount: 120.0,
            tx_last_hour: 15,
        };
        let score = risk_score(&tx, &p);
        assert!(score >= 70);
        assert_eq!(decision(score), "decline");
    }
}
