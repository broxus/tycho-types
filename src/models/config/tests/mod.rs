use super::*;
use crate::prelude::Boc;

#[cfg(not(feature = "tycho"))]
#[test]
fn simple_config() {
    use std::num::NonZeroU32;

    let data = Boc::decode(include_bytes!("simple_config.boc")).unwrap();
    let blockchain_config = data.parse::<BlockchainConfig>().unwrap();

    assert_eq!(
        blockchain_config.get::<ConfigParam0>().unwrap(),
        Some(HashBytes([0x55; 32]))
    );
    assert_eq!(
        blockchain_config.get::<ConfigParam1>().unwrap(),
        Some(HashBytes([0x33; 32]))
    );
    assert_eq!(
        blockchain_config.get::<ConfigParam2>().unwrap(),
        Some(HashBytes([0x00; 32]))
    );
    assert_eq!(blockchain_config.get::<ConfigParam3>().unwrap(), None);
    assert_eq!(blockchain_config.get::<ConfigParam4>().unwrap(), None);

    assert!(blockchain_config.get::<ConfigParam6>().unwrap().is_none());

    assert!(blockchain_config.get::<ConfigParam7>().unwrap().is_some());

    assert_eq!(
        blockchain_config.get::<ConfigParam8>().unwrap(),
        Some(GlobalVersion {
            version: 35,
            capabilities: 0x717ae.into(),
        })
    );

    let mandatory_params = blockchain_config.get::<ConfigParam9>().unwrap().unwrap();
    for param in mandatory_params.keys() {
        param.unwrap();
    }

    let critical_params = blockchain_config.get::<ConfigParam10>().unwrap().unwrap();
    for param in critical_params.keys() {
        param.unwrap();
    }

    blockchain_config.get::<ConfigParam11>().unwrap().unwrap();

    let workchains = blockchain_config.get::<ConfigParam12>().unwrap().unwrap();
    for entry in workchains.iter() {
        let (id, descr) = entry.unwrap();
        println!("{id}: {descr:#?}");
    }

    assert!(blockchain_config.get::<ConfigParam13>().unwrap().is_none());

    let reward = blockchain_config.get::<ConfigParam14>().unwrap().unwrap();
    println!("{reward:#?}");

    let timings = blockchain_config.get::<ConfigParam15>().unwrap().unwrap();
    assert_eq!(timings, ElectionTimings {
        validators_elected_for: 900,
        elections_start_before: 450,
        elections_end_before: 50,
        stake_held_for: 450,
    });

    let validator_count = blockchain_config.get::<ConfigParam16>().unwrap().unwrap();
    assert_eq!(validator_count, ValidatorCountParams {
        max_validators: 1000,
        max_main_validators: 100,
        min_validators: 13,
    });

    let validator_stakes = blockchain_config.get::<ConfigParam17>().unwrap().unwrap();
    assert_eq!(validator_stakes, ValidatorStakeParams {
        min_stake: Tokens::new(10000000000000),
        max_stake: Tokens::new(10000000000000000),
        min_total_stake: Tokens::new(100000000000000),
        max_stake_factor: 3 << 16,
    });

    let storage_prices = blockchain_config.get::<ConfigParam18>().unwrap().unwrap();
    for entry in storage_prices.iter() {
        let (i, entry) = entry.unwrap();
        println!("{i}: {entry:#?}");
    }

    let mc_prices = blockchain_config.get::<ConfigParam20>().unwrap().unwrap();
    assert_eq!(mc_prices, GasLimitsPrices {
        gas_price: 655360000,
        gas_limit: 1000000,
        special_gas_limit: 100000000,
        gas_credit: 10000,
        block_gas_limit: 10000000,
        freeze_due_limit: 100000000,
        delete_due_limit: 1000000000,
        flat_gas_limit: 1000,
        flat_gas_price: 10000000,
    });

    let sc_prices = blockchain_config.get::<ConfigParam21>().unwrap().unwrap();
    assert_eq!(sc_prices, GasLimitsPrices {
        gas_price: 6553600,
        gas_limit: 1000000,
        special_gas_limit: 100000000,
        gas_credit: 10000,
        block_gas_limit: 10000000,
        freeze_due_limit: 100000000,
        delete_due_limit: 1000000000,
        flat_gas_limit: 1000,
        flat_gas_price: 1000000,
    });

    let mc_limits = blockchain_config.get::<ConfigParam22>().unwrap().unwrap();
    assert_eq!(mc_limits, BlockLimits {
        bytes: BlockParamLimits {
            underload: 131072,
            soft_limit: 524288,
            hard_limit: 1048576,
        },
        gas: BlockParamLimits {
            underload: 900000,
            soft_limit: 1200000,
            hard_limit: 2000000,
        },
        lt_delta: BlockParamLimits {
            underload: 1000,
            soft_limit: 5000,
            hard_limit: 10000,
        },
    });

    let sc_limits = blockchain_config.get::<ConfigParam23>().unwrap().unwrap();
    assert_eq!(sc_limits, mc_limits);

    let mc_msg_fwd_prices = blockchain_config.get::<ConfigParam24>().unwrap().unwrap();
    assert_eq!(mc_msg_fwd_prices, MsgForwardPrices {
        lump_price: 10000000,
        bit_price: 655360000,
        cell_price: 65536000000,
        ihr_price_factor: 98304,
        first_frac: 21845,
        next_frac: 21845,
    });

    let sc_msg_fwd_prices = blockchain_config.get::<ConfigParam25>().unwrap().unwrap();
    assert_eq!(sc_msg_fwd_prices, MsgForwardPrices {
        lump_price: 100000,
        bit_price: 6553600,
        cell_price: 655360000,
        ihr_price_factor: 98304,
        first_frac: 21845,
        next_frac: 21845,
    });

    let catchain_config = blockchain_config.get::<ConfigParam28>().unwrap().unwrap();
    assert_eq!(catchain_config, CatchainConfig {
        isolate_mc_validators: false,
        shuffle_mc_validators: true,
        mc_catchain_lifetime: 250,
        shard_catchain_lifetime: 250,
        shard_validators_lifetime: 1000,
        shard_validators_num: 11,
    });

    let consensus_config = blockchain_config.get::<ConfigParam29>().unwrap().unwrap();
    assert_eq!(consensus_config, ConsensusConfig {
        new_catchain_ids: true,
        round_candidates: NonZeroU32::new(3).unwrap(),
        next_candidate_delay_ms: 2000,
        consensus_timeout_ms: 16000,
        fast_attempts: 3,
        attempt_duration: 8,
        catchain_max_deps: 4,
        max_block_bytes: 2097152,
        max_collated_bytes: 2097152,
    });

    assert!(blockchain_config.get::<ConfigParam30>().unwrap().is_none());

    let fundamental_smc = blockchain_config.get::<ConfigParam31>().unwrap().unwrap();
    for entry in fundamental_smc.keys() {
        let address = entry.unwrap();
        println!("{address}");
    }

    assert!(blockchain_config.get::<ConfigParam32>().unwrap().is_none());
    assert!(blockchain_config.get::<ConfigParam33>().unwrap().is_none());

    let current_validator_set = blockchain_config.get::<ConfigParam34>().unwrap().unwrap();
    println!("current_vset: {current_validator_set:#?}");

    assert!(blockchain_config.get::<ConfigParam35>().unwrap().is_none());
    assert!(blockchain_config.get::<ConfigParam36>().unwrap().is_none());
    assert!(blockchain_config.get::<ConfigParam37>().unwrap().is_none());
}

