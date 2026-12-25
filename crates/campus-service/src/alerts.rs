use super::*;
use campus_core::calendar::school_zone;

impl Session {
    pub fn tick(&self) -> Result<Vec<V>> {
        if !self.allowed("notify") {
            return Err("notify permission required".into());
        }
        let tx = self.db.unchecked_transaction()?;
        let t = now();
        let date = jiff::Timestamp::from_second(t)?.to_zoned(school_zone());
        let hour = date.hour();
        let quiet_hours = std::env::var("CAMPUS_QUIET").unwrap_or_else(|_| "23,7".into());
        let (a, b) = quiet_hours.split_once(',').ok_or("quiet hours")?;
        let (a, b) = (a.parse::<i8>()?, b.parse::<i8>()?);
        if !(0..24).contains(&a) || !(0..24).contains(&b) {
            return Err("quiet hours".into());
        }
        let quiet = if a > b {
            hour >= a || hour < b
        } else {
            (a..b).contains(&hour)
        };
        let mut events = vec![];
        let mut brief = vec![];
        for r in self.items("reminder", "")? {
            let due = n(&r, "start")?;
            if due <= t && due > t - 86400 {
                events.push((
                    format!("manual:{}:{due}", s(&r, "id")?),
                    s(&r, "title")?.to_owned(),
                    false,
                ))
            }
        }
        for (grant, key) in [
            ("homework", "homework"),
            ("exams", "exams"),
            ("mail", "mail"),
            ("schedule", "courses"),
        ] {
            if !self.allowed(grant) {
                continue;
            }
            let dataset = self.data(key)?;
            let fresh = dataset["status"] == "success"
                && dataset["fetched_at"]
                    .as_i64()
                    .is_some_and(|at| (0..86400).contains(&(t.saturating_sub(at))));
            let rows = dataset["data"].as_array().unwrap();
            brief.push(format!(
                "{} {} {}",
                key,
                rows.len(),
                if fresh { "" } else { "待核实" }
            ));
            for row in rows {
                let due = match key {
                    "homework" if row["status"] != "已提交" => row["due_at"].as_i64(),
                    "exams" => row["starts_at"].as_i64(),
                    _ => None,
                };
                if let Some(at) = due.filter(|at| *at > t && *at <= t + 86400) {
                    let urgent = at <= t + 7200
                        && (key == "exams"
                            || (row["status"] == "未提交" && row["date_only"] != true));
                    let title = row["title"]
                        .as_str()
                        .or_else(|| row["course_name"].as_str())
                        .unwrap_or("校园事项");
                    let label = if !fresh || (key == "homework" && row["status"] != "未提交") {
                        "待核实"
                    } else {
                        "提醒"
                    };
                    let id = format!(
                        "{key}:{}:{at}:{urgent}",
                        row["source_key"].as_str().unwrap_or(title)
                    );
                    events.push((
                        id,
                        format!(
                            "{label} {title} {}",
                            jiff::Timestamp::from_second(at)?
                                .to_zoned(school_zone())
                                .strftime("%m-%d %H:%M")
                        ),
                        urgent,
                    ));
                }
            }
        }
        if (8..12).contains(&hour) || (19..23).contains(&hour) {
            events.push((
                format!("brief:{}:{}", date.date(), hour >= 19),
                format!("校园简报 {}", brief.join(" · ")),
                false,
            ))
        }
        let mut pending = vec![];
        for (id, title, urgent) in events {
            if quiet && !urgent {
                continue;
            }
            let item = self.get("notification", &id)?.unwrap_or_else(
                || json!({"id":id,"title":title,"urgent":urgent,"created_at":t,"seen":false}),
            );
            if item["seen"] == true {
                continue;
            }
            if self.get("notification", &id)?.is_none() {
                self.put("notification", &id, &item)?
            }
            pending.push(item);
        }
        tx.commit()?;
        Ok(pending)
    }
    pub fn claim(&self, id: &str, channel: &str) -> Result<bool> {
        let key = format!("{channel}:{id}");
        let tx = self.db.unchecked_transaction()?;
        let state = self.get("delivery", &key)?.unwrap_or(V::Null);
        let tries = state["tries"].as_u64().unwrap_or_default();
        if state["done"] == true
            || tries >= 3
            || state["last"].as_i64().is_some_and(|at| now() - at < 60)
        {
            return Ok(false);
        }
        self.put("delivery", &key, &json!({"tries":tries+1,"last":now()}))?;
        tx.commit()?;
        Ok(true)
    }
    pub fn delivered(&self, id: &str, channel: &str) -> Result<()> {
        self.put(
            "delivery",
            &format!("{channel}:{id}"),
            &json!({"done":true}),
        )
    }
}
