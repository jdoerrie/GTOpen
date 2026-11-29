//! Stepped rake tables (`TreeConfig::rake_steps`) on heads-up postflop spots.

use std::sync::Arc;

use solver::{
    rake::RakeSteps,
    tree::{parse_sizes, StreetSizing, TreeConfig},
    Solver, Spot, SpotConfig,
};

fn sizing(bet: &str, raise: &str) -> StreetSizing {
    StreetSizing {
        bet: parse_sizes(bet).unwrap(),
        raise: parse_sizes(raise).unwrap(),
        donk: vec![],
    }
}

/// A river spot whose every terminal pot is at least 360.
fn river(rake_pct: f64, rake_cap: f64, rake_steps: Option<RakeSteps>) -> SpotConfig {
    SpotConfig {
        board: "9s7h4dKcQh".to_string(),
        range_oop: "AA,KK,QQ,JJ,TT,99,AK,KQs,AQs,JTs,T8s,65s".to_string(),
        range_ip: "TT,99,88,KQ,KJ,KT,Q9s,QJs,T9s,A9s,87s".to_string(),
        tree: TreeConfig {
            starting_pot: 360.0,
            effective_stack: 525.0,
            rake_pct,
            rake_cap,
            rake_steps,
            oop: [sizing("50", "a"), sizing("50", "a"), sizing("33 55 100", "a")],
            ip: [sizing("50", "a"), sizing("50", "a"), sizing("55 100", "a")],
            add_allin: true,
            ..Default::default()
        },
    }
}

fn solve(config: SpotConfig, iters: usize) -> Solver {
    let mut s = Solver::new(Arc::new(Spot::new(config).unwrap()));
    for _ in 0..iters {
        s.iterate();
    }
    s
}

fn root_strategies(s: &Solver) -> Vec<f32> {
    let v = s.node_view(&[]).unwrap();
    v.players[0].hands.iter().flat_map(|h| h.strategy.clone().unwrap_or_default()).collect()
}

/// A one-row table that charges a flat 15 on every pot must solve exactly
/// like a percentage whose cap (15) binds on every pot in the tree.
#[test]
fn flat_table_matches_a_binding_cap() {
    let capped = solve(river(0.9, 15.0, None), 150);
    let table = solve(river(0.0, 0.0, Some(RakeSteps(vec![[300.0, 15.0]]))), 150);
    assert_eq!(root_strategies(&capped), root_strategies(&table));
    assert!((capped.exploitability() - table.exploitability()).abs() < 1e-9);
}

/// The table replaces the percent rake: with a table set, rake_pct/rake_cap
/// are ignored.
#[test]
fn table_overrides_percent_and_cap() {
    let a = solve(river(0.0, 0.0, Some(RakeSteps(vec![[300.0, 15.0]]))), 100);
    let b = solve(river(0.05, 40.0, Some(RakeSteps(vec![[300.0, 15.0]]))), 100);
    assert_eq!(root_strategies(&a), root_strategies(&b));
}

/// A table that charges nothing on these pots solves like no rake at all,
/// and a real table changes the solution.
#[test]
fn table_below_the_pots_is_no_rake_and_a_real_table_matters() {
    let none = solve(river(0.0, 0.0, None), 150);
    let tiny = solve(river(0.0, 0.0, Some(RakeSteps(vec![[10_000.0, 50.0]]))), 150);
    assert_eq!(root_strategies(&none), root_strategies(&tiny));
    let zurich = RakeSteps(vec![
        [50.0, 5.0],
        [200.0, 10.0],
        [300.0, 15.0],
        [500.0, 20.0],
        [700.0, 25.0],
        [1000.0, 30.0],
        [2000.0, 40.0],
        [4000.0, 50.0],
    ]);
    let raked = solve(river(0.0, 0.0, Some(zurich)), 150);
    assert_ne!(root_strategies(&none), root_strategies(&raked));
}

/// A malformed table is a build error, not a silently odd game.
#[test]
fn malformed_table_is_a_build_error() {
    let err = Spot::new(river(0.0, 0.0, Some(RakeSteps(vec![[50.0, 5.0], [40.0, 10.0]]))))
        .err()
        .expect("expected a build error");
    assert!(err.contains("rake_steps"), "error should name rake_steps: {err}");
}
