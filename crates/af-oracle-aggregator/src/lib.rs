#![cfg_attr(all(doc, not(doctest)), feature(doc_auto_cfg))]

//! Move types for Aftermath's `AftermathOracleAggregator` package

use af_sui_types::Address;
use sui_framework_sdk::object::{ID, UID};
use sui_framework_sdk::{Field, FieldTypeTag};

pub mod errors;
pub mod event_ext;
pub mod event_instance;
#[cfg(feature = "graphql")]
pub mod graphql;

// Main package types
pub use self::price_feed::PriceFeed;
pub use self::price_feed_storage::{PriceFeedKey, PriceFeedStorage};

/// Dynamic field storing a [`PriceFeed`].
pub type PriceFeedDf = Field<price_feed_storage::PriceFeedKey, PriceFeed>;

af_sui_pkg_sdk::sui_pkg_sdk!(oracle_aggregator {
    module authority {
        struct PACKAGE();
        struct ADMIN();
        struct ASSISTANT();

        struct AuthorityCap<!phantom Context, !phantom Role> has key, store {
            id: UID,
            /// Set to the original package ID of this package.
            for_: ID,
        }
    }

    module config {
        struct Config has key {
            id: UID,

            /// Package versioning field.
            version: u64,

            active_assistants: vector<ID>,
        }
    }

    module price_feed_storage {
        struct PriceFeedKey(ID) has copy, drop, store;
        struct PriceFeedStorage has key, store {
            /// [dynamic-field] `PriceFeedKey` -> `PriceFeed`. Each `ID` tracked in `sources` has a
            /// corresponding `PriceFeed(source_id)` dynamic field that maps the the source's `PriceFeed`.
            id: UID,
            /// Symbol for this price feed storage.
            symbol: String,
            /// List of source wrapper ids having a feed in this storage.
            /// Each ID is used as key for the dynamic field containing the price feed
            sources: vector<ID>,
        }
    }

    module price_feed {
        public struct PriceFeed has key, store {
            id: UID,

            /// The `ID` of the integration-specific price object; for example, for Pyth, this is the
            /// `UID.to_inner()` of the `PriceInfoObject` object that contains a symbols price.
            from: ID,

            /// Price value.
            price: u256,
            // REVIEW(matteo): I always prefer adding a _ms / _s suffix to timestamps to convey they granularity of the
            // timestamp. Also, since `Clock` is measured in ms, I prefer measuring all time-related fields in
            // ms.
            //
            /// Price timestamp.
            timestamp: u64,
        }
    }

    module events {
        struct CreatedPriceFeedStorage has copy, drop {
            price_feed_storage_id: ID,
            symbol: String,
        }

        struct AddedAuthorization has copy, drop {
            source_wrapper_id: ID,
        }

        struct RemovedAuthorization has copy, drop {
            source_wrapper_id: ID,
        }

        struct CreatedPriceFeed has copy, drop {
            price_feed_storage_id: ID,
            source_wrapper_id: ID,
            price: u256,
            timestamp: u64,
        }

        struct RemovedPriceFeed has copy, drop {
            price_feed_storage_id: ID,
            source_wrapper_id: ID,
        }

        struct UpdatedPriceFeed has copy, drop {
            price_feed_storage_id: ID,
            source_wrapper_id: ID,
            old_price: u256,
            old_timestamp: u64,
            new_price: u256,
            new_timestamp: u64,
        }
    }
});

impl PriceFeedStorage {
    /// Convenience function to build the type of a [`PriceFeedDf`].
    pub fn price_feed_df_type(
        package: Address,
    ) -> FieldTypeTag<self::price_feed_storage::PriceFeedKey, PriceFeed> {
        Field::type_(
            self::price_feed_storage::PriceFeedKey::type_(package),
            PriceFeed::type_(package),
        )
    }
}
