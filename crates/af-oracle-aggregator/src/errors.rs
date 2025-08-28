//! Error codes for Move aborts.
#![expect(non_upper_case_globals, reason = "Copied from Move")]

/// Authority module errors
pub const PackageAuthorityCapAlreadyCreated: u64 = 0;
pub const SourceAlreadyAuthorized: u64 = 1;
pub const SourceNotAuthorized: u64 = 2;

/// Config module errors
pub const ConfigAlreadyCreated: u64 = 0;
pub const InvalidVersion: u64 = 1;
pub const InactiveAuthorityCap: u64 = 2;
pub const InvalidAuthorityCap: u64 = 3;

/// Price feed storage module errors
pub const InvalidSourceObjectForFeed: u64 = 0;
pub const PriceFeedAlreadyExists: u64 = 1;
pub const PriceFeedDoesNotExist: u64 = 2;

/// Price feed module errors
const PriceIsNegative: u64 = 0;

/// Price module errors
const NoSources: u64 = 0;
const NoValidPrices: u64 = 1;
const TooManyPriceFeedsForMedian: u64 = 2;