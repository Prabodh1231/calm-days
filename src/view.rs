//! HTML pages. Plain `format!` plus `esc()`. Every piece of user text goes through `esc()`.
use crate::approval::Change;
use crate::planner::NowTask;
use crate::repeat;
use crate::extra::{pulse, short_id};
use crate::store::{Completion, Item, ListRow, UndoRow};
use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};

/// Escape text for HTML (also safe inside double-quoted attributes).
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

const PRIO: [&str; 3] = ["Low", "Medium", "High"];

fn day_label(d: NaiveDate, today: NaiveDate) -> String {
    match (d - today).num_days() {
        0 => "Today".into(),
        1 => "Tomorrow".into(),
        -1 => "Yesterday".into(),
        _ => d.format("%a %-d %b").to_string(),
    }
}

fn time_label(t: NaiveTime) -> String {
    t.format("%-I:%M %p").to_string()
}

pub fn dt_label(d: NaiveDateTime, now: NaiveDateTime) -> String {
    format!("{}, {}", day_label(d.date(), now.date()), time_label(d.time()))
}

pub fn when_label(it: &Item, now: NaiveDateTime) -> String {
    match it.at_local() {
        None => "No date".into(),
        Some(a) if it.has_time => dt_label(a, now),
        Some(a) => format!("{} (all day)", day_label(a.date(), now.date())),
    }
}

/// A small line icon (inline SVG, so the app needs no icon font from the internet). Decorative: hidden from screen readers.
pub fn icon(name: &str) -> String {
    let d = match name {
        "leaf" => r#"<path d="M5 19c0-8.3 5.7-14 14-14 0 8.3-5.7 14-14 14Z"/><path d="m5 19 8-8"/>"#,
        "board" => r#"<rect x="3.5" y="4" width="5" height="16" rx="1.5"/><rect x="9.5" y="4" width="5" height="10" rx="1.5"/><rect x="15.5" y="4" width="5" height="13" rx="1.5"/>"#,
        "calendar" => r#"<rect x="3.5" y="5" width="17" height="15.5" rx="2.5"/><path d="M3.5 10h17M8 3v4M16 3v4"/>"#,
        "summary" => r#"<rect x="5" y="3.5" width="14" height="17" rx="2.5"/><path d="M8.5 8.5h7M8.5 12h7M8.5 15.5h4"/>"#,
        "search" => r#"<circle cx="11" cy="11" r="6.5"/><path d="m20 20-4.2-4.2"/>"#,
        "sparkle" => r#"<path d="M12 3.5 13.9 9l5.6 2-5.6 2L12 18.5 10.1 13l-5.6-2 5.6-2Z"/>"#,
        "moon" => r#"<path d="M19.5 14.5A8 8 0 0 1 9.5 4.5a8 8 0 1 0 10 10Z"/>"#,
        "chip" => r#"<rect x="6.5" y="6.5" width="11" height="11" rx="2"/><path d="M10 3v3.5M14 3v3.5M10 17.5V21M14 17.5V21M3 10h3.5M3 14h3.5M17.5 10H21M17.5 14H21"/>"#,
        "database" => r#"<ellipse cx="12" cy="6" rx="7" ry="2.8"/><path d="M5 6v12c0 1.5 3.1 2.8 7 2.8s7-1.3 7-2.8V6M5 12c0 1.5 3.1 2.8 7 2.8s7-1.3 7-2.8"/>"#,
        "shield" => r#"<path d="M12 3.2 19 6v5.3c0 4.4-2.9 7.7-7 9.5-4.1-1.8-7-5.1-7-9.5V6Z"/><path d="m9 12 2.2 2.2L15.5 10"/>"#,
        "inbox" => r#"<path d="M4 13.5 6.2 5h11.6l2.2 8.5V19H4Z"/><path d="M4 13.5h4.5l1.2 2.3h4.6l1.2-2.3H20"/>"#,
        "todo" => r#"<circle cx="12" cy="12" r="7.5"/>"#,
        "doing" => r#"<circle cx="12" cy="12" r="7.5"/><path d="M12 4.5a7.5 7.5 0 0 1 0 15Z" fill="currentColor" stroke="none"/>"#,
        "done" => r#"<circle cx="12" cy="12" r="7.5"/><path d="m8.5 12.2 2.4 2.4 4.6-5"/>"#,
        "clock" => r#"<circle cx="12" cy="12" r="7.5"/><path d="M12 8v4.2l2.8 1.8"/>"#,
        "bell" => r#"<path d="M6.5 16.5v-5a5.5 5.5 0 0 1 11 0v5l1.5 1.5H5Z"/><path d="M10 20.5a2.2 2.2 0 0 0 4 0"/>"#,
        "repeat" => r#"<path d="m16.5 3.5 3 3-3 3"/><path d="M4.5 11.5v-1a4 4 0 0 1 4-4h11"/><path d="m7.5 20.5-3-3 3-3"/><path d="M19.5 12.5v1a4 4 0 0 1-4 4h-11"/>"#,
        "notes" => r#"<path d="M5 7h14M5 12h14M5 17h9"/>"#,
        "checklist" => r#"<rect x="4" y="4" width="16" height="16" rx="3"/><path d="m8.5 12.2 2.4 2.4 4.6-5"/>"#,
        "plus" => r#"<path d="M12 5v14M5 12h14"/>"#,
        "left" => r#"<path d="m14.5 6-6 6 6 6"/>"#,
        "right" => r#"<path d="m9.5 6 6 6-6 6"/>"#,
        "move" => r#"<path d="M5 8.5h13.5M15 5l3.5 3.5L15 12M19 15.5H5.5M9 12l-3.5 3.5L9 19"/>"#,
        "target" => r#"<circle cx="12" cy="12" r="7.5"/><circle cx="12" cy="12" r="3"/>"#,
        "pin" => r#"<path d="M12 21s-6.5-5.6-6.5-11a6.5 6.5 0 0 1 13 0c0 5.4-6.5 11-6.5 11Z"/><circle cx="12" cy="10" r="2.3"/>"#,
        "chat" => r#"<path d="M5 5.5h14a1.5 1.5 0 0 1 1.5 1.5v9a1.5 1.5 0 0 1-1.5 1.5H10l-4.5 3.5V17.5H5A1.5 1.5 0 0 1 3.5 16V7A1.5 1.5 0 0 1 5 5.5Z"/>"#,
        _ => "",
    };
    format!("<svg class=\"ic\" viewBox=\"0 0 24 24\" aria-hidden=\"true\" focusable=\"false\">{d}</svg>")
}

