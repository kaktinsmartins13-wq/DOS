// Mirror of edge/worker/rewards.js MENU. Keep the two in sync: the test
// plan.test.mjs reads this file and fails if the lists drift.
//
// (code, display name) pairs, in menu order.

pub const REWARDS: &[(&str, &str)] = &[
    ("glados", "$GLaDOS"),
    ("nvda", "NVIDIA"),
    ("spcx", "SpaceX"),
    ("googl", "Alphabet"),
    ("amzn", "Amazon"),
    ("gme", "GameStop"),
    ("spy", "S&P 500"),
    ("chips", "Chips & hardware"),
    ("os", "Operating systems"),
    ("index", "Index"),
    ("metals", "Metals & commodities"),
];
