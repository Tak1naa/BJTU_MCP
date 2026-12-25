"""Standalone stdio test. Never uses the user's database."""

import datetime
import json
import os
import pathlib
import sqlite3
import subprocess
import sys
import tempfile
import time

root = pathlib.Path(__file__).resolve().parents[1]
binary = sys.argv[1]
with tempfile.TemporaryDirectory() as tmp:
    env = dict(
        {k: v for k, v in os.environ.items() if not k.startswith("CAMPUS_")},
        CAMPUS_QUIET="0,0",
        XDG_DATA_HOME=tmp,
        XDG_CONFIG_HOME=tmp,
        CAMPUS_AGENT_ACCOUNT="fixture",
        CAMPUS_COHORT="2026",
        CAMPUS_PROGRAM_IDS="A,B",
        CAMPUS_SLEEP="23,7",
        CAMPUS_AGENT_ALLOW="schedule,rooms,exams,homework,mail,status,search,vectors,memory,planner,notify,academic,grades",
    )
    folder = pathlib.Path(tmp) / "campus-portal"
    folder.mkdir(mode=0o700)
    path = folder / "campus.db"
    db = sqlite3.connect(path)
    db.executescript((root / "crates/campus-db/migrations/0001.sql").read_text())
    db.execute("pragma user_version=1")
    db.execute(
        "insert into account(id,student_id,created_at) values(1,'fixture',0),(2,'other',0)"
    )
    monday = datetime.date.today() + datetime.timedelta(
        days=7 - datetime.date.today().weekday()
    )
    start = int(
        datetime.datetime.combine(
            monday, datetime.time(10), datetime.timezone(datetime.timedelta(hours=8))
        ).timestamp()
    )
    for key, rows in {
        "calendar": [{"term": "T", "week": 1, "monday": str(monday)}],
        "courses": [],
        "exams": [],
        "mail": [{"subject": "实验课", "body_text": "PRIVATE"}],
        "rooms:T:1:1": [{"room": "A", "cells": [0] * 49}],
        "homework": [
            {
                "id": "1",
                "title": "实验课",
                "subStatus": "未提交",
                "end_time": "2031-03-01",
            }
        ],
        "grades": [],
    }.items():
        acct = int(key != "calendar")
        db.execute(
            "insert into sync_state(account_id,dataset,last_success_at,last_status) values(?,?,?,'success')",
            (acct, key, int(time.time())),
        )
        for i, row in enumerate(rows):
            db.execute(
                "insert into dataset_row values(?,?,?,?)",
                (acct, key, i, json.dumps(row)),
            )
    db.commit()
    path.chmod(0o600)

    def cli(*args):
        return subprocess.check_output([binary, "agent", *args], env=env, timeout=10)

    snapshot = sqlite3.connect(folder / "before.db")
    db.backup(snapshot)
    cli("init")
    cli("init")
    assert db.execute("pragma user_version").fetchone() == (1,)
    assert db.execute("pragma integrity_check").fetchone() == ("ok",)

    def launch():
        return subprocess.Popen(
            [binary, "mcp"],
            env=env,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
        )

    p = launch()

    def rpc(method, **params):
        req = {"jsonrpc": "2.0", "method": method, "params": params}
        if not method.startswith("notifications/"):
            req["id"] = 1
        print(json.dumps(req), file=p.stdin, flush=True)
        if "id" in req:
            line = p.stdout.readline()
            assert line, method
            reply = json.loads(line)
            assert "result" in reply, reply
            return reply["result"]

    def connect():
        rpc(
            "initialize",
            protocolVersion="2025-06-18",
            capabilities={},
            clientInfo={"name": "fixture", "version": "1"},
        )
        rpc("notifications/initialized")
        return rpc("tools/list")["tools"]

    def call(name, fail=False, **args):
        result = rpc("tools/call", name=name, arguments=args)
        assert bool(result.get("isError")) == fail, (name, result)
        return result["structuredContent"]

    assert len(connect()) == 24
    state = call("academic_status")
    assert not state["program_ready"] and state["grades"] == "empty"
    call("grade_simulate", score=90, credits=2, fail=True)
    grade = {
        "course_name": "测试成绩",
        "course_code": "X",
        "teacher": "",
        "term": "2026",
        "score_raw": "90",
        "score_letter": None,
        "score_value": 90,
        "credits_raw": "2",
        "credits": 2,
        "detail": "",
    }
    db.execute("insert into dataset_row values(1,'grades',0,?)", (json.dumps(grade),))
    db.execute("update sync_state set last_success_at=1 where dataset='grades'")
    db.commit()
    assert call("academic_status")["grades"] == "refresh_required"
    call("grade_simulate", score=90, credits=2, fail=True)
    assert call("search", q="测试成绩")["total"] == 0
    db.execute(
        "update sync_state set last_success_at=? where dataset='grades'",
        (int(time.time()),),
    )
    db.commit()
    for tool in [
        "sync_status",
        "schedule_query",
        "exam_list",
        "assignment_list",
        "notification_list",
    ]:
        call(tool)
    assert "PRIVATE" not in str(call("mail_list"))
    assert (
        call("room_find", term="T", building="1", week=1, day=1, period=1, count=2)[
            "total"
        ]
        == 1
    )
    call("memory_put", id="a", text="喜欢图书馆", source="chat")
    assert call("search", q="图书馆")["total"] == 1
    call("memory_forget", id="a")
    assert not call("memory_list")["total"]
    block = {"id": "a", "title": "学习", "start": start, "end": start + 3600}
    assert call("plan_preview", **block)["available"]
    for _ in range(2):
        assert call("plan_apply", **block, version=0, key="one")["version"] == 1
    assert not call("availability_query", start=start, end=start + 3600)["available"]
    call("plan_apply", **dict(block, id="b"), version=1, key="two", fail=True)
    call("plan_undo", version=1, key="undo")
    call("task_feedback", id="a", source="chat", minutes=40)
    call("reminder_set", id="test", start=int(time.time()), title="demo")
    for i in ["A", "B"]:
        call(
            "program_import",
            id=i,
            title="测试",
            term="2026",
            usage="active",
            source="fixture",
            courses=[{"code": i, "name": "课程", "category": "必修", "credits": 3}],
        )
    assert call("program_search", q="测试")["total"] == 2
    assert call("program_compare", id="A", other="B")["left_changes"]
    assert call("academic_status")["program_ready"]
    assert call("degree_audit", id="A")["listed_credits"] == 3
    assert call("grade_simulate", score=90, credits=2)["weighted_average"] == 90
    call("notification_ack", id="missing", fail=True)
    call(
        "memory_put", id="v", text="上课", source="user", model="demo", embedding=[1, 0]
    )
    assert call("search", q="课程安排", model="demo", embedding=[1, 0])["total"] == 1
    assert call("program_search", q="人工智能")["total"] == 0
    call("degree_audit", id="B", fail=True)
    # Quiet hours include the current hour. Only the imminent assignment may pass.
    hour = (int(time.time()) // 3600 + 8) % 24
    env["CAMPUS_QUIET"] = f"{hour},{(hour + 2) % 24}"
    work = {
        "title": "urgent",
        "id": "x",
        "subStatus": "未提交",
        "end_time": datetime.datetime.fromtimestamp(
            time.time() + 3600, datetime.UTC
        ).isoformat(),
    }
    db.execute(
        "update dataset_row set payload=? where dataset='homework'", (json.dumps(work),)
    )
    db.commit()
    cli("tick")
    quiet = json.loads(cli("inbox"))["data"]
    assert len(quiet) == 1 and quiet[0]["urgent"]
    work["subStatus"] = "已提交"
    db.execute(
        "update dataset_row set payload=? where dataset='homework'", (json.dumps(work),)
    )
    db.execute("update sync_state set last_success_at=0 where dataset like 'rooms:%'")
    db.commit()
    assert not call("room_find", term="T", building="1", week=1, day=1, period=1)[
        "verified"
    ]
    env["CAMPUS_QUIET"] = "0,0"
    cli("tick")
    cli("tick")
    notices = json.loads(cli("inbox"))["data"]
    manual = [v for v in notices if v["title"] == "demo"]
    assert len(manual) == 1
    call("notification_ack", id=manual[0]["id"])
    assert any(n["seen"] for n in call("notification_list")["data"])
    p.stdin.close()
    p.wait(timeout=5)
    env.update(CAMPUS_COHORT="2027", CAMPUS_PROGRAM_IDS="A,B,C")
    p = launch()
    connect()
    assert not call("program_search")["total"]
    assert not call("search", q="测试")["total"]
    call("program_compare", id="A", other="B", fail=True)
    call("degree_audit", id="A", fail=True)
    for year, usage in [("2027", "training_only"), ("2026", "active")]:
        call(
            "program_import",
            id="C",
            title="历史",
            term=year,
            usage=usage,
            source="fixture",
            courses=[{"code": "T", "name": "历史", "category": "必修", "credits": 3}],
            fail=True,
        )
    p.stdin.close()
    p.wait(timeout=5)
    env.update(CAMPUS_AGENT_ALLOW="memory", CAMPUS_AGENT_ACCOUNT="other")
    p = launch()
    assert len(connect()) == 3
    assert call("memory_list")["total"] == 0
    p.stdin.close()
    p.wait(timeout=5)
    assert db.execute("select count(*) from assistant_item").fetchone()[0] > 0
    snapshot.backup(db)
    assert db.execute(
        "select count(*) from sqlite_master where name='assistant_item'"
    ).fetchone() == (0,)
    assert db.execute("select count(*) from account").fetchone() == (2,)
    snapshot.close()
    db.close()
    print("stdio smoke OK")