pub fn page(board: &str, title: &str, active: &str, body: &str) -> String {
    let nav = [("/", "Board", "board"), ("/calendar", "Calendar", "calendar"), ("/summary", "Summary", "summary")]
        .iter()
        .map(|(h, l, i)| {
            let cur = if *h == active { " aria-current=\"page\"" } else { "" };
            format!("<a href=\"{h}\"{cur}>{}<span>{l}</span></a>", icon(i))
        })
        .collect::<String>();
    let plan_cur = if active == "/plan" { " aria-current=\"page\"" } else { "" };
    format!(
        r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} - {board}</title>
<script>document.documentElement.dataset.theme=new URLSearchParams(location.search).get('theme')||localStorage.getItem('theme')||(matchMedia('(prefers-color-scheme: dark)').matches?'dark':'light');</script>
<link rel="stylesheet" href="/static/style.css">
</head><body class="{bodycls}">
<header class="top"><div class="top-l"><a class="brand" href="/" aria-label="Calm Days home"><span class="logo">{leaf}</span><span class="brand-t">Calm Days</span></a>
<nav aria-label="Main">{nav}</nav></div>
<div class="tools"><button id="cmdk-btn" type="button" class="cmdk-btn" aria-label="Open the command menu (Ctrl+K)">{search}<span class="hide-md">Commands</span><kbd>Ctrl K</kbd></button>
<button id="now-btn" type="button" class="ghost" title="What should I do now?">{target}<span class="btxt">What now?</span></button>
<button id="ai-btn" type="button" class="ghost" title="AI reader settings">{chip}<span class="btxt">AI reader</span></button>
<a class="btn primary plan-btn" href="/plan"{plan_cur}>{sparkle}<span>Plan my day</span></a>
<button id="theme" type="button" class="iconbtn" aria-label="Switch between light and dark mode" title="Switch between light and dark mode">{moon}</button></div></header>
<div id="banner" role="status" aria-live="polite"></div>
<main>{body}</main>
<footer class="foot"><div class="foot-l"><span>{database}SQLite &middot; saved on this PC</span><span>{shield}No internet &middot; the AI runs on this PC</span></div>
<span class="foot-r">The AI only reads your sentence. Big changes ask first.</span></footer>
<dialog id="move-dialog"><form method="dialog"><h2>Move to...</h2>
<p id="move-title" class="muted"></p>
<label for="move-when">New date and time</label>
<input id="move-when" type="datetime-local" required>
<div class="row"><button id="move-ok" type="button" class="primary">Move</button><button id="move-cancel" type="button">Cancel</button></div>
</form></dialog>
<dialog id="cardmove-dialog"><form method="dialog"><h2>Move card to...</h2>
<p id="cm-title" class="muted"></p>
<label for="cm-list">List</label><select id="cm-list"></select>
<label for="cm-pos">Position</label><select id="cm-pos"></select>
<div class="row"><button id="cm-ok" type="button" class="primary">Move</button><button id="cm-cancel" type="button">Cancel</button></div>
</form></dialog>
<dialog id="moveall-dialog"><form method="dialog"><h2>Move all cards</h2>
<p id="ma-title" class="muted"></p>
<label for="ma-list">Move them to</label><select id="ma-list"></select>
<div class="row"><button id="ma-ok" type="button" class="primary">Move all</button><button id="ma-cancel" type="button">Cancel</button></div>
</form></dialog>
<dialog id="ai-dialog" aria-labelledby="ai-h"><h2 id="ai-h">AI reader</h2>
<p>Reads your sentence with a small AI on your computer (Ollama). Falls back to simple rules.</p>
<p class="muted">It only suggests the title, date, time, priority, reminder, repeat and labels. You still press Add. It never changes cards you already have.</p>
<div class="aiform"><label class="aion"><input id="ai-on" type="checkbox"> Use the AI reader</label>
<label for="ai-model">Model name</label><input id="ai-model" type="text" maxlength="80" autocomplete="off" spellcheck="false">
<label for="ai-url">Ollama address (this computer only)</label><input id="ai-url" type="text" maxlength="60" autocomplete="off" spellcheck="false"></div>
<p id="ai-status" class="muted" role="status" aria-live="polite"></p>
<div class="row"><button id="ai-save" type="button" class="primary">Save</button><button id="ai-check" type="button">Check it works</button><button id="ai-close" type="button">Close</button></div></dialog>
<dialog id="now-dialog"><h2>What should I do now?</h2><div id="now-body"></div>
<div class="row"><button id="now-open" type="button" class="primary" hidden>Open card</button><button id="now-done" type="button" hidden>Mark done</button><button id="now-close" type="button">Close</button></div></dialog>
<dialog id="confirm-dialog" aria-labelledby="confirm-h"><h2 id="confirm-h">Please confirm</h2>
<ul id="confirm-lines"></ul><p class="muted">Nothing has changed yet. It changes only if you press Approve.</p>
<div class="row"><button id="confirm-ok" type="button" class="primary">Approve</button><button id="confirm-cancel" type="button">Cancel</button></div></dialog>
<div id="cmdk" class="cmdk" hidden><div class="cmdk-box" role="dialog" aria-modal="true" aria-label="Command menu">
<input id="cmdk-input" type="text" autocomplete="off" spellcheck="false" placeholder="Type a command or search cards..." aria-label="Command menu search" aria-controls="cmdk-list">
<ul id="cmdk-list" role="listbox" aria-label="Results"></ul>
<p class="cmdk-hint muted"><kbd>&#8593;</kbd> <kbd>&#8595;</kbd> to choose, <kbd>Enter</kbd> to run, <kbd>Esc</kbd> to close. Press <kbd>?</kbd> for all shortcuts.</p></div></div>
<dialog id="help-dialog" aria-labelledby="help-h"><h2 id="help-h">Keyboard shortcuts</h2>
<table class="keys"><tbody>
<tr><td><kbd>Ctrl</kbd> + <kbd>K</kbd></td><td>Command menu: search cards, run actions, add a card</td></tr>
<tr><td><kbd>C</kbd></td><td>New card (goes to the Inbox)</td></tr>
<tr><td><kbd>/</kbd></td><td>Search cards</td></tr>
<tr><td><kbd>G</kbd> then <kbd>B</kbd> / <kbd>C</kbd> / <kbd>S</kbd></td><td>Go to Board / Calendar / Summary</td></tr>
<tr><td><kbd>E</kbd></td><td>Open the card you are pointing at or have selected</td></tr>
<tr><td><kbd>?</kbd></td><td>Show this sheet</td></tr>
<tr><td><kbd>Esc</kbd></td><td>Close a menu, sheet or card</td></tr>
</tbody></table><p class="muted">Shortcuts pause while you type in a box.</p>
<div class="row"><button id="help-close" type="button" class="primary">Close</button></div></dialog>
<aside id="panel" aria-label="Card details" hidden></aside>
<div id="toast" role="status" aria-live="polite" hidden></div>
<script src="/static/app.js"></script>
</body></html>"##,
        title = esc(title),
        board = esc(board),
        nav = nav,
        body = body,
        plan_cur = plan_cur,
        leaf = icon("leaf"),
        search = icon("search"),
        target = icon("target"),
        chip = icon("chip"),
        sparkle = icon("sparkle"),
        moon = icon("moon"),
        database = icon("database"),
        shield = icon("shield"),
        bodycls = match active { "/" => "pg-board", "/calendar" => "pg-cal", "/plan" => "pg-plan", _ => "pg-summary" }
    )
}

