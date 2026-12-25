use super::*;
use campus_core::{
    AcademicWeek, Course, Exam,
    calendar::{current_week, school_zone},
};
impl Session {
    pub(super) fn query(&self, name: &str, a: &V) -> Result<V> {
        let key = match name {
            "schedule_query" => "courses",
            "exam_list" => "exams",
            "mail_list" => "mail",
            "assignment_list" => "homework",
            _ => "",
        };
        let q = a["q"].as_str().unwrap_or("");
        if key.is_empty() {
            let week = n(a, "week")?;
            let day = n(a, "day")?;
            let period = n(a, "period")?;
            let count = a["count"].as_i64().unwrap_or(1);
            if !(1..=31).contains(&week)
                || !(1..=7).contains(&day)
                || !(1..=7).contains(&period)
                || !(1..=8 - period).contains(&count)
            {
                return Err("invalid slot".into());
            }
            let mut d = self.data(&format!(
                "rooms:{}:{}:{}",
                s(a, "term")?,
                s(a, "building")?,
                week
            ))?;
            let fresh = d["status"] == "success"
                && d["fetched_at"]
                    .as_i64()
                    .is_some_and(|t| (0..=120).contains(&now().saturating_sub(t)));
            d["verified"] = json!(fresh);
            d["data"].as_array_mut().unwrap().retain(|r| {
                fresh
                    && (0..count)
                        .all(|i| r["cells"][((day - 1) * 7 + period - 1 + i) as usize] == 0)
            });
            return Ok(d);
        }
        let mut d = self.data(key)?;
        d["data"].as_array_mut().unwrap().retain(|v| {
            matches(v, q)
                && (key != "courses"
                    || serde_json::from_value::<Course>(v.clone()).is_ok_and(|c| {
                        a["week"]
                            .as_u64()
                            .is_none_or(|w| w < 32 && c.in_week(w as u8))
                            && a["day"]
                                .as_u64()
                                .is_none_or(|day| day == c.weekday() as u64)
                    }))
        });
        if key == "courses" {
            let calendar = self.data("calendar")?;
            let weeks: Vec<AcademicWeek> = serde_json::from_value(calendar["data"].clone())?;
            d["current_week"] = json!(current_week(&weeks, now()));
            d["calendar"] = calendar;
        }
        Ok(d)
    }
    fn busy(&self, start: i64, end: i64) -> Result<(Vec<(i64, i64)>, bool)> {
        if !self.allowed("exams") || !self.allowed("schedule") {
            return Err("need schedule and exams".into());
        }
        let mut blocks = vec![];
        let mut verified = true;
        let mut load = |key: &str| -> Result<V> {
            let v = self.data(key)?;
            verified &= v["status"] == "success"
                && v["fetched_at"]
                    .as_i64()
                    .is_some_and(|t| (0..86400).contains(&now().saturating_sub(t)));
            Ok(v["data"].clone())
        };
        let weeks: Vec<AcademicWeek> = serde_json::from_value(load("calendar")?)?;
        let courses: Vec<Course> = serde_json::from_value(load("courses")?)?;
        let exams: Vec<Exam> = serde_json::from_value(load("exams")?)?;
        for e in exams {
            if let (Some(x), Some(y)) = (e.starts_at, e.ends_at) {
                blocks.push((x, y))
            } else {
                verified = false
            }
        }
        let date = jiff::Timestamp::from_second(start)?
            .to_zoned(school_zone())
            .date();
        let midnight = date
            .at(0, 0, 0, 0)
            .to_zoned(school_zone())?
            .timestamp()
            .as_second();
        if end > midnight + 86400 || end <= start {
            return Err("use one campus day".into());
        }
        if let Some((_, week)) = current_week(&weeks, start) {
            for c in courses {
                if c.weeks_mask == 0 {
                    verified = false
                }
                if c.in_week(week) && c.weekday() == date.weekday().to_monday_one_offset() as u8 {
                    let (x, y) = c.time_range(true).ok_or("invalid slot")?;
                    blocks.push((midnight + i64::from(x) * 60, midnight + i64::from(y) * 60));
                }
            }
        } else {
            verified = false
        }
        let sleep = std::env::var("CAMPUS_SLEEP").unwrap_or_else(|_| "23,7".into());
        let (from, to) = sleep.split_once(',').ok_or("sleep hours")?;
        let (from, to) = (from.parse::<i64>()?, to.parse::<i64>()?);
        if !(0..=24).contains(&from) || !(0..=24).contains(&to) || from < to {
            return Err("invalid sleep hours".into());
        }
        blocks.extend([
            (midnight, midnight + to * 3600),
            (midnight + from * 3600, midnight + 86400),
        ]);
        Ok((blocks, verified))
    }
    pub(super) fn plan(&self, name: &str, a: &V) -> Result<V> {
        let version = self
            .get("state", "version")?
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let write = matches!(name, "plan_apply" | "plan_undo");
        if write {
            if let Some(old) = self.get("receipt", s(a, "key")?)? {
                if old["args"] == *a {
                    return Ok(old["result"].clone());
                }
                return Err("key reused".into());
            }
            if version != n(a, "version")? {
                return Err("stale version".into());
            }
        }
        let undo = name == "plan_undo";
        let before = self.get("state", "undo")?.unwrap_or(V::Null);
        let proposed = if undo { &before["old"] } else { a };
        let id = if undo {
            s(&before, "id")?
        } else {
            a["id"].as_str().unwrap_or("")
        };
        let previous = self.get("block", id)?;
        if !undo && previous.as_ref().is_some_and(|v| v["locked"] == true) {
            return Err("locked".into());
        }
        if !proposed.is_null() {
            let start = n(proposed, "start")?;
            let end = n(proposed, "end")?;
            let (mut busy, verified) = self.busy(start, end)?;
            let blocks = self.items("block", "")?;
            for b in &blocks {
                if b["id"] != id {
                    busy.push((n(b, "start")?, n(b, "end")?))
                }
            }
            busy.sort_unstable();
            let mut cursor = start;
            let mut free = vec![];
            for (x, y) in busy {
                if x >= end || y <= start {
                    continue;
                }
                if x > cursor {
                    free.push([cursor, x])
                }
                cursor = cursor.max(y)
            }
            if cursor < end {
                free.push([cursor, end])
            }
            let possible = verified && free == [[start, end]];
            if !write {
                return Ok(
                    json!({"version":version,"available":possible,"verified":verified,"free":if verified{free}else{vec![]},"blocks":blocks,"feedback":self.items("feedback","")?}),
                );
            }
            if !possible {
                return Err("unverified or occupied".into());
            }
            self.put("block", id, proposed)?;
        } else {
            self.delete("block", id)?
        }
        if undo {
            self.delete("state", "undo")?
        } else {
            self.put("state", "undo", &json!({"id":id,"old":previous}))?
        }
        self.put("state", "version", &json!(version + 1))?;
        let out = json!({"version":version+1,"id":id});
        self.put("receipt", s(a, "key")?, &json!({"args":a,"result":out}))?;
        Ok(out)
    }
}