#[cfg(not(feature = "tycho"))]
#[test]
fn prod_config() {
    fn check_config(data: &[u8]) {
        let data = Boc::decode(data).unwrap();
        let config = data.parse::<BlockchainConfig>().unwrap();

        assert_eq!(config.get_elector_address().unwrap(), [0x33; 32]);
        assert_eq!(config.get_minter_address().unwrap(), [0x00; 32]);
        assert_eq!(config.get_fee_collector_address().unwrap(), [0x33; 32]);
        config.get_global_version().unwrap();

        let mandatory_params = config.get_mandatory_params().unwrap();
        let mandatory_params = mandatory_params
            .keys()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(mandatory_params, [
            0, 1, 9, 10, 12, 14, 15, 16, 17, 18, 20, 21, 22, 23, 24, 25, 28, 34
        ]);

        let critical_params = config.get_critical_params().unwrap();
        let critical_params = critical_params
            .keys()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(critical_params, [
            0, 1, 9, 10, 12, 14, 15, 16, 17, 32, 34, 36, 4294966295, 4294966296, 4294966297
        ]);

        let workchains = config.get_workchains().unwrap();
        for entry in workchains.iter() {
            entry.unwrap();
        }

        config.get_block_creation_rewards().unwrap();
        config.get_election_timings().unwrap();
        config.get_validator_count_params().unwrap();
        config.get_validator_stake_params().unwrap();

        let storage_prices = config.get_storage_prices().unwrap();
        for entry in storage_prices.iter() {
            entry.unwrap();
        }

        config.get_gas_prices(true).unwrap();
        config.get_gas_prices(false).unwrap();
        config.get_block_limits(true).unwrap();
        config.get_block_limits(false).unwrap();
        config.get_msg_forward_prices(true).unwrap();
        config.get_msg_forward_prices(false).unwrap();

        #[cfg(not(feature = "tycho"))]
        config.get_catchain_config().unwrap();
        #[cfg(feature = "tycho")]
        config.get_collation_config().unwrap();

        config.get_consensus_config().unwrap();

        let fundamental_addresses = config.get_fundamental_addresses().unwrap();
        for entry in fundamental_addresses.keys() {
            entry.unwrap();
        }

        assert!(config.contains_prev_validator_set().unwrap());
        config.contains_next_validator_set().unwrap();

        config.get_current_validator_set().unwrap();
    }

    // Some old config from the network beginning
    check_config(include_bytes!("old_config.boc"));

    // Current config
    check_config(include_bytes!("new_config.boc"));
}