/// "1 suggested change is waiting for your approval." / "3 suggested changes are waiting ..."
pub fn pending_text(n: usize) -> String {
    if n == 1 { "1 suggested change is waiting for your approval.".into() } else { format!("{n} suggested changes are waiting for your approval.") }
}

/// What the approval dialog on the board shows for one waiting change.
pub fn confirm_json(c: &Change, now: NaiveDateTime) -> serde_json::Value {
    let (title, lines) = change_lines(c, now);
    serde_json::json!({ "title": title, "lines": lines })
}

/// Short due text for a card face: "Today, 5:00 PM", "Tomorrow", "Mon 30 Nov".
pub fn due_text(it: &Item, now: NaiveDateTime) -> String {
    match it.at_local() {
        None => String::new(),
        Some(a) if it.has_time => dt_label(a, now),
        Some(a) => day_label(a.date(), now.date()),
    }
}

/// Which due filter a card belongs to: done, overdue, today, week, later or none.
pub fn due_class(it: &Item, now: NaiveDateTime) -> &'static str {
    if it.done {
        return "done";
    }
    if it.is_overdue(now) {
        return "overdue";
    }
    match it.at_local().map(|a| (a.date() - now.date()).num_days()) {
        None => "none",
        Some(0) => "today",
        Some(n) if n > 0 && n <= 7 => "week",
        _ => "later",
    }
}

pub fn card_html(it: &Item, now: NaiveDateTime) -> String {
    let labels: String = it.label_keys().iter().map(|l| format!("<span class=\"lbl {l}\" title=\"{l}\"><span class=\"sr\">{l} label</span></span>")).collect();
    let lbls = if labels.is_empty() { String::new() } else { format!("<div class=\"lbls\">{labels}</div>") };
    let dc = due_class(it, now);
    let p = it.priority.clamp(0, 2);
    let pri = format!("<span class=\"pri p{p}\">{}</span>", PRIO[p as usize]);
    let mut meta = String::new();
    if it.is_event() {
        meta.push_str(&format!("<span class=\"chip fixed\">{}Fixed event</span>", icon("pin")));
    }
    if it.at.is_some() {
        let cls = match dc {
            "overdue" => " overdue",
            "today" => " today",
            "done" => " okdue",
            _ => "",
        };
        let word = if dc == "overdue" { "Overdue: " } else { "Due " };
        meta.push_str(&format!("<span class=\"chip due{cls}\">{}{}{}</span>", icon("clock"), word, esc(&due_text(it, now))));
    }
    if !it.checklist.is_empty() {
        let n = it.checklist.iter().filter(|c| c.d).count();
        let full = if n == it.checklist.len() { " full" } else { "" };
        meta.push_str(&format!("<span class=\"chip chk{full}\" title=\"Checklist\">{}{n}/{}</span>", icon("checklist"), it.checklist.len()));
    }
    if let Some(r) = &it.repeat {
        meta.push_str(&format!("<span class=\"chip icon\" role=\"img\" title=\"Repeats: {t}\" aria-label=\"Repeats: {t}\">{}</span>", icon("repeat"), t = esc(&repeat::describe(r))));
    }
    if it.remind_at.is_some() && !it.done {
        meta.push_str(&format!("<span class=\"chip icon bellchip\" role=\"img\" title=\"Has a reminder\" aria-label=\"Has a reminder\">{}</span>", icon("bell")));
    }
    if !it.notes.trim().is_empty() {
        meta.push_str(&format!("<span class=\"chip icon\" role=\"img\" title=\"Has notes\" aria-label=\"Has notes\">{}</span>", icon("notes")));
    }
    let cid = short_id(it.id);
    let q = format!("{} {} {}", cid, it.title, it.notes).to_lowercase();
    let cyc = match crate::extra::cycle_choice(&it.cycle, now.date()) {
        "this" => "<span class=\"chip cyc\" title=\"In this week's cycle\">This week</span>",
        "next" => "<span class=\"chip cyc\" title=\"In next week's cycle\">Next week</span>",
        _ => "",
    };
    format!(
        "<article class=\"bcard{done}\" draggable=\"true\" tabindex=\"0\" role=\"button\" aria-label=\"Open card: {t}\" data-id=\"{id}\" data-labels=\"{lab}\" data-due=\"{dc}\" data-q=\"{q}\">{lbls}<div class=\"chead\"><div class=\"ctitle\">{t}</div>{pri}</div><div class=\"meta\"><span class=\"cid\" title=\"Card id\">{cid}</span>{cyc}{meta}</div><button type=\"button\" class=\"cmove\" data-id=\"{id}\" data-title=\"{t}\" aria-label=\"Move {t} to another list\" title=\"Move to...\">{mv}</button></article>",
        done = if it.done { " is-done" } else { "" },
        mv = icon("move"),
        t = esc(&it.title),
        id = it.id,
        lab = esc(&it.labels),
        q = esc(&q),
    )
}

