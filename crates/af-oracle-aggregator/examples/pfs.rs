use af_oracle_aggregator::graphql::GraphQlClientExt as _;
use af_sui_types::{Address, ObjectId};
use clap::Parser;
use color_eyre::Result;
use futures::TryStreamExt;
use sui_gql_client::reqwest::ReqwestClient;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = "https://sui-testnet.mystenlabs.com/graphql")]
    rpc: String,

    #[arg(
        long,
        default_value = "0x63baee68e338fe5b6fd8c78741cf8cbabaa21e6513f6279a5e08a4375d1d804e"
    )]
    package: String,

    #[arg(
        long,
        default_value = "0x511f1ff881fe91dbdaa25a49741ead0355a9da1d370115fb9f55840ffb264416"
    )]
    pfs: String,

    #[arg(long)]
    source: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    let Args {
        rpc,
        package,
        pfs,
        source,
    } = Args::parse();

    let client = ReqwestClient::new_default(&rpc);
    let package: Address = package.parse()?;
    let pfs: ObjectId = pfs.parse()?;

    if let Some(src) = source {
        let source_id: ObjectId = src.parse()?;
        match client
            .price_feed_for_source(package, pfs, source_id)
            .await?
        {
            Some(mi) => {
                println!("source_wrapper: {source_id}");
                println!("type:   {:?}", mi.type_);
                println!("value:  {:?}", mi.value);
            }
            None => {
                println!("no feed for source_wrapper: {source_id}");
            }
        }
    } else {
        tokio::pin!(
            let stream = client.price_feeds(pfs, None);
        );
        let mut found_any = false;
        while let Some((source_wrapper_id, mi)) = stream.try_next().await? {
            found_any = true;
            println!("source_wrapper: {source_wrapper_id}");
            println!("type:   {:?}", mi.type_);
            println!("value:  {:?}\n", mi.value);
        }
        if !found_any {
            println!("no feeds found");
        }
    }

    Ok(())
}
