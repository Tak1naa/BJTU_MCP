mod alerts;
use campus_db::paths::Paths;
use rusqlite::{Connection, OpenFlags, params};
use serde_json::{Value as V, json};
use std::error::Error;
mod academic;
mod planning;
pub type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
pub fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}
pub struct Session {
    db: Connection,
    account: i64,
    grants: Vec<String>,
    cohort: Option<String>,
    versions: Vec<String>,
}
pub const TOOLS: &[(&str, &str, &str, &str)] = &[
    (
        "academic_status",
        "status",
        "涉及学业、成绩或培养方案时必须首先调用。仅检查资料是否齐全，不返回个人明细。",
        "",
    ),
    (
        "memu_search",
        "memu",
        "历史校园通知语义检索，仅供背景参考。禁止用作当前政策、培养方案、成绩或截止日期依据。",
        "q!",
    ),
    (
        "schedule_query",
        "schedule",
        "课表，按教学周和星期筛选",
        "week day q",
    ),
    (
        "room_find",
        "rooms",
        "按学期、楼号、周、星期及连续节次查询缓存空教室",
        "term! building! week! day! period! count",
    ),
    ("assignment_list", "homework", "作业摘要", "q"),
    ("exam_list", "exams", "考试安排", "q"),
    ("mail_list", "mail", "邮件标题摘要，不读取正文", "q"),
    ("sync_status", "status", "授权范围内的同步状态", ""),
    (
        "search",
        "search",
        "搜索授权缓存和记忆，支持课程号",
        "q! embedding model",
    ),
    (
        "memory_put",
        "memory",
        "记录或修正个人记忆，expires 为 Unix 秒",
        "id! text! source! expires embedding model",
    ),
    ("memory_list", "memory", "列出有效记忆", "q"),
    ("memory_forget", "memory", "删除指定记忆", "id!"),
    (
        "availability_query",
        "planner",
        "指定 Unix 秒区间的可用时段",
        "start! end!",
    ),
    (
        "plan_preview",
        "planner",
        "校验计划，返回版本和冲突",
        "id! title! start! end! locked",
    ),
    (
        "plan_apply",
        "planner",
        "应用已校验的本地计划",
        "id! title! start! end! locked version! key!",
    ),
    ("plan_undo", "planner", "撤销最近一次调整", "version! key!"),
    (
        "task_feedback",
        "planner",
        "记录用户反馈的实际分钟数",
        "id! minutes! source!",
    ),
    ("notification_list", "notify", "通知中心", "q"),
    ("notification_ack", "notify", "确认本地通知", "id!"),
    (
        "reminder_set",
        "notify",
        "设置本地提醒，start 为 Unix 秒",
        "id! title! start! cancel",
    ),
    (
        "program_import",
        "academic",
        "仅导入配置中已核对的当届方案，usage 必须是 active，courses 为课程数组，元素含 code,name,credits,category",
        "id! title! source! term! usage! courses!",
    ),
    ("degree_audit", "grades", "按课程号核对方案与成绩", "id!"),
    (
        "grade_simulate",
        "grades",
        "用假设成绩试算，不写入成绩",
        "score! credits!",
    ),
    ("program_search", "academic", "搜索方案", "q"),
    (
        "program_compare",
        "academic",
        "按课程号对比两个方案",
        "id! other!",
    ),
];
pub fn schema(fields: &str) -> V {
    let mut props = json!({"limit":{"type":"integer","minimum":1,"maximum":100},"offset":{"type":"integer","minimum":0}});
    let mut required = vec![];
    for f in fields.split_whitespace() {
        let k = f.trim_end_matches('!');
        if k != f {
            required.push(k)
        }
        props[k] = match k {
            "embedding" => {
                json!({"type":"array","minItems":1,"maxItems":4096,"items":{"type":"number"}})
            }
            "courses" => json!({"type":"array","items":{"type":"object"}}),
            "locked" | "cancel" => json!({"type":"boolean"}),
            "score" | "credits" => json!({"type":"number"}),
            "week" | "day" | "period" | "count" | "minutes" | "version" | "start" | "end"
            | "expires" => json!({"type":"integer"}),
            _ => json!({"type":"string","minLength":1}),
        };
    }
    json!({"type":"object","properties":props,"required":required,"additionalProperties":false})
}
fn s<'a>(a: &'a V, k: &str) -> Result<&'a str> {
    a[k].as_str()
        .filter(|v| !v.trim().is_empty() && v.len() <= 8192)
        .ok_or_else(|| format!("invalid {k}").into())
}
fn n(a: &V, k: &str) -> Result<i64> {
    a[k].as_i64().ok_or_else(|| format!("invalid {k}").into())
}
fn matches(v: &V, q: &str) -> bool {
    v.to_string().to_lowercase().contains(&q.to_lowercase())
}
impl Session {
    pub fn open(init: bool, key: Option<&[u8; 32]>) -> Result<Self> {
        let path = Paths::discover()?.database();
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        if let Some(key) = key {
            let encoded = zeroize::Zeroizing::new(format!("x'{}'", hex::encode(key)));
            db.pragma_update(None, "key", encoded.as_str())?;
        }
        if db.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))? != 1 {
            return Err("unsupported campus database version".into());
        }
        db.busy_timeout(std::time::Duration::from_secs(3))?;
        db.execute_batch("PRAGMA foreign_keys=ON")?;
        let account = db.query_row(
            "SELECT id FROM account WHERE student_id=?",
            [std::env::var("CAMPUS_AGENT_ACCOUNT")?],
            |r| r.get(0),
        )?;
        let grants = std::env::var("CAMPUS_AGENT_ALLOW")
            .unwrap_or_else(|_| "schedule,exams,homework,status".into())
            .split(',')
            .map(|v| v.trim().to_string())
            .collect();
        if init {
            let tx = db.unchecked_transaction()?;
            tx.execute_batch(include_str!("schema.sql"))?;
            tx.commit()?;
        }
        Ok(Self {
            db,
            account,
            grants,
            cohort: std::env::var("CAMPUS_COHORT")
                .ok()
                .filter(|y| y.len() == 4 && y.bytes().all(|v| v.is_ascii_digit())),
            versions: std::env::var("CAMPUS_PROGRAM_IDS")
                .unwrap_or_default()
                .split(',')
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(String::from)
                .collect(),
        })
    }
    pub fn allowed(&self, g: &str) -> bool {
        self.grants.iter().any(|v| v == g)
    }
    fn get(&self, kind: &str, id: &str) -> Result<Option<V>> {
        use rusqlite::OptionalExtension;
        let row: Option<String> = self
            .db
            .query_row(
                "SELECT body FROM assistant_item WHERE account=? AND kind=? AND id=?",
                params![self.account, kind, id],
                |r| r.get(0),
            )
            .optional()?;
        Ok(row.map(|v| serde_json::from_str(&v)).transpose()?)
    }
    fn put(&self, kind: &str, id: &str, v: &V) -> Result<()> {
        self.db.execute("INSERT INTO assistant_item(account,kind,id,body,updated) VALUES(?,?,?,?,?) ON CONFLICT(account,kind,id) DO UPDATE SET body=excluded.body,updated=excluded.updated",params![self.account,kind,id,v.to_string(),now()])?;
        Ok(())
    }
    fn delete(&self, kind: &str, id: &str) -> Result<()> {
        self.db.execute(
            "DELETE FROM assistant_item WHERE account=? AND kind=? AND id=?",
            params![self.account, kind, id],
        )?;
        Ok(())
    }
    fn items(&self, kind: &str, q: &str) -> Result<Vec<V>> {
        let fast = q.chars().count() >= 3
            && matches!(kind, "memory" | "program")
            && !q.contains(['"', '\\']);
        let mut stmt=self.db.prepare(if fast{"SELECT body,updated FROM assistant_item WHERE account=?1 AND kind=?2 AND seq IN (SELECT rowid FROM assistant_fts WHERE assistant_fts MATCH ?3) ORDER BY updated DESC,id"}else{"SELECT body,updated FROM assistant_item WHERE account=?1 AND kind=?2 AND ?3 IS NOT NULL ORDER BY updated DESC,id"})?;
        let mut out = vec![];
        let mut rows = stmt.query(params![self.account, kind, format!("\"{q}\"")])?;
        while let Some(r) = rows.next()? {
            let mut v: V = serde_json::from_str(&r.get::<_, String>(0)?)?;
            if v["expires"].as_i64().is_some_and(|t| t <= now()) || !matches(&v, q) {
                continue;
            }
            if kind == "program" && !self.active(&v) {
                continue;
            }
            v["updated_at"] = json!(r.get::<_, i64>(1)?);
            out.push(v)
        }
        Ok(out)
    }
    fn data(&self, key: &str) -> Result<V> {
        let key=if key=="mail" && self.db.query_row("SELECT EXISTS(SELECT 1 FROM sync_state WHERE account_id=? AND dataset='mail_headers' AND last_success_at IS NOT NULL)",[self.account],|r|r.get::<_,bool>(0))?{"mail_headers"}else{key};
        let mut st = self.db.prepare(
            "SELECT payload FROM dataset_row WHERE account_id=? AND dataset=? ORDER BY ordinal",
        )?;
        let mut rows = st.query(params![
            if key == "calendar" { 0 } else { self.account },
            key
        ])?;
        let mut data = vec![];
        while let Some(row) = rows.next()? {
            let mut v: V = serde_json::from_str(&row.get::<_, String>(0)?)?;
            if matches!(key, "mail" | "mail_headers" | "homework") {
                if key == "homework" {
                    v["status"] = json!(campus_core::parse::homework_status(&v));
                    v["date_only"] =
                        json!(v["end_time"].as_str().is_some_and(|x| !x.contains(':')));
                    v["due_at"] = json!(campus_core::parse::homework_due_timestamp(&v));
                }
                let fields = [
                    "end_time",
                    "term",
                    "course_id",
                    "id",
                    "title",
                    "subject",
                    "date",
                    "time",
                    "course",
                    "course_name",
                    "course_code",
                    "deadline",
                    "deadline_at",
                    "date_only",
                    "due_at",
                    "status",
                    "submitted",
                    "is_submitted",
                ];
                if let Some(m) = v.as_object_mut() {
                    m.retain(|k, x| {
                        fields.contains(&k.as_str()) && !x.is_object() && !x.is_array()
                    });
                } else {
                    continue;
                }
            }
            if let Some(obj) = v.as_object_mut() {
                let key = campus_core::identity(key, &V::Object(obj.clone()));
                obj.insert("source_key".into(), json!(key));
            }
            data.push(v)
        }
        let (at,state)=self.db.query_row("SELECT last_success_at,last_status FROM sync_state WHERE account_id=? AND dataset=?",params![if key=="calendar"{0}else{self.account},key],|r|Ok((r.get::<_,Option<i64>>(0)?,r.get::<_,String>(1)?))).unwrap_or((None,"not_synced".into()));
        let stale = state != "success"
            || at.is_none_or(|t| {
                !(0..=if key.starts_with("rooms:") {
                    120
                } else {
                    86400
                })
                    .contains(&now().saturating_sub(t))
            });
        Ok(json!({"source":key,"fetched_at":at,"status":state,"stale":stale,"data":data}))
    }
    pub fn call(&self, name: &str, a: V) -> Result<V> {
        let (_, g, _, fields) = TOOLS.iter().find(|t| t.0 == name).ok_or("unknown tool")?;
        if !self.allowed(g) {
            return Err("permission denied".into());
        }
        let spec = schema(fields);
        for k in spec["required"].as_array().unwrap() {
            if a[k.as_str().unwrap()].is_null() {
                return Err("missing argument".into());
            }
        }
        for (k, v) in a.as_object().ok_or("expected object")? {
            let ok = match spec["properties"][k]["type"].as_str() {
                Some("string") => s(&a, k).is_ok(),
                Some("integer") => v.is_i64(),
                Some("boolean") => v.is_boolean(),
                Some("number") => v.is_number(),
                Some("array") => v.is_array(),
                _ => false,
            };
            if !ok {
                return Err("invalid argument".into());
            }
        }
        if a["limit"].as_i64().is_some_and(|n| !(1..=100).contains(&n))
            || a["offset"].as_i64().is_some_and(|n| n < 0)
        {
            return Err("invalid pagination".into());
        }
        if a.get("embedding").is_some() {
            if !self.allowed("vectors") {
                return Err("vectors denied".into());
            }
            s(&a, "model")?;
            vector(&a)?;
        }
        let tx = self.db.unchecked_transaction()?;
        let mut out = self.run(name, &a)?;
        if let Some(items) = out["data"].as_array_mut() {
            for item in items {
                if let Some(m) = item.as_object_mut() {
                    m.remove("embedding");
                }
            }
        }
        if let Some(list) = out["data"].as_array_mut() {
            let total = list.len();
            let start = a["offset"].as_u64().unwrap_or(0) as usize;
            let size = a["limit"].as_u64().unwrap_or(50).clamp(1, 100) as usize;
            *list = std::mem::take(list)
                .into_iter()
                .skip(start)
                .take(size)
                .collect();
            out["total"] = json!(total);
        }
        out["generated_at"] = json!(now());
        tx.commit()?;
        Ok(out)
    }
    fn run(&self, name: &str, a: &V) -> Result<V> {
        let q = a["q"].as_str().unwrap_or("");
        let id = a["id"].as_str().unwrap_or("");
        match name {
            "academic_status" => self.academic_status(),
            "memu_search" => memu(q, a["limit"].as_u64().unwrap_or(4).min(8)),
            "schedule_query" | "room_find" | "assignment_list" | "mail_list" | "exam_list" => {
                self.query(name, a)
            }
            "sync_status" | "search" => {
                let mut list = vec![];
                let mut pool = vec![];
                for (g, k) in [
                    ("schedule", "courses"),
                    ("exams", "exams"),
                    ("homework", "homework"),
                    ("mail", "mail"),
                    ("grades", "grades"),
                ] {
                    if self.allowed(g) && !(name == "search" && g == "grades") {
                        let mut d = self.data(k)?;
                        if name == "sync_status" {
                            d.as_object_mut().unwrap().remove("data");
                            list.push(d)
                        } else {
                            for v in d["data"].as_array().unwrap() {
                                pool.push(json!({"source":d["source"],"fetched_at":d["fetched_at"],"status":d["status"],"record":v}));
                            }
                        }
                    }
                }
                if name == "search" {
                    // Only expand exact course codes within the same known term.
                    let course_key = |r: &V| -> Option<(String, String)> {
                        let term = s(r, "term").ok()?;
                        let code = s(r, "course_code").ok()?;
                        Some((term.to_owned(), code.to_owned()))
                    };
                    let keys: std::collections::HashSet<_> = pool
                        .iter()
                        .filter(|x| matches(&x["record"], q))
                        .filter_map(|x| course_key(&x["record"]))
                        .collect();
                    for mut x in pool {
                        if matches(&x["record"], q) {
                            list.push(x)
                        } else if course_key(&x["record"]).is_some_and(|k| keys.contains(&k)) {
                            x["relation"] = json!("same_term_course_code");
                            list.push(x)
                        }
                    }
                    for (g, k) in [("memory", "memory"), ("academic", "program")] {
                        if self.allowed(g) {
                            if k == "memory"
                                && self.allowed("vectors")
                                && a.get("embedding").is_some()
                            {
                                let query = vector(a)?;
                                for mut item in self.items(k, "")? {
                                    let score = if item["model"] == a["model"] {
                                        vector(&item).ok().filter(|v| v.len() == query.len()).map(
                                            |v| {
                                                v.iter()
                                                    .zip(&query)
                                                    .map(|(x, y)| x * y)
                                                    .sum::<f64>()
                                            },
                                        )
                                    } else {
                                        None
                                    };
                                    item.as_object_mut().unwrap().remove("embedding");
                                    if matches(&item, q) || score.is_some_and(|x| x > 0.6) {
                                        item["similarity"] = json!(score);
                                        list.push(item)
                                    }
                                }
                            } else {
                                list.extend(self.items(k, q)?);
                            }
                        }
                    }
                }
                Ok(json!({"data":list}))
            }
            "program_search" => {
                let data = self.items("program", q)?;
                let cached = self.data("program_links")?;
                Ok(
                    json!({"academic_status": self.academic_status()?, "data":data,"cohort":self.cohort,"discovered_count":cached["data"].as_array().map(Vec::len),"discovered_at":cached["fetched_at"]}),
                )
            }
            "memory_list" | "notification_list" => Ok(
                json!({"data":self.items(match name{"memory_list"=>"memory","program_search"=>"program",_=>"notification"},q)?}),
            ),
            "memory_put" | "task_feedback" | "reminder_set" => {
                if name == "reminder_set" && a["cancel"] == true {
                    self.delete("reminder", id)?;
                    return Ok(json!({"cancelled":true}));
                }
                if name == "task_feedback" && !(1..=1440).contains(&n(a, "minutes")?) {
                    return Err("invalid minutes".into());
                }
                self.put(
                    match name {
                        "memory_put" => "memory",
                        "task_feedback" => "feedback",
                        _ => "reminder",
                    },
                    id,
                    a,
                )?;
                Ok(json!({"saved":true}))
            }
            "memory_forget" => {
                self.delete("memory", id)?;
                Ok(json!({"deleted":true}))
            }
            "notification_ack" => {
                let mut item = self
                    .get("notification", id)?
                    .ok_or("unknown notification")?;
                item["seen"] = json!(true);
                self.put("notification", id, &item)?;
                Ok(json!({"seen":true}))
            }
            "program_import" | "degree_audit" | "grade_simulate" | "program_compare" => {
                self.academic(name, a)
            }
            _ => self.plan(name, a),
        }
    }
}
fn vector(v: &V) -> Result<Vec<f64>> {
    let mut values = v["embedding"]
        .as_array()
        .ok_or("embedding")?
        .iter()
        .map(V::as_f64)
        .collect::<Option<Vec<_>>>()
        .ok_or("numbers")?;
    let norm = values.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm == 0. || !norm.is_finite() || values.len() > 4096 {
        return Err("invalid vector".into());
    }
    for x in &mut values {
        *x /= norm
    }
    Ok(values)
}

fn memu(q: &str, limit: u64) -> Result<V> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let root = Paths::discover()?.data.join("memu");
    if q.len() > 1024 {
        return Err("query too long".into());
    }
    let mut cmd = Command::new(root.join(if cfg!(windows) {
        ".venv/Scripts/python.exe"
    } else {
        ".venv/bin/python"
    }));
    cmd.env_clear();
    #[cfg(windows)]
    if let Some(value) = std::env::var_os("SystemRoot") {
        cmd.env("SystemRoot", value);
    }
    let mut child = cmd
        .args(["-X", "utf8"])
        .arg("-I")
        .arg(root.join("index.py"))
        .arg("query")
        .arg(limit.to_string())
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("query input")?
        .write_all(q.as_bytes())?;
    let out = child.wait_with_output()?;
    if !out.status.success() {
        return Err("memu 本地索引不可用，请检查模型和数据库".into());
    }
    Ok(serde_json::from_slice(&out.stdout)?)
}
