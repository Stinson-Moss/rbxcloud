use rbxcloud::rbx::{
    error::Error,
    types::UniverseId,
    v2::{universe::RestartServersOptions, Client},
};

async fn restart_servers() -> Result<(), Error> {
    // Inputs:
    let api_key = "MY_API_KEY";
    let universe_id = 9876543210;

    let client = Client::new(api_key);
    let universe_client = client.universe(UniverseId(universe_id));

    // Restart every server (not just outdated ones), giving players
    // 10 minutes to finish up before old servers shut down.
    universe_client
        .restart_servers(RestartServersOptions {
            close_all_versions: true,
            bleed_off_minutes: Some(10),
            ..Default::default()
        })
        .await
}

#[tokio::main]
async fn main() {
    let restart_result = restart_servers().await;

    match restart_result {
        Ok(()) => {
            println!("Servers restarted");
        }
        Err(e) => {
            eprintln!("{e:?}");
        }
    }
}
