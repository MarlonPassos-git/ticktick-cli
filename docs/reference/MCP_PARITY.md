# CLI and MCP coverage

This fork's `next` branch combines the seven changes in the [review index](https://github.com/MarlonPassos-git/ticktick-cli/pull/1). Run `ticktick-cli mcp --extended` to use them over stdio, or add `--extended` to an existing HTTP launch command. Restart the client to refresh its tools.

| Interface | CLI data operations available | MCP tools | Resources |
| --- | ---: | ---: | ---: |
| Default server, tools alone | 59 of 68 | 57 | 4 |
| Default server including profile and settings resources | 61 of 68 | 57 | 4 |
| Extended server, tools alone | 68 of 68 | 74 | 4 |

The count covers the 68 leaf commands that operate on TickTick data at `b7461b8`. It excludes the six local commands `login`, `logout`, `init`, `mcp`, `completions` and `usage`. The CLI keeps responsibility for credentials, shell setup, server startup and help. Coverage measures available operations. The transports, response envelopes and failure handling differ.

## Operation map

Within each row the tools follow CLI order. **Bold** names add a previously missing operation or a tool for a resource-only operation. The count includes each leaf once, even when it also has a batch or date-range variant.

| CLI group | Commands | Count | Extended MCP tools |
| --- | --- | ---: | --- |
| `task` | list, get, add, edit, complete, delete, move | 7 | `list_tasks`, `get_task`, `add_task`, `edit_task`, `complete_task`, `delete_task`, `move_task` |
| `task` | assign, unassign, subtask, unparent, search, filter, trash | 7 | `assign_task`, `unassign_task`, `set_subtask`, `unparent_task`, `search_tasks`, `filter_tasks`, `list_trash` |
| `task comment` | list, add, delete | 3 | `list_comments`, `add_comment`, `delete_comment` |
| `project` | list, archive, unarchive, members | 4 | `list_projects`, **`archive_projects`**, **`unarchive_projects`**, `list_project_members` |
| `project` | get, add, edit, delete | 4 | `get_project`, `add_project`, `edit_project`, `delete_project` |
| `project column` | list, add, edit | 3 | `list_columns`, `add_column`, `edit_column` |
| `tag` | list, add, delete, rename, edit, merge | 6 | `list_tags`, `add_tags`, `delete_tags`, `rename_tag`, `edit_tag`, `merge_tags` |
| `folder` | list, add, delete, rename | 4 | `list_folders`, `add_folder`, `delete_folders`, `rename_folder` |
| `filter` | list, add, edit, delete | 4 | `list_filters`, `add_filter`, `edit_filter`, `delete_filters` |
| `habit` | list, add, delete, edit, checkin, log, archive, unarchive | 8 | `list_habits`, `add_habit`, `delete_habits`, `edit_habit`, `checkin_habit`, `habit_log`, `archive_habits`, **`unarchive_habits`** |
| `habit section` | list, add, delete, rename | 4 | `manage_habit_sections` with the command as `action` |
| `calendar` | list, events | 2 | `list_calendars`, `list_events` |
| `countdown` | list | 1 | `list_countdowns` |
| `focus` | status, stats, log, timeline | 4 | `focus_status`, `focus_stats`, `focus_log`, `focus_timeline` |
| `focus` | start, pause, resume, stop | 4 | **`focus_start`**, **`focus_pause`**, **`focus_resume`**, **`focus_stop`** |
| Account | profile, settings, sync | 3 | **`get_profile`**, **`get_settings`**, `sync_account` |

The remaining nine tools are six batch variants (`add_tasks`, `edit_tasks`, `move_tasks`, `delete_tasks`, `set_subtasks`, `unparent_tasks`), two CLI-style date queries (`query_events`, `query_focus_log`) and the existing MCP-only `focus_save` for historical records.

## How to compare behavior

- Create a single weekly task by setting `repeat` to `RRULE:FREQ=WEEKLY;INTERVAL=1;BYDAY=TH`. Preview it with `dry_run: true`. The [recurrence example](https://github.com/MarlonPassos-git/ticktick-cli/pull/2) includes the expected timezone, start and end. For a first-week exception, set the start to the first date that actually occurs.
- Use `get_task` to inspect the raw `repeatFlag`. Omit `repeat` and `clear_repeat` on unrelated edits. Clear a rule only with `clear_repeat: true`. Use `complete_task` once to finish an occurrence and read the original ID again. Only the service can advance an occurrence. If the outcome is unclear, retry reads and check completed history before considering another write.
- Use arrays for CLI multi-value or stdin input. `complete_task` takes `task_ids` grouped by project. For batch edits and creates, check the ordered results before retrying anything. `move_tasks` uses one write and can read each destination with `fetch_tasks: true`. Existing bulk tools vary in whether they stop after a failure. A transport success alone cannot establish that every item succeeded.
- Set `reminders: []` to omit the default alert on creation or to clear existing alerts. Set `tags: []` to clear tags. Editing `items` replaces the checklist with unchecked entries. Set `remove_folder: true` to detach a project from its folder.
- For CLI-style time windows use `query_events` or `query_focus_log`. Both take optional UTC calendar dates. Calendar ends at the supplied midnight. Focus includes the whole end date. In extended mode, completed tasks across all projects default to 50 results and habit history starts 30 days ago in UTC.
- V2-backed tools still need a valid session. Starting a timer and saving a historical focus record are separate operations. Calendar access is read-only. Scheduling a task does not create an external meeting or send invitations.

Run `make check` to check formatting, Clippy and the offline suite. The integration cases in `tests/mcp_parity.rs` use a mock API to test combinations across changes. The ignored live API tests can modify account data and are excluded from this check.