const LABEL_NAMES: [&str; 6] = ["green", "yellow", "orange", "red", "purple", "blue"];

pub fn board_page(board: &str, lists: &[ListRow], cards: &[Item], pending: usize, now: NaiveDateTime) -> String {
    let lists_json = serde_json::to_string(&lists.iter().map(|l| serde_json::json!({"id": l.id, "name": l.name})).collect::<Vec<_>>()).unwrap_or_default();
    let n_lists = lists.len();
    let mut cols = String::new();
    for (i, l) in lists.iter().enumerate() {
        let mine: Vec<&Item> = cards.iter().filter(|c| c.list_id == l.id).collect();
        let html: String = mine.iter().map(|c| card_html(c, now)).collect();
        let lname = l.name.trim().to_lowercase();
        let tick = if l.done_list {
            format!("<span class=\"licon tick\" title=\"Cards moved here count as done\">{}<span class=\"sr\">Done list</span></span>", icon("done"))
        } else {
            let i = if lname == "inbox" { "inbox" } else if lname == "doing" || lname.contains("progress") { "doing" } else { "todo" };
            format!("<span class=\"licon l-{i}\">{}</span>", icon(i))
        };
        let left = if i > 0 { format!("<button type=\"button\" class=\"l-left\" data-id=\"{}\">Move list left</button>", l.id) } else { String::new() };
        let right = if i + 1 < n_lists { format!("<button type=\"button\" class=\"l-right\" data-id=\"{}\">Move list right</button>", l.id) } else { String::new() };
        let all = if n_lists > 1 { format!("<button type=\"button\" class=\"l-moveall\" data-id=\"{}\" data-name=\"{}\">Move all cards to...</button>", l.id, esc(&l.name)) } else { String::new() };
        cols.push_str(&format!(
            r##"<section class="list" data-id="{id}" aria-label="List: {n}">
<div class="lhead">{tick}<input class="lname" type="text" maxlength="60" value="{n}" data-id="{id}" aria-label="List name"><span class="count" aria-label="{c} cards">{c}</span>
<details class="lmenu"><summary aria-label="Actions for list {n}">&#8943;</summary><div class="menu">{left}{right}{all}<button type="button" class="l-archive" data-id="{id}" data-name="{n}">Archive this list</button></div></details></div>
<div class="cards" data-list="{id}">{html}</div>
<div class="adder"><button type="button" class="add-open" data-list="{id}">+ Add a card</button>
<div class="add-form" hidden><textarea class="add-text" rows="2" maxlength="500" placeholder="Try: Remind me to call John tomorrow at 5 PM" aria-label="Describe the card in a plain sentence"></textarea>
<div class="prev" aria-live="polite"></div>
<p class="muted aihint">Reads your sentence with a small AI on your computer (Ollama). Falls back to simple rules.</p>
<div class="row"><button type="button" class="add-read primary">Read it</button><button type="button" class="add-save primary" hidden>Add card</button><button type="button" class="add-cancel">Cancel</button></div></div></div>
</section>"##,
            id = l.id,
            n = esc(&l.name),
            c = mine.len(),
            html = html,
            tick = tick,
            left = left,
            right = right,
            all = all,
        ));
    }
    cols.push_str("<section class=\"list addlist\"><button type=\"button\" id=\"addlist-open\">+ Add another list</button><form id=\"addlist-form\" hidden><input id=\"addlist-name\" type=\"text\" maxlength=\"60\" placeholder=\"List name\" aria-label=\"New list name\"><div class=\"row\"><button type=\"submit\" class=\"primary\">Add list</button><button type=\"button\" id=\"addlist-cancel\">Cancel</button></div></form></section>");
    let label_opts: String = LABEL_NAMES.iter().map(|l| format!("<option value=\"{l}\">{l}</option>")).collect();
    let proposals = if pending > 0 {
        format!("<p class=\"notice\">{}{} <a href=\"/plan\">{}</a></p>", icon("shield"), pending_text(pending), if pending == 1 { "Review it" } else { "Review them" })
    } else {
        String::new()
    };
    let welcome = if cards.is_empty() {
        "<div class=\"welcome\"><b>This board is empty.</b> Add a card with Quick add above or in any list, or <button type=\"button\" id=\"sample\">Load sample board</button></div>"
    } else {
        ""
    };
    let today = now.date();
    let (cyc_done, cyc_total) = crate::extra::cycle_stats(cards, today);
    let next_n = cards.iter().filter(|c| !c.archived && crate::extra::cycle_choice(&c.cycle, today) == "next").count();
    let cycle_bar = if cyc_total == 0 {
        format!("<div class=\"cyclebar\"><b>This week</b><span class=\"muted\">{}</span><span class=\"muted\">Next week: {next_n}</span></div>", if cards.is_empty() { "No cards yet. Open a card and set <i>Plan for</i> to <i>This week</i>." } else { "None of your cards are in this week yet. Open a card and set <i>Plan for</i> to <i>This week</i> to add it." })
    } else {
        format!(
            "<div class=\"cyclebar\"><b>This week</b><span class=\"num\">{cyc_done} of {cyc_total} done</span><div class=\"bar2\" role=\"progressbar\" aria-valuemin=\"0\" aria-valuemax=\"{cyc_total}\" aria-valuenow=\"{cyc_done}\" aria-label=\"This week's cycle\"><i style=\"width:{}%\"></i></div><span class=\"muted num\">Next week: {next_n}</span></div>",
            100 * cyc_done / cyc_total
        )
    };
    // Quick add: one sentence, read into chips, saved to the first list (the Inbox) only when you press Add card.
    let (qa_list, qa_name) = lists.first().map_or((String::new(), "your Inbox".to_string()), |l| (l.id.to_string(), esc(&l.name)));
    let quick = format!(
        r##"<section class="qa-card" aria-labelledby="qa-h">
<div class="qa-head"><h2 id="qa-h">{chat}Quick add</h2><button type="button" class="ai-open ai-chip" title="AI reader settings">{chip}<span>AI reader &middot; on this PC</span></button></div>
<div class="add-form qa" data-list="{qa_list}">
<div class="qa-row"><label class="qa-input">{pen}<span class="sr">Describe the card in a plain sentence</span><input class="add-text" type="text" maxlength="500" placeholder="Remind me to call John tomorrow at 5 PM" autocomplete="off"></label>
<div class="qa-btns"><button type="button" class="add-save primary" hidden>{plus}Add card</button><button type="button" class="add-read primary">Read it</button><button type="button" class="add-cancel ghost">Clear</button></div></div>
<div class="prev" aria-live="polite"></div>
<p class="qa-note">Type a sentence like &#39;call John tomorrow at 5 PM&#39;. Dates like 12/11 mean 12 November. Nothing is saved until you press <b>Add card</b>. New cards go to {qa_name}.</p>
</div></section>"##,
        chat = icon("sparkle"),
        chip = icon("chip"),
        pen = icon("chat"),
        plus = icon("plus"),
    );
    let body = format!(
        r##"<div class="pagehead"><div class="ph-title"><input id="board-name" class="board-name" type="text" maxlength="60" value="{bn}" aria-label="Board name (click to rename)"></div>{cycle_bar}</div>
{quick}{proposals}{welcome}
<div class="bar"><label class="searchbox">{search}<input id="q" type="search" placeholder="Search cards" aria-label="Search cards"></label>
<select id="f-label" aria-label="Filter by label"><option value="">All labels</option>{label_opts}</select>
<select id="f-due" aria-label="Filter by due date"><option value="">Any due date</option><option value="overdue">Overdue</option><option value="today">Due today</option><option value="week">Due in 7 days</option><option value="none">No due date</option></select>
<button type="button" id="f-clear" class="ghost">Clear</button><span id="f-count" class="muted" aria-live="polite"></span></div>
<div id="nomatch" class="nomatch" hidden><b>No cards match.</b> <button type="button" id="nm-clear">Clear</button></div>
<div class="board" id="board" data-lists="{lj}">{cols}</div>"##,
        lj = esc(&lists_json),
        bn = esc(board),
        search = icon("search"),
        cycle_bar = cycle_bar,
    );
    page(board, "Board", "/", &body)
}

