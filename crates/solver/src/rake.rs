//! Stepped (table) rake: a fixed amount by pot size, the way many live
//! cardrooms post it ("pot 50+ pays 5, 200+ pays 10, ...").
//!
//! A table replaces the percent-and-cap rake wherever a config sets
//! `rake_steps`. Units follow the config it sits in: chips for postflop
//! spots, big blinds for the Preflop Lab.

use serde::{Deserialize, Serialize};

/// A posted rake table as `[from_pot, amount]` rows, thresholds ascending.
/// A pot of at least `from_pot` (and below the next row's threshold) pays
/// `amount`; a pot below the first threshold pays nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RakeSteps(pub Vec<[f64; 2]>);

impl RakeSteps {
    /// Check that the table is usable: at least one row, finite
    /// non-negative values, strictly increasing thresholds, amounts that
    /// never decrease and never exceed the pot they apply from.
    pub fn validate(&self) -> Result<(), String> {
        if self.0.is_empty() {
            return Err("rake_steps needs at least one [from_pot, amount] row".into());
        }
        let mut prev_from = f64::NEG_INFINITY;
        let mut prev_amount = 0.0;
        for (i, &[from, amount]) in self.0.iter().enumerate() {
            if !(from.is_finite() && amount.is_finite()) || from < 0.0 || amount < 0.0 {
                return Err(format!("rake_steps row {i}: values must be finite and >= 0"));
            }
            if from <= prev_from {
                return Err(format!("rake_steps row {i}: pot thresholds must increase"));
            }
            if amount < prev_amount {
                return Err(format!("rake_steps row {i}: amounts must not decrease"));
            }
            if amount > from {
                return Err(format!(
                    "rake_steps row {i}: rake {amount} is more than the pot {from} it applies from"
                ));
            }
            prev_from = from;
            prev_amount = amount;
        }
        Ok(())
    }

    /// The rake taken from a pot of `pot`.
    pub fn rake(&self, pot: f64) -> f64 {
        // A tolerance so a pot that is exactly on a threshold, give or take
        // float error from summing bets, pays that row.
        const EPS: f64 = 1e-9;
        let mut rake = 0.0;
        for &[from, amount] in &self.0 {
            if pot + EPS >= from {
                rake = amount;
            } else {
                break;
            }
        }
        rake
    }

    /// The largest amount in the table (the effective cap).
    pub fn max_rake(&self) -> f64 {
        self.0.last().map(|r| r[1]).unwrap_or(0.0)
    }

    /// The same table with thresholds and amounts multiplied by `factor`
    /// (e.g. CHF to big blinds).
    pub fn scaled(&self, factor: f64) -> RakeSteps {
        RakeSteps(self.0.iter().map(|&[f, a]| [f * factor, a * factor]).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zurich() -> RakeSteps {
        RakeSteps(vec![
            [50.0, 5.0],
            [200.0, 10.0],
            [300.0, 15.0],
            [500.0, 20.0],
            [700.0, 25.0],
            [1000.0, 30.0],
            [2000.0, 40.0],
            [4000.0, 50.0],
        ])
    }

    #[test]
    fn pays_the_row_the_pot_reaches() {
        let t = zurich();
        assert!(t.validate().is_ok());
        assert_eq!(t.rake(0.0), 0.0);
        assert_eq!(t.rake(49.99), 0.0);
        assert_eq!(t.rake(50.0), 5.0);
        assert_eq!(t.rake(199.0), 5.0);
        assert_eq!(t.rake(200.0), 10.0);
        assert_eq!(t.rake(360.0), 15.0);
        assert_eq!(t.rake(999.0), 25.0);
        assert_eq!(t.rake(1000.0), 30.0);
        assert_eq!(t.rake(10_000.0), 50.0);
        assert_eq!(t.max_rake(), 50.0);
    }

    #[test]
    fn a_threshold_reached_through_float_error_still_pays() {
        let t = zurich();
        assert_eq!(t.rake(0.1 + 0.2 + 199.7), 10.0);
    }

    #[test]
    fn scaling_converts_units() {
        let bb = zurich().scaled(1.0 / 5.0);
        assert_eq!(bb.rake(10.0), 1.0);
        assert_eq!(bb.rake(72.0), 3.0);
    }

    #[test]
    fn rejects_bad_tables() {
        assert!(RakeSteps(vec![]).validate().is_err());
        assert!(RakeSteps(vec![[50.0, 5.0], [50.0, 6.0]]).validate().is_err());
        assert!(RakeSteps(vec![[50.0, 5.0], [100.0, 4.0]]).validate().is_err());
        assert!(RakeSteps(vec![[10.0, 20.0]]).validate().is_err());
        assert!(RakeSteps(vec![[f64::NAN, 1.0]]).validate().is_err());
        assert!(RakeSteps(vec![[-1.0, 0.0]]).validate().is_err());
    }

    #[test]
    fn json_is_a_plain_list_of_pairs() {
        let t: RakeSteps = serde_json::from_str("[[50,5],[200,10]]").unwrap();
        assert_eq!(t, RakeSteps(vec![[50.0, 5.0], [200.0, 10.0]]));
        assert_eq!(serde_json::to_string(&t).unwrap(), "[[50.0,5.0],[200.0,10.0]]");
    }
}
