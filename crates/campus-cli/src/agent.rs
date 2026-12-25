use super::*;
use campus_service::Session;
pub fn session(init: bool) -> Result<Session> {
    #[cfg(not(feature = "sqlcipher"))]
    return Session::open(init, None).map_err(campus_db::storage);
    #[cfg(feature = "sqlcipher")]
    {
        let paths = Paths::discover()?;
        let config = Config::load(&paths.config.join("config"))?;
        Session::open(
            init,
            Some(campus_sync::vault(&paths, &config)?.database_key()),
        )
        .map_err(campus_db::storage)
    }
}
pub fn run_agent(action: &str, offline: bool) -> Result<u8> {
    let session = session(action == "init")?;
    match action {
        "refresh" => {
            if offline {
                return Err(Error::Usage("offline".into()));
            }
            let paths = Paths::discover()?;
            let config = Config::load(&paths.config.join("config"))?;
            let mut db = open_database(&paths, &config)?;
            let user = std::env::var("CAMPUS_AGENT_ACCOUNT").map_err(campus_db::storage)?;
            let datasets: Vec<String> = [
                ("schedule", "courses"),
                ("schedule", "calendar"),
                ("grades", "grades"),
                ("homework", "homework"),
                ("exams", "exams"),
                ("mail", "mail_headers"),
                ("academic", "program_links"),
                ("progress", "study_progress"),
            ]
            .into_iter()
            .filter(|(g, _)| session.allowed(g))
            .map(|(_, k)| k.to_string())
            .collect();
            if datasets.is_empty() {
                return Err(Error::Usage("no authorized dataset".into()));
            }
            let mut options = BTreeMap::new();
            options.insert("study_owner".to_string(), user.clone());
            for key in ["study_url", "program_url"] {
                if let Ok(url) = std::env::var(format!("CAMPUS_{}", key.to_uppercase())) {
                    options.insert(key.into(), url);
                }
            }
            let report = runtime()?.block_on(campus_sync::sync(
                &mut db,
                &paths,
                &config,
                Some(&user),
                &datasets,
                &options,
                now(),
            ))?;
            println!("{}", json!(report));
        }
        "inbox" => println!(
            "{}",
            session
                .call("notification_list", json!({}))
                .map_err(campus_db::storage)?
        ),
        "tick" => {
            let hook = std::env::var("CAMPUS_AGENT_WEBHOOK")
                .ok()
                .filter(|_| !offline && session.allowed("webhook"));
            let mut failed = false;
            for event in session.tick().map_err(campus_db::storage)? {
                let id = event["id"].as_str().unwrap_or_default();
                if session.allowed("desktop")
                    && session.claim(id, "desktop").map_err(campus_db::storage)?
                {
                    if send_desktop_notification(
                        "交大自由行",
                        event["title"].as_str().unwrap_or_default(),
                    ) {
                        session
                            .delivered(id, "desktop")
                            .map_err(campus_db::storage)?;
                    } else {
                        failed = true
                    }
                }
                if let Some(url) = &hook
                    && session.claim(id, "webhook").map_err(campus_db::storage)?
                {
                    let sent=runtime()?.block_on(async{
 let Ok(client)=reqwest::Client::builder().https_only(true).redirect(reqwest::redirect::Policy::none()).timeout(std::time::Duration::from_secs(8)).build()else{return false};
 client.post(url).json(&json!({"event":"campus_notice","urgent":event["urgent"],"created_at":event["created_at"]})).send().await.is_ok_and(|r|r.status().is_success())
 });
                    if sent {
                        session
                            .delivered(id, "webhook")
                            .map_err(campus_db::storage)?
                    } else {
                        failed = true
                    }
                }
            }
            if failed {
                return Err(Error::Storage("notification delivery failed".into()));
            }
        }
        _ => {}
    }
    Ok(0)
}