pub fn now_task_list(items: &[Item]) -> Vec<NowTask> {
    items
        .iter()
        .filter(|i| !i.is_event() && !i.done)
        .map(|i| NowTask { id: i.id, at: i.at_local(), has_time: i.has_time, dur: i.dur_min, priority: i.priority })
        .collect()
}

pub fn calendar_page(board: &str, items: &[Item], week: bool, date: NaiveDate, now: NaiveDateTime) -> String {
    crate::calview::calendar_page(board, items, if week { "week" } else { "day" }, date, now)
}

pub fn change_lines(c: &Change, now: NaiveDateTime) -> (String, Vec<String>) {
    match c {
        Change::Move { moves } | Change::Plan { moves } => {
            let name = if matches!(c, Change::Plan { .. }) { "Suggested plan" } else { "Move" };
            let lines = moves
                .iter()
                .map(|m| match m.from {
                    Some(f) => format!("Move \"{}\" from {} to {}", m.title, dt_label(f, now), dt_label(m.to, now)),
                    None => format!("Schedule \"{}\" at {}", m.title, dt_label(m.to, now)),
                })
                .collect();
            (name.into(), lines)
        }
        Change::MoveCards { moves } => (
            "Move cards".into(),
            moves.iter().map(|m| format!("Move \"{}\" from {} to {}", m.title, m.from_list, m.to_list)).collect(),
        ),
        Change::ArchiveList { name, cards, .. } => ("Archive list".into(), vec![format!("Archive the list \"{name}\" and its {cards} card{}", if *cards == 1 { "" } else { "s" })]),
        Change::Delete { titles, .. } => ("Delete".into(), titles.iter().map(|t| format!("Delete \"{t}\"")).collect()),
        Change::EditFuture { title, priority, id } => {
            let mut l = vec![format!("Change all future repeats of item #{id}")];
            if let Some(t) = title {
                l.push(format!("New title: \"{t}\""));
            }
            if let Some(p) = priority {
                l.push(format!("New priority: {}", PRIO[(*p).clamp(0, 2) as usize]));
            }
            ("Edit all future".into(), l)
        }
        Change::EditSeries { lines, .. } => ("Change how a card repeats".into(), lines.clone()),
    }
}

/// The tag on a waiting change: its kind in two words, and whether it removes cards.
fn change_kind(c: &Change) -> (&'static str, bool) {
    match c {
        Change::Plan { .. } => ("Time blocks", false),
        Change::Move { .. } => ("Reschedule", false),
        Change::MoveCards { .. } => ("Bulk move", false),
        Change::ArchiveList { .. } => ("Archive", false),
        Change::Delete { .. } => ("Deletes cards", true),
        Change::EditFuture { .. } | Change::EditSeries { .. } => ("Repeat change", false),
    }
}