#[test]
fn create_config() {
    let mut config = BlockchainConfig::new_empty(HashBytes([0x55; 32]));

    let prices = GasLimitsPrices {
        gas_price: 123,
        gas_limit: 321,
        special_gas_limit: 234,
        gas_credit: 432,
        block_gas_limit: 345,
        freeze_due_limit: 543,
        delete_due_limit: 456,
        flat_gas_limit: 654,
        flat_gas_price: 567,
    };
    config.set_gas_prices(false, &prices).unwrap();
    assert_eq!(config.get_gas_prices(false).unwrap(), prices);

    config.set::<ConfigParam0>(&HashBytes([0x55; 32])).unwrap();
    assert_eq!(
        config.get::<ConfigParam0>().unwrap(),
        Some(HashBytes([0x55; 32]))
    );
}

#[cfg(not(feature = "tycho"))]
#[test]
fn validator_subset() {
    use crate::boc::BocRepr;
    use crate::models::{ShardIdent, ShardStateUnsplit};

    let master_state =
        BocRepr::decode::<ShardStateUnsplit, _>(&include_bytes!("test_state_2_master.boc"))
            .unwrap();

    let mc_state_extra = master_state.load_custom().unwrap().unwrap();

    let new_session_seqno = mc_state_extra.validator_info.catchain_seqno;

    let cc_config = mc_state_extra.config.get_catchain_config().unwrap();

    let validator_set = mc_state_extra.config.get_current_validator_set().unwrap();

    let subset = validator_set
        .compute_subset(ShardIdent::new_full(0), &cc_config, new_session_seqno)
        .unwrap();

    let expected_list = vec![
        ValidatorDescription {
            public_key: "b3fe2cf2e598d9322cd61f7ae442c9318b8bcb6381d8f02f3af82743ce525e8c"
                .parse()
                .unwrap(),
            weight: 1,
            adnl_addr: None,
            mc_seqno_since: 0,
            prev_total_weight: 0,
        },
        ValidatorDescription {
            public_key: "56d25914d4c907af41044c079b37cbdd4e41d1cf9d01d56c57797dac60778e70"
                .parse()
                .unwrap(),
            weight: 1,
            adnl_addr: None,
            mc_seqno_since: 0,
            prev_total_weight: 0,
        },
        ValidatorDescription {
            public_key: "f62d4118e05d5fb57b37c17a4fc641a865c4133437cbfa35812cc5d1e6db85f1"
                .parse()
                .unwrap(),
            weight: 1,
            adnl_addr: None,
            mc_seqno_since: 0,
            prev_total_weight: 0,
        },
        ValidatorDescription {
            public_key: "2bb9f8277868dfb00800ead2fbed23921a33c2696717f6e41c43a78d14984374"
                .parse()
                .unwrap(),
            weight: 1,
            adnl_addr: None,
            mc_seqno_since: 0,
            prev_total_weight: 0,
        },
        ValidatorDescription {
            public_key: "45e7cc7a12af73baf6fd71041ce9ca09757a6dd7f7720eb683dde520dc19e90b"
                .parse()
                .unwrap(),
            weight: 1,
            adnl_addr: None,
            mc_seqno_since: 0,
            prev_total_weight: 0,
        },
        ValidatorDescription {
            public_key: "dad309ba273ef26449a9824a31136e0cfcb904e0b37f99123b5ad8cc61ff3c82"
                .parse()
                .unwrap(),
            weight: 1,
            adnl_addr: None,
            mc_seqno_since: 0,
            prev_total_weight: 0,
        },
        ValidatorDescription {
            public_key: "660c4725fd034e49b21f7a3980681da5cba999f24e7f9c7bd48ab8ca1e6c6477"
                .parse()
                .unwrap(),
            weight: 1,
            adnl_addr: None,
            mc_seqno_since: 0,
            prev_total_weight: 0,
        },
    ];
    let expected_hash_short = 730838627;

    assert_eq!(subset, (expected_list, expected_hash_short));
}

