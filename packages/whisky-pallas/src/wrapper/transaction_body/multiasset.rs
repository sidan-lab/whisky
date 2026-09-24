use std::{collections::BTreeMap, str::FromStr};

use pallas::{
    codec::utils::{NonZeroInt, PositiveCoin},
    ledger::primitives::{conway::Multiasset as PallasMultiasset, AssetName, PolicyId},
};
use whisky_common::WError;

#[derive(Debug, PartialEq, Clone)]
pub struct MultiassetPositiveCoin {
    pub inner: PallasMultiasset<PositiveCoin>,
}

impl MultiassetPositiveCoin {
    pub fn new(multiasset: Vec<(String, Vec<(String, u64)>)>) -> Result<Self, WError> {
        let mut policy_map: BTreeMap<PolicyId, BTreeMap<AssetName, PositiveCoin>> = BTreeMap::new();

        for (policy_id_str, assets) in multiasset {
            let policy_id = PolicyId::from_str(&policy_id_str)
                .map_err(|_| WError::new("MultiassetPositiveCoin::new", "Invalid PolicyId"))?;

            let mut asset_map: BTreeMap<AssetName, PositiveCoin> = BTreeMap::new();
            for (asset_name_str, amount) in assets {
                let asset_name = AssetName::from_str(&asset_name_str)
                    .map_err(|_| WError::new("MultiassetPositiveCoin::new", "Invalid AssetName"))?;
                asset_map.insert(
                    asset_name,
                    PositiveCoin::try_from(amount).map_err(|_| {
                        WError::new("MultiassetPositiveCoin::new", "Invalid amount")
                    })?,
                );
            }

            // Merge, never replace: one policy can appear in `multiasset` more
            // than once, so inserting the map whole drops the names already
            // recorded for that policy.
            policy_map.entry(policy_id).or_default().extend(asset_map);
        }
        Ok(MultiassetPositiveCoin { inner: policy_map })
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct MultiassetNonZeroInt {
    pub inner: PallasMultiasset<NonZeroInt>,
}

impl MultiassetNonZeroInt {
    pub fn new(multiasset: Vec<(String, Vec<(String, i64)>)>) -> Result<Self, WError> {
        let mut policy_map: BTreeMap<PolicyId, BTreeMap<AssetName, NonZeroInt>> = BTreeMap::new();

        for (policy_id_str, assets) in multiasset {
            let policy_id = PolicyId::from_str(&policy_id_str).map_err(|_| {
                WError::new("WhiskyPallas - MultiassetNonZeroInt", "Invalid PolicyId")
            })?;

            let mut asset_map: BTreeMap<AssetName, NonZeroInt> = BTreeMap::new();
            for (asset_name_str, amount) in assets {
                let asset_name = AssetName::from_str(&asset_name_str).map_err(|_| {
                    WError::new("WhiskyPallas - MultiassetNonZeroInt", "Invalid AssetName")
                })?;
                asset_map.insert(
                    asset_name,
                    NonZeroInt::try_from(amount).map_err(|_| {
                        WError::new("WhiskyPallas - MultiassetNonZeroInt", "Invalid amount")
                    })?,
                );
            }

            // Merge, never replace: see `MultiassetPositiveCoin::new`.
            policy_map.entry(policy_id).or_default().extend(asset_map);
        }
        Ok(MultiassetNonZeroInt { inner: policy_map })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POLICY: &str = "665b33b752eceeae9b5fa77efcaba1341e847dfe2941a8f384264b87";
    const OTHER_POLICY: &str = "2c7d729c70de0d2d6f093dfee86f48edbea1dfce167cdeb79ecb8d19";
    const NAME_A: &str = "460e60cdb65905cfc667ee3606849104c119e5f8aa3a55db86e5f5dff41c1d39";
    const NAME_B: &str = "8e7beff1a0a1058b9e3ea38e10096103ec16f1ebdf847e62fb61edab7fcc98be";

    /// `convert_value` emits one `(policy, [one asset])` entry per asset, so a
    /// value holding several names under one policy arrives here as repeated
    /// entries for that policy. Every name must survive.
    ///
    /// Replacing rather than merging kept only the last name, which balances on
    /// lovelace and is rejected by the ledger as `ValueNotConservedUTxO`.
    #[test]
    fn repeated_policy_entries_keep_every_asset_name() {
        let ma = MultiassetPositiveCoin::new(vec![
            (POLICY.to_string(), vec![(NAME_A.to_string(), 1)]),
            (POLICY.to_string(), vec![(NAME_B.to_string(), 1)]),
            (OTHER_POLICY.to_string(), vec![("66534154".to_string(), 42)]),
        ])
        .expect("valid multiasset");

        let policies: Vec<_> = ma.inner.iter().collect();
        assert_eq!(policies.len(), 2, "two distinct policies");
        let names = ma
            .inner
            .iter()
            .find(|(p, _)| p.to_string() == POLICY)
            .expect("the repeated policy is present")
            .1;
        assert_eq!(names.len(), 2, "both asset names of the policy survive");
    }

    /// Mints have the same shape and the same hazard: several names minted
    /// under one policy arrive as repeated entries.
    #[test]
    fn repeated_policy_entries_keep_every_minted_asset_name() {
        let ma = MultiassetNonZeroInt::new(vec![
            (POLICY.to_string(), vec![(NAME_A.to_string(), 1)]),
            (POLICY.to_string(), vec![(NAME_B.to_string(), -1)]),
        ])
        .expect("valid multiasset");

        let names = ma
            .inner
            .iter()
            .find(|(p, _)| p.to_string() == POLICY)
            .expect("the repeated policy is present")
            .1;
        assert_eq!(names.len(), 2, "a mint and a burn under one policy coexist");
    }
}
