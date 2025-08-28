use af_ptbuilder::{Argument, ProgrammableTransactionBuilder, ptbuilder};
use af_sui_pkg_sdk::ObjectId;
use af_sui_pkg_sdk::af_sui_types::ObjectArg;

/// Groups the [ProgrammableTransactionBuilder] arguments for updating AftermathOracleAggregator `PriceFeed`s.
pub struct UpdateAfOracleArguments {
    /// `pyth::OracleAggregatorPythIntegration` object.
    pub pyth_integration: Argument,
    /// Mapping from AftermathOracleAggregator `PriceFeedStorage` -> Pyth `PriceInfoObject`
    pub pfs_to_source: Vec<(Argument, Argument)>,
    /// AftermathOracleAggregator `config::Config` object.
    pub config: Argument,
}

#[extension_traits::extension(pub trait ProgrammableTransactionBuilderExt)]
impl ProgrammableTransactionBuilder {
    /// Construct the PTB arguments to be used in [`update_af_oracle_aggragator_pyth_feed`].
    ///
    /// This is separate from [`update_af_oracle_aggragator_pyth_feed`] since the caller may want to use some of the
    /// arguments created here in subsequent PTB calls.
    ///
    /// [`update_af_oracle_aggragator_pyth_feed`]: ProgrammableTransactionBuilderExt::update_af_oracle_aggragator_pyth_feed
    fn update_af_oracle_aggregator_pyth_feed_args(
        &mut self,
        config: Argument,
        pyth_integration: ObjectArg,
        pfs_to_source: Vec<(ObjectArg, ObjectArg)>,
    ) -> Result<UpdateAfOracleArguments, af_ptbuilder::Error> {
        ptbuilder!(self {
            input obj config;
            input obj pyth_integration;
        });
        let mut vars = UpdateAfOracleArguments {
            pfs_to_source: vec![],
            pyth_integration,
            config,
        };

        for (pfs, pio) in pfs_to_source {
            ptbuilder!(self {
                input obj pfs;
                input obj pio;
            });
            vars.pfs_to_source.push((pfs, pio));
        }

        Ok(vars)
    }

    /// Add a OracleAggregatorPythIntegration update to the PTB being built.
    fn update_af_oracle_aggragator_pyth_feed(
        &mut self,
        pyth_integration_pkg: ObjectId,
        arguments: UpdateAfOracleArguments,
    ) -> Result<(), af_ptbuilder::Error> {
        let UpdateAfOracleArguments {
            pyth_integration,
            pfs_to_source,
            config,
        } = arguments;
        ptbuilder!(self {
            package pyth_integration_pkg;
            input obj clock: ObjectArg::CLOCK_IMM;
        });
        for (price_feed_storage, price_info_object) in pfs_to_source {
            ptbuilder!(self {
                pyth_integration_pkg::price_feed_storage::update_price_feed(
                    pyth_integration,
                    price_feed_storage,
                    price_info_object,
                    clock,
                );
            });
        }
        Ok(())
    }
}