#[test]
fn validator_set_duplicate_key_validity() {
    use std::collections::BTreeSet;
    use std::num::NonZeroU16;

    const KEY_1: &str = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
    const KEY_2: &str = "b3fe2cf2e598d9322cd61f7ae442c9318b8bcb6381d8f02f3af82743ce525e8c";
    const KEY_3: &str = "56d25914d4c907af41044c079b37cbdd4e41d1cf9d01d56c57797dac60778e70";
    const KEY_4: &str = "f62d4118e05d5fb57b37c17a4fc641a865c4133437cbfa35812cc5d1e6db85f1";

    fn description(public_key: &str, weight: u64) -> ValidatorDescription {
        ValidatorDescription {
            public_key: public_key.parse().unwrap(),
            weight,
            adnl_addr: None,
            mc_seqno_since: 0,
            prev_total_weight: 0,
        }
    }

    fn set(list: Vec<ValidatorDescription>, total_weight: u64) -> ValidatorSet {
        ValidatorSet {
            utime_since: 1,
            utime_until: 2,
            main: NonZeroU16::new(list.len() as u16).unwrap(),
            total_weight,
            list,
        }
    }

    fn authenticated_roundtrip(value: &ValidatorSet) -> Cell {
        let encoded_cell = CellBuilder::build_from(value).expect("build validator-set cell");
        let expected_hash = *encoded_cell.repr_hash();
        let boc = Boc::encode(&encoded_cell);
        let decoded_cell = Boc::decode(&boc).expect("decode validator-set BOC");
        assert_eq!(*decoded_cell.repr_hash(), expected_hash);
        decoded_cell
    }

    let distinct = set(
        vec![
            description(KEY_1, 4),
            description(KEY_4, 1),
            description(KEY_2, 1),
            description(KEY_3, 1),
        ],
        7,
    );
    let distinct = ValidatorSet::validate_cell(&authenticated_roundtrip(&distinct))
        .expect("distinct validator keys must remain admissible");
    let (distinct_subset, _) = distinct
        .compute_mc_subset_indexed(0, false)
        .expect("distinct subset");
    assert_eq!(distinct_subset.len(), 4);
    assert_eq!(
        distinct_subset
            .iter()
            .map(|item| item.desc.public_key.0)
            .collect::<BTreeSet<_>>()
            .len(),
        4
    );

    let malformed_weight = set(
        vec![
            description(KEY_1, 4),
            description(KEY_4, 1),
            description(KEY_2, 1),
        ],
        7,
    );
    assert!(
        authenticated_roundtrip(&malformed_weight)
            .parse::<ValidatorSet>()
            .is_err(),
        "the existing serialized-total weight check must remain active"
    );

    let duplicate = set(
        vec![
            description(KEY_1, 4),
            description(KEY_1, 1),
            description(KEY_2, 1),
            description(KEY_3, 1),
        ],
        7,
    );
    let duplicate_cell = authenticated_roundtrip(&duplicate);
    assert!(duplicate_cell.parse::<ValidatorSet>().is_ok());
    assert!(ValidatorSet::validate_cell(&duplicate_cell).is_err());

    #[cfg(feature = "serde")]
    {
        let duplicate_json = serde_json::to_string(&duplicate).expect("serialize duplicate set");
        assert!(
            serde_json::from_str::<ValidatorSet>(&duplicate_json).is_ok(),
            "serde decoding retains upstream acceptance"
        );
    }
}