pub fn plan_page(board: &str, pending: &[(i64, Change)], undo: &[UndoRow], now: NaiveDateTime) -> String {
    let props = if pending.is_empty() {
        "<p class=\"empty-note\">No suggestions waiting. Press <b>Plan my day</b> above to get one.</p>".to_string()
    } else {
        pending
            .iter()
            .map(|(id, c)| {
                let (name, lines) = change_lines(c, now);
                let (kind, danger) = change_kind(c);
                let li: String = lines.iter().map(|l| format!("<li>{}</li>", esc(l))).collect();
                let n = lines.len();
                let note = if danger { "This deletes cards. Read the list before you approve." } else { "Nothing changes until you press Approve." };
                format!(
                    "<article class=\"prop{dcls}\"><header class=\"prop-h\"><h3>{name}</h3><span class=\"badge{dcls}\">{kind}</span></header><p class=\"prop-n\">{n} change{s}</p><ul class=\"prop-lines\">{li}</ul><footer class=\"prop-f\"><span class=\"prop-note\">{note}</span><div class=\"row\"><button type=\"button\" class=\"cancel ghost\" data-pid=\"{id}\">Cancel</button><button type=\"button\" class=\"approve primary{dcls}\" data-pid=\"{id}\">Approve</button></div></footer></article>",
                    name = esc(&name),
                    dcls = if danger { " danger" } else { "" },
                    s = if n == 1 { "" } else { "s" },
                )
            })
            .collect()
    };
    let log = if undo.is_empty() {
        "<p class=\"muted\">Nothing yet.</p>".to_string()
    } else {
        let li: String = undo
            .iter()
            .map(|u| {
                if u.undone {
                    format!("<li><s>{}</s> <span class=\"muted\">undone</span></li>", esc(&u.desc))
                } else {
                    format!("<li><span>{}</span> <button type=\"button\" class=\"undo ghost\" data-uid=\"{}\">Undo</button></li>", esc(&u.desc), u.id)
                }
            })
            .collect();
        format!("<ul class=\"log\">{li}</ul>")
    };
    let eyebrow = if pending.is_empty() { "Suggestions only &middot; nothing changes until you approve" } else { "Approval required &middot; no cards changed yet" };
    let body = format!(
        r#"<p><a class="backlink" href="/">{left}Back to board</a></p>
<section class="plan-hero"><div class="ph-text"><span class="eyebrow">{shield}{eyebrow}</span>
<h1>Plan my day</h1>
<p class="lead">The planner only makes suggestions. <b>Everything under "Waiting for your approval" is waiting for you. Nothing changes until you press Approve.</b></p></div>
<div class="ph-acts"><button id="plan-missed" type="button">Reschedule missed tasks</button><button id="plan-day" type="button" class="primary">{sparkle}Plan my day</button></div>
<p class="ph-how">How it chooses: higher priority and nearer deadlines go first. Each task gets the earliest free gap between 9:00 AM and 6:00 PM in the next 7 days. It never lands on top of a fixed event.</p></section>
<div class="sec-h"><h2>Waiting for your approval</h2><span class="count">{n}</span></div>
<div class="props">{props}</div>
<h2 class="sec-gap">Recent changes</h2><section class="panelbox">{log}</section>"#,
        left = icon("left"),
        shield = icon("shield"),
        sparkle = icon("sparkle"),
        n = pending.len(),
    );
    page(board, "Plan my day", "/plan", &body)
}

/// Plain-words observations from the numbers. Pure, so it can be tested.
pub fn insights(done_today: usize, done_week: usize, high_done_week: usize, overdue: usize, overdue_high: usize, busiest: Option<(NaiveDate, usize)>, now: NaiveDate) -> Vec<String> {
    let mut v = Vec::new();
    if done_today > 0 {
        v.push(format!("You finished {done_today} today. Nice work."));
    } else {
        v.push("Nothing finished yet today. Pick one small task to start.".into());
    }
    if done_week > 0 {
        v.push(format!("{done_week} done in the last 7 days, about {:.1} a day.", done_week as f64 / 7.0));
        if high_done_week * 2 >= done_week {
            v.push("Half or more of what you finished was high priority. Good focus.".into());
        }
    }
    if overdue_high > 0 {
        v.push(format!("{overdue_high} overdue task(s) are high priority. Start there."));
    } else if overdue > 0 {
        v.push(format!("{overdue} task(s) are overdue. Use 'Reschedule missed tasks' on the Plan page."));
    } else {
        v.push("Nothing is overdue.".into());
    }
    if let Some((d, n)) = busiest {
        if n >= 3 {
            v.push(format!("{} looks busy with {n} items. Consider moving one.", day_label(d, now)));
        }
    }
    v
}

pub fn summary_page(board: &str, items: &[Item], comps_today: &[Completion], comps_week: &[Completion], now: NaiveDateTime) -> String {
    summary_page_with(board, items, comps_today, comps_week, &[], now)
}

