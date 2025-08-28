#![cfg_attr(all(doc, not(doctest)), feature(doc_auto_cfg))]

//! Move types for Aftermath's `OracleAggregatorPythIntegration` package that extends `AftermathOracleAggregator`

use af_sui_pkg_sdk::sui_pkg_sdk;
use sui_framework_sdk::object::UID;

#[cfg(feature = "ptb")]
pub mod update;

sui_pkg_sdk!(oracle_aggregator_pyth_integration {
    module pyth {
        // =========================================================================
        //  OracleAggregatorPythIntegration Object
        // =========================================================================

        // Shared object representing the pyth integration package
        struct OracleAggregatorPythIntegration has key, store {
            id: UID,
        }
    }
});
