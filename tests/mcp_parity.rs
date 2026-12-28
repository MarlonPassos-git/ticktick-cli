//! Cross-feature behavior on the integration branch.

mod common;

use common::{HEX_PROJECT, McpBuilder, v1};
use httpmock::prelude::*;
use serde_json::json;

const RULE: &str = "RRULE:FREQ=WEEKLY;INTERVAL=1;BYDAY=TH";

#[test]
fn batch_previews_keep_the_weekly_rule_and_apply_cli_date_inference() {
    let server = MockServer::start();
    let unexpected = server.mock(|when, then| {
        when.any_request();
        then.status(500);
    });
    let mut c = McpBuilder::new(&server).extended().start();
    let rows = c
        .call_tool(
            "add_tasks",
            json!({"tasks":[
                {"title":"Review","project":"Inbox","start":"2027-01-07T13:30","duration":"30m",
                 "timezone":"America/Sao_Paulo","repeat":RULE,"reminders":[],"dry_run":"yes"},
                {"title":"Prepare","start":"2027-01-06T13:30","due":"2027-01-07","dry_run":true}
            ]}),
        )
        .ok()
        .json();
    let review = &rows[0]["data"];
    assert_eq!(review["dryRun"], true);
    assert_eq!(review["repeatFlag"], RULE);
    assert_eq!(review["dueDate"], "2027-01-07T14:00:00.000-0300");
    assert_eq!(review["reminders"], json!([]));
    assert_eq!(rows[1]["data"]["isAllDay"], false);
    unexpected.assert_calls(0);
}

#[test]
fn batch_edits_can_schedule_clear_and_preserve_independent_rules() {
    let server = MockServer::start();
    let schedule = server.mock(|when, then| {
        when.method(POST).path(v1("/task/a")).json_body(json!({
            "taskId":"a","projectId":HEX_PROJECT,"repeatFlag":RULE,
            "startDate":"2027-01-07T13:30:00.000-0300",
            "dueDate":"2027-01-07T14:00:00.000-0300",
            "isAllDay":false,"timeZone":"America/Sao_Paulo"
        }));
        then.status(200).json_body(json!({"id":"a"}));
    });
    let clear = server.mock(|when, then| {
        when.method(POST).path(v1("/task/b")).json_body(json!({
            "taskId":"b","projectId":HEX_PROJECT,"repeatFlag":null,"desc":null
        }));
        then.status(200).json_body(json!({"id":"b"}));
    });
    let preserve = server.mock(|when, then| {
        when.method(POST).path(v1("/task/c")).json_body(json!({
            "taskId":"c","projectId":HEX_PROJECT,"isAllDay":false
        }));
        then.status(200).json_body(json!({"id":"c"}));
    });
    let mut c = McpBuilder::new(&server).extended().start();
    c.call_tool(
        "edit_tasks",
        json!({"tasks":[
            {"task_id":"a","project":HEX_PROJECT,"repeat":RULE,"start":"2027-01-07T13:30",
             "duration":"30m","timezone":"America/Sao_Paulo"},
            {"task_id":"b","project":HEX_PROJECT,"clear_repeat":"yes","clear_desc":true},
            {"task_id":"c","project":HEX_PROJECT,"all_day":"false"}
        ]}),
    )
    .ok();
    schedule.assert();
    clear.assert();
    preserve.assert();
}

#[test]
fn completion_uses_one_dedicated_request_and_readback_keeps_the_server_rule() {
    let server = MockServer::start();
    let complete = server.mock(|when, then| {
        when.method(POST)
            .path(v1(&format!("/project/{HEX_PROJECT}/task/a/complete")));
        then.status(204);
    });
    let read = server.mock(|when, then| {
        when.method(GET)
            .path(v1(&format!("/project/{HEX_PROJECT}/task/a")));
        then.status(200)
            .json_body(json!({"id":"a","projectId":HEX_PROJECT,
          "status":0,"repeatFlag":RULE,"dueDate":"2027-01-14T14:00:00.000-0300"}));
    });
    let unexpected = server.mock(|when, then| {
        when.any_request();
        then.status(500);
    });
    let mut c = McpBuilder::new(&server).extended().start();
    let args = json!({"task_id":"a","project":HEX_PROJECT});
    c.call_tool("complete_task", args.clone()).ok();
    let result = c.call_tool("get_task", args).ok().json();
    assert_eq!(result["repeatFlag"], RULE);
    assert_eq!(result["status"], 0);
    assert_eq!(result["dueDate"], "2027-01-14T14:00:00.000-0300");
    complete.assert();
    read.assert();
    unexpected.assert_calls(0);
}