/// `not_started` = ids of the lists whose cards count as "not started" for the Weekly Pulse (Inbox and the first open list).
pub fn summary_page_with(board: &str, items: &[Item], comps_today: &[Completion], comps_week: &[Completion], not_started: &[i64], now: NaiveDateTime) -> String {
    let today = now.date();
    let monday = crate::extra::week_start(today).and_hms_opt(0, 0, 0).unwrap_or_default();
    let done_this_week = comps_week.iter().filter(|c| c.done_at >= crate::store::to_utc(monday)).count();
    let pulse_li: String = pulse(done_this_week, items, not_started, now).lines().iter().map(|l| format!("<li>{}</li>", esc(l))).collect();
    let open: Vec<&Item> = items.iter().filter(|i| !i.done).collect();
    let overdue: Vec<&Item> = open.iter().copied().filter(|i| i.is_overdue(now)).collect();
    let due_today: Vec<&Item> = open.iter().copied().filter(|i| !i.is_overdue(now) && i.at_local().map_or(false, |a| a.date() == today)).collect();
    let upcoming: Vec<&Item> = open
        .iter()
        .copied()
        .filter(|i| i.at_local().map_or(false, |a| a.date() > today && (a.date() - today).num_days() <= 7))
        .collect();
    let mut busiest: Option<(NaiveDate, usize)> = None;
    for k in 0..7 {
        let d = today + Duration::days(k);
        let n = open.iter().filter(|i| i.at_local().map_or(false, |a| a.date() == d)).count();
        if busiest.map_or(n > 0, |b| n > b.1) {
            busiest = Some((d, n));
        }
    }
    let ins = insights(
        comps_today.len(),
        comps_week.len(),
        comps_week.iter().filter(|c| c.priority == 2).count(),
        overdue.len(),
        overdue.iter().filter(|i| i.priority == 2).count(),
        busiest,
        today,
    );
    let names = |v: &[&Item], ic: &str| -> String {
        if v.is_empty() {
            "<li class=\"none\">None</li>".into()
        } else {
            v.iter().map(|i| format!("<li><span class=\"r-t\">{}{}</span><span class=\"r-w\">{}</span></li>", icon(ic), esc(&i.title), esc(&when_label(i, now)))).collect()
        }
    };
    let done_list: String = if comps_today.is_empty() {
        "<li class=\"none\">None yet</li>".into()
    } else {
        comps_today.iter().map(|c| format!("<li><span class=\"r-t\">{}{}</span></li>", icon("done"), esc(&c.title))).collect()
    };
    let insight_li: String = ins.iter().map(|s| format!("<li>{}</li>", esc(s))).collect();
    let plural = |n: usize| if n == 1 { "1 card".to_string() } else { format!("{n} cards") };
    let body = format!(
        r#"<div class="pagehead"><div><h1>Daily summary</h1><p class="sub">{date}. What you finished, what is still open, and what is coming up.</p></div></div>
<section class="metrics" aria-label="Today in numbers">
<div class="metric"><span class="m-l">Done today</span><b class="m-v good">{dt}</b><span class="m-s">{dw} in the last 7 days</span></div>
<div class="metric"><span class="m-l">Still due today</span><b class="m-v">{du}</b><span class="m-s">{du_s}</span></div>
<div class="metric{ow}"><span class="m-l">Overdue</span><b class="m-v">{od}</b><span class="m-s">{od_s}</span></div>
<div class="metric"><span class="m-l">Coming up</span><b class="m-v">{up}</b><span class="m-s">in the next 7 days</span></div>
</section>
<div class="split"><div class="col-main">
<section class="panelbox"><div class="sec-h"><h2>Done today</h2><span class="tag good">{dt_c}</span></div><ul class="rows done-rows">{done_list}</ul></section>
<section class="panelbox"><div class="sec-h"><h2>Still due today</h2><span class="tag">{du_c}</span></div><ul class="rows">{due_rows}</ul></section>
<section class="panelbox"><div class="sec-h"><h2>Overdue</h2><span class="tag{ow}">{od_c}</span></div><ul class="rows">{od_rows}</ul></section>
</div><div class="col-side">
<section class="panelbox"><div class="sec-h"><h2>Coming up</h2><span class="tag">{up_c}</span></div><ul class="rows">{up_rows}</ul></section>
<section class="panelbox pulse"><h2>Weekly Pulse</h2><ul>{pulse_li}</ul></section>
<section class="panelbox note"><h2>{sparkle}Insights</h2><ul>{insight_li}</ul><span class="mono">Worked out from your cards by simple rules</span></section>
<section class="panelbox"><h2>About reminders</h2><p class="muted">Reminders pop up while this app is open in a browser tab. Reminders that came due while it was closed show in a bar at the top when you return. They do not appear if the app or the browser is closed.</p>
<button id="notify" type="button">{bell}Turn on pop-up reminders</button></section>
</div></div>"#,
        date = today.format("%A %-d %B"),
        dt = comps_today.len(),
        dw = comps_week.len(),
        du = due_today.len(),
        du_s = if due_today.is_empty() { "Nothing left for today" } else { "Open cards with today's date" },
        ow = if overdue.is_empty() { "" } else { " warn" },
        od = overdue.len(),
        od_s = if overdue.is_empty() { "Nothing is overdue" } else { "Start with the oldest" },
        up = upcoming.len(),
        dt_c = plural(comps_today.len()),
        du_c = plural(due_today.len()),
        od_c = plural(overdue.len()),
        up_c = plural(upcoming.len()),
        due_rows = names(&due_today, "clock"),
        od_rows = names(&overdue, "clock"),
        up_rows = names(&upcoming, "calendar"),
        sparkle = icon("sparkle"),
        bell = icon("bell"),
    );
    page(board, "Summary", "/summary", &body)
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{to_utc, Check};

    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 11, 23).unwrap().and_hms_opt(9, 0, 0).unwrap()
    }
    fn evil(title: &str) -> Item {
        Item {
            id: 1,
            title: title.into(),
            kind: "task".into(),
            at: Some(to_utc(now())),
            has_time: true,
            dur_min: 30,
            deadline: None,
            priority: 1,
            reminder_min: None,
            remind_at: None,
            fired: false,
            acked: false,
            repeat: None,
            until: None,
            done: false,
            sample: false,
            list_id: 1,
            pos: 0,
            notes: title.into(),
            labels: "red,<b>".into(),
            checklist: vec![Check { t: title.into(), d: true }],
            archived: false,
            cycle: String::new(),
        }
    }
    fn lists(name: &str) -> Vec<ListRow> {
        vec![ListRow { id: 1, name: name.into(), pos: 0, archived: false, done_list: false }, ListRow { id: 2, name: "Done".into(), pos: 1, archived: false, done_list: true }]
    }
    const EVIL: &str = "<script>alert(1)</script> \"quoted\" & 'single'";

    #[test]
    fn esc_handles_all_five_characters() {
        assert_eq!(esc("<a href=\"x\">&'"), "&lt;a href=&quot;x&quot;&gt;&amp;&#39;");
    }

    fn assert_safe(html: &str) {
        assert!(!html.contains("<script>alert(1)"), "raw script tag leaked");
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(!html.contains("title=\"<"));
        assert!(!html.contains("<b>\""), "label text leaked");
    }

    #[test]
    fn user_text_is_escaped_on_every_page() {
        let items = vec![evil(EVIL)];
        assert_safe(&board_page(EVIL, &lists(EVIL), &items, 0, now()));
        assert_safe(&calendar_page(EVIL, &items, true, now().date(), now()));
        assert_safe(&calendar_page(EVIL, &items, false, now().date(), now()));
        assert_safe(&summary_page(EVIL, &items, &[Completion { title: EVIL.into(), priority: 1, done_at: 0 }], &[], now()));
        let ch = Change::Delete { ids: vec![1], titles: vec![EVIL.into()], events: 0, tasks: 1, recurring_series: 1 };
        assert_safe(&plan_page(EVIL, &[(1, ch)], &[UndoRow { id: 1, desc: EVIL.into(), undone: false }], now()));
        let am = Change::ArchiveList { id: 1, name: EVIL.into(), cards: 2 };
        assert_safe(&plan_page("x", &[(1, am)], &[], now()));
    }

    #[test]
    fn empty_board_is_not_blank() {
        let html = board_page("My board", &lists("To do"), &[], 0, now());
        assert!(html.contains("Load sample board"));
        assert!(html.contains("+ Add a card"));
        assert!(html.contains("Remind me to call John tomorrow at 5 PM"));
        assert!(html.contains("Type a sentence like"));
        assert!(html.contains("12/11 mean 12 November"));
        assert!(html.contains("+ Add another list"));
        assert!(!html.to_lowercase().contains("ai understands"));
    }

    #[test]
    fn card_face_shows_chips() {
        let mut c = evil("Pay rent");
        c.at = Some(to_utc(now() - Duration::days(1)));
        c.has_time = false;
        c.repeat = Some(crate::repeat::Repeat::Daily(1));
        c.remind_at = Some(5);
        c.checklist = vec![Check { t: "a".into(), d: true }, Check { t: "b".into(), d: false }];
        let h = card_html(&c, now());
        assert!(h.contains("chip due overdue"), "{h}");
        assert!(h.contains("1/2"));
        assert!(h.contains("aria-label=\"Repeats: every day\""));
        assert!(h.contains("aria-label=\"Has a reminder\""));
        assert!(h.contains("<svg class=\"ic\""), "icons are inline, no icon font");
        assert!(h.contains("data-due=\"overdue\""));
        c.at = Some(to_utc(now()));
        assert!(card_html(&c, now()).contains("chip due today"));
    }

    #[test]
    fn insights_are_plain() {
        let v = insights(0, 0, 0, 0, 0, None, now().date());
        assert!(v.iter().any(|s| s.contains("Nothing is overdue")));
        let v = insights(2, 10, 6, 3, 1, Some((now().date(), 4)), now().date());
        assert!(v.iter().any(|s| s.contains("busy")));
        assert!(v.iter().any(|s| s.contains("high priority")));
    }

    #[test]
    fn pending_banner_is_plural_correct_and_links() {
        assert_eq!(pending_text(1), "1 suggested change is waiting for your approval.");
        assert_eq!(pending_text(3), "3 suggested changes are waiting for your approval.");
        let h1 = board_page("b", &lists("To do"), &[], 1, now());
        assert!(h1.contains("1 suggested change is waiting") && h1.contains("Review it</a>") && !h1.contains("(s)"));
        let h2 = board_page("b", &lists("To do"), &[], 2, now());
        assert!(h2.contains("2 suggested changes are waiting") && h2.contains("Review them</a>"));
    }

    #[test]
    fn approval_dialog_and_planner_page_are_plain() {
        let board = board_page("b", &lists("To do"), &[], 0, now());
        assert!(board.contains("id=\"confirm-dialog\"") && board.contains("Please confirm") && board.contains(">Approve<") && board.contains(">Cancel<"));
        assert!(board.contains("No cards match") && board.contains("id=\"nm-clear\""));
        let a = Change::ArchiveList { id: 1, name: "Doing".into(), cards: 4 };
        assert_eq!(confirm_json(&a, now())["lines"][0], "Archive the list \"Doing\" and its 4 cards");
        let one = Change::ArchiveList { id: 1, name: "Doing".into(), cards: 1 };
        assert_eq!(confirm_json(&one, now())["lines"][0], "Archive the list \"Doing\" and its 1 card");
        let plan = plan_page("b", &[(1, a)], &[], now());
        assert!(plan.contains("Back to board") && plan.contains("waiting for you"));
    }

    #[test]
    fn cards_show_a_short_id_and_search_can_find_it() {
        let mut c = evil("Pay rent");
        c.id = 12;
        c.cycle = "2026-11-23".into();
        let h = card_html(&c, now());
        assert!(h.contains(">CD-12</span>"), "{h}");
        assert!(h.contains("data-q=\"cd-12 pay rent"), "{h}");
        assert!(h.contains(">This week</span>"));
        let b = board_page("b", &lists("To do"), &[c], 0, now());
        assert!(b.contains("1 of 1 done") || b.contains("0 of 1 done"));
        assert!(b.contains("id=\"cmdk\"") && b.contains("Keyboard shortcuts"));
    }

    #[test]
    fn summary_has_a_weekly_pulse_with_real_numbers() {
        let mut late = evil("Late");
        late.at = Some(to_utc(now() - Duration::days(2)));
        late.has_time = false;
        let comps = [Completion { title: "Done one".into(), priority: 1, done_at: to_utc(now() - Duration::hours(1)) }];
        let h = summary_page_with("b", &[late], &[], &comps, &[1], now());
        assert!(h.contains("Weekly Pulse"));
        assert!(h.contains("Done this week: 1."), "{h}");
        assert!(h.contains("Slipped: 1 overdue."));
        assert!(h.contains("At risk: nothing due soon is waiting."));
    }
}