#[test]
fn validator_set_weak_key_validity() {
    use std::num::NonZeroU16;

    use crate::models::Signature;

    const IDENTITY: [u8; 32] = [
        1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ];
    const RFC_PUBLIC_KEY: &str = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
    const RFC_SIGNATURE: &str = concat!(
        "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155",
        "5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
    );

    fn description(public_key: [u8; 32]) -> ValidatorDescription {
        ValidatorDescription {
            public_key: HashBytes(public_key),
            weight: 1,
            adnl_addr: None,
            mc_seqno_since: 0,
            prev_total_weight: 0,
        }
    }

    fn set(public_key: [u8; 32]) -> ValidatorSet {
        ValidatorSet {
            utime_since: 1,
            utime_until: 2,
            main: NonZeroU16::MIN,
            total_weight: 1,
            list: vec![description(public_key)],
        }
    }

    fn authenticated_roundtrip(value: &ValidatorSet) -> Cell {
        let encoded_cell = CellBuilder::build_from(value).expect("build validator-set cell");
        let expected_hash = *encoded_cell.repr_hash();
        let boc = Boc::encode(&encoded_cell);
        let decoded_cell = Boc::decode(&boc).expect("decode validator-set BOC");
        assert_eq!(*decoded_cell.repr_hash(), expected_hash);
        decoded_cell
    }

    for weak_key in [IDENTITY, [0; 32]] {
        let weak_set = set(weak_key);
        let cell = authenticated_roundtrip(&weak_set);
        assert!(cell.parse::<ValidatorSet>().is_ok());
        assert!(ValidatorSet::validate_cell(&cell).is_err());

        #[cfg(feature = "serde")]
        {
            let json = serde_json::to_string(&weak_set).expect("serialize weak validator set");
            assert!(
                serde_json::from_str::<ValidatorSet>(&json).is_ok(),
                "serde decoding retains upstream acceptance"
            );
        }
    }

    let rfc_public_key: HashBytes = RFC_PUBLIC_KEY.parse().unwrap();
    let strong_set = set(rfc_public_key.0);
    authenticated_roundtrip(&strong_set)
        .parse::<ValidatorSet>()
        .expect("strong validator key must remain admissible");
    assert!(strong_set.validate().is_ok());

    let mut zero_weight = strong_set.clone();
    zero_weight.list[0].weight = 0;
    zero_weight.total_weight = 0;
    assert!(zero_weight.validate().is_err());

    let mut inconsistent_main = strong_set.clone();
    inconsistent_main.main = NonZeroU16::new(2).unwrap();
    assert!(inconsistent_main.validate().is_err());

    #[cfg(feature = "serde")]
    {
        let json = serde_json::to_string(&strong_set).expect("serialize strong validator set");
        serde_json::from_str::<ValidatorSet>(&json)
            .expect("serde strong validator key must remain admissible");
    }

    let mut forged_signature = [0; 64];
    forged_signature[..32].copy_from_slice(&IDENTITY);
    assert!(
        !description(IDENTITY).verify_signature(b"arbitrary-message", &Signature(forged_signature))
    );

    let mut rfc_signature = [0; 64];
    hex::decode_to_slice(RFC_SIGNATURE, &mut rfc_signature).unwrap();
    assert!(description(rfc_public_key.0).verify_signature(b"", &Signature(rfc_signature)));
}

