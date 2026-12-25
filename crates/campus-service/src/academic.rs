use super::*;
use campus_core::{Grade, summarize_grades};
impl Session {
    fn grade_state(&self) -> Result<(&'static str, V)> {
        if !self.allowed("grades") {
            return Ok(("not_authorized", V::Null));
        }
        let g = self.data("grades")?;
        let state = if g["stale"] != false {
            "refresh_required"
        } else if g["data"].as_array().is_none_or(Vec::is_empty) {
            "empty"
        } else {
            "ready"
        };
        Ok((state, g))
    }
    fn current_grades(&self) -> Result<Vec<Grade>> {
        let (state, g) = self.grade_state()?;
        if state != "ready" {
            return Err(
                "成绩未同步、过期或为空。请提供最新官方成绩单或重新同步，禁止使用历史记录。".into(),
            );
        }
        Ok(serde_json::from_value(g["data"].clone())?)
    }
    pub(super) fn academic_status(&self) -> Result<V> {
        let (state, g) = self.grade_state()?;
        let available = if self.allowed("academic")
            && let Some(id) = self.versions.first()
        {
            self.get("program", id)?.is_some_and(|v| self.active(&v))
        } else {
            false
        };
        Ok(
            json!({"program_ready":available,"grades":state,"grades_fetched_at":g["fetched_at"],
        "program_action":if available{"只使用已确认的本人当前方案"}else{"立即索要本人适用的正式培养方案（入学年级、专业方向、修订版本）或教务链接。不得从历史对话、往年方案、邮件或成绩推断。"},
        "grade_action":if state=="ready"{"使用本次有效同步成绩，注明时间"}else{"需要成绩时请索要最新官方成绩单或授权刷新。不得使用历史对话、过期缓存或示例记录。"}}),
        )
    }

    // The agent cannot grant itself a new cohort or promote a training record.
    pub(super) fn active(&self, v: &V) -> bool {
        self.cohort.as_deref().is_some_and(|year| v["term"] == year)
            && v["usage"] == "active"
            && v["id"]
                .as_str()
                .is_some_and(|id| self.versions.iter().any(|x| x == id))
    }
    fn program(&self, id: &str) -> Result<V> {
        self.get("program", id)?
            .filter(|v| self.active(v))
            .ok_or_else(|| "请先索要本人当届正式培养方案，不能使用历史资料".into())
    }
    pub(super) fn academic(&self, name: &str, a: &V) -> Result<V> {
        if name == "grade_simulate" {
            let score = a["score"].as_f64().ok_or("score")?;
            let credits = a["credits"].as_f64().ok_or("credits")?;
            if !(0.0..=100.).contains(&score) || credits <= 0. {
                return Err("invalid grade".into());
            }
            let mut rows: Vec<Grade> = self.current_grades()?;
            let previous = summarize_grades(&rows);
            rows.push(Grade {
                index: 0,
                course_name: "trial".into(),
                course_code: None,
                teacher: String::new(),
                term: String::new(),
                score_raw: score.to_string(),
                score_letter: None,
                score_value: Some(score),
                credits_raw: credits.to_string(),
                credits: Some(credits),
                detail: String::new(),
            });
            let result = summarize_grades(&rows);
            return Ok(
                json!({"original_gpa":previous.gpa,"simulated_gpa":result.gpa,"weighted_average":result.weighted_average,"estimated":result.estimated_average,"excluded":rows.len()-result.courses,"ambiguous_failures":result.ambiguous_failures}),
            );
        }
        if !self.allowed("academic") {
            return Err("need academic".into());
        }
        let id = s(a, "id")?;
        if name == "program_import" {
            if !self.active(a)
                || id.starts_with("public-")
                || a["courses"].as_array().is_none_or(Vec::is_empty)
            {
                return Err("invalid program".into());
            }
            let mut seen = std::collections::HashSet::new();
            for c in a["courses"].as_array().ok_or("courses")? {
                if !seen.insert(s(c, "code")?)
                    || s(c, "name").is_err()
                    || s(c, "category").is_err()
                    || !c["credits"].as_f64().is_some_and(|x| x > 0.)
                {
                    return Err("invalid or duplicate course".into());
                }
            }
            if self.get("program", id)?.is_some() {
                return Err("use new version id".into());
            }
            self.put("program", id, a)?;
            return Ok(json!({"imported":id}));
        }
        let p = self.program(id)?;
        let courses = p["courses"].as_array().ok_or("courses")?;
        if name == "program_compare" {
            let other = self.program(s(a, "other")?)?;
            let b = other["courses"].as_array().ok_or("courses")?;
            let differs = |x: &V, rows: &Vec<V>| {
                !rows.iter().any(|y| {
                    ["code", "credits", "category"]
                        .iter()
                        .all(|k| x[*k] == y[*k])
                })
            };
            return Ok(
                json!({"left_changes":courses.iter().filter(|x|differs(x,b)).collect::<Vec<_>>(),"right_changes":b.iter().filter(|x|differs(x,courses)).collect::<Vec<_>>(),"requirements":[p["required_credits"],other["required_credits"]],"sources":[p["source"],other["source"]],"candidate":p["review"]=="candidate"||other["review"]=="candidate"}),
            );
        }
        if self.versions.first().map(String::as_str) != Some(id) {
            return Err("audit requires assigned program".into());
        }
        let grades: Vec<Grade> = self.current_grades()?;
        let mut earned = 0.;
        let mut total = 0.;
        let mut missing = vec![];
        for c in courses {
            let credits = c["credits"].as_f64().ok_or("credits")?;
            total += credits;
            if grades.iter().any(|g| {
                g.course_code.as_deref() == c["code"].as_str()
                    && g.credits.is_some_and(|x| x >= credits)
                    && campus_core::score(&g.score_raw).1.is_some_and(|x| x >= 60.)
            }) {
                earned += credits
            } else {
                missing.push(c)
            }
        }
        Ok(
            json!({"source":p["source"],"review":p["review"],"required_credits":p["required_credits"],"matched_credits":earned,"listed_credits":total,"unconfirmed":missing,"official":false,"official_progress":if self.allowed("progress"){self.data("study_progress")?}else{V::Null}}),
        )
    }
}