#[test]
fn validator_set_validity_checks_dictionary_cardinality() {
    use crate::dict::build_dict_from_sorted_iter;

    let key = HashBytes(
        hex::decode("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
            .unwrap()
            .try_into()
            .unwrap(),
    );
    let description = ValidatorDescription {
        public_key: key,
        weight: 1,
        adnl_addr: None,
        mc_seqno_since: 0,
        prev_total_weight: 0,
    };
    let validators = build_dict_from_sorted_iter(
        [(0u16, &description), (1u16, &description)],
        Cell::empty_context(),
    )
    .unwrap();
    let mut builder = CellBuilder::new();
    builder.store_u8(0x12).unwrap();
    builder.store_u32(1).unwrap();
    builder.store_u32(2).unwrap();
    builder.store_u16(1).unwrap();
    builder.store_u16(1).unwrap();
    builder.store_u64(1).unwrap();
    validators
        .store_into(&mut builder, Cell::empty_context())
        .unwrap();
    let cell = builder.build().unwrap();
    assert!(cell.parse::<ValidatorSet>().is_ok());
    assert!(ValidatorSet::validate_cell(&cell).is_err());
}

#[cfg(all(feature = "serde", not(feature = "tycho")))]
#[test]
fn serde() {
    fn check_config(data: &[u8]) {
        let data = Boc::decode(data).unwrap();

        let original = data.parse::<BlockchainConfig>().unwrap();
        let json = serde_json::to_string_pretty(&original).unwrap();

        let parsed: BlockchainConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, original);
    }

    // Some old config from the network beginning
    check_config(include_bytes!("old_config.boc"));

    // Current config
    check_config(include_bytes!("new_config.boc"));
}

#[cfg(all(test, feature = "tycho"))]
mod consensus_config_test {
    use std::num::TryFromIntError;

    use super::*;

    #[test]
    fn tycho_consensus_config_from_file() {
        let account_data = Boc::decode_base64(include_bytes!("tycho_config.boc")).expect("base64");
        let dict = account_data.reference_cloned(0).expect("dict");
        let params = BlockchainConfigParams::from_raw(dict);
        let conf = params.get_consensus_config().expect("decode config");
        assert_eq!(conf, config().expect("config"));
    }

    #[test]
    fn tycho_consensus_config_serialization() {
        let conf = config().expect("config");

        let serialized_cell = CellBuilder::build_from(&conf).expect("serialize");
        let deserialized_conf = serialized_cell.parse::<ConsensusConfig>().expect("parse");

        assert_eq!(deserialized_conf, conf);
    }

    fn config() -> Result<ConsensusConfig, TryFromIntError> {
        Ok(ConsensusConfig {
            clock_skew_millis: 5000.try_into()?,
            payload_batch_bytes: 786432.try_into()?,
            sticky_anchors: 0,
            commit_history_rounds: 20.try_into()?,
            deduplicate_rounds: 140,
            max_consensus_lag_rounds: 210.try_into()?,
            payload_buffer_bytes: 52428800.try_into()?,
            broadcast_retry_millis: 150.try_into()?,
            download_retry_millis: 25.try_into()?,
            download_peers: 2.try_into()?,
            min_sign_attempts: 1.try_into()?,
            download_peer_queries: 4.try_into()?,
            sync_support_rounds: 840.try_into()?,
        })
    }
}
