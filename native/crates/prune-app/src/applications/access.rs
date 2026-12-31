//! What the Applications screen says to a screen reader: the words the page
//! draws, from the same functions, and the same messages. Each program is a
//! group that is read as its row is, with the row's tick and everything its
//! buttons and its right-click menu offer.
use std::collections::HashMap;

use accesskit::Toggled;
use prune_core::i18n::{FluentValue, count};
use prune_core::programs::accounts::trace_for_program;
use prune_core::programs::hidden::is_program_hidden;
use prune_core::programs::model::{Program, Source};
use prune_core::programs::view::{
    Filter, SortColumn, batch_ineligible_reason, can_batch, format_bytes, format_short_date, is_recently_installed,
};

use super::menu::{self, Action};
use super::view::filters_folded;
use super::view::{
    Ctx, TOOLS, badges, definition_key, empty_words, filter_entries, load_error, other_accounts_offered,
    selected_words, shown_words, summary,
};
use super::{Applications, Msg, Tool};
use crate::access::{Item, MAX_ROWS};

const COLUMNS: [(SortColumn, &str); 7] = [
    (SortColumn::Name, "applications.columns.application"),
    (SortColumn::SizeBytes, "applications.columns.size"),
    (SortColumn::Version, "applications.columns.version"),
    (SortColumn::Architecture, "applications.columns.type"),
    (SortColumn::InstallDate, "applications.columns.installed"),
    (SortColumn::Recent, "applications.columns.new"),
    (SortColumn::Publisher, "applications.columns.company"),
];

/// Words the rows share, looked up once for the whole list.
struct Words<'a> {
    c: Ctx<'a>,
    known: HashMap<&'static str, String>,
}

impl Words<'_> {
    fn t(&mut self, key: &'static str) -> String {
        self.known.entry(key).or_insert_with(|| self.c.catalog.t(key, &[])).clone()
    }

    fn named(&self, key: &str, arg: &'static str, name: &str) -> String {
        self.c.catalog.t(key, &[(arg, FluentValue::from(name.to_owned()))])
    }
}

/// What the row shows beside the name.
fn facts(s: &Applications, program: &Program, w: &mut Words) -> String {
    let mut out: Vec<String> = badges(s, &w.c, program).into_iter().map(|(word, _)| word).collect();
    if is_recently_installed(program, s.today) && w.c.shows("new") {
        out.push(w.t("applications.columns.new"));
    }
    let known = |text: &str| (!text.is_empty()).then(|| text.to_owned());
    for (key, value) in [
        ("applications.columns.size", program.size_bytes.map(|b| format_bytes(Some(b), s.units))),
        ("applications.columns.version", known(&program.version)),
        ("applications.columns.type", program.architecture.map(|a| a.label().to_owned())),
        ("applications.columns.installed", program.install_date.as_deref().and_then(format_short_date)),
        ("applications.columns.company", known(&program.publisher)),
        ("applications.columns.website", program.website.clone()),
    ] {
        if w.c.shows(key.trim_start_matches("applications.columns.")) {
            out.extend(value.map(|v| format!("{}: {v}", w.t(key))));
        }
    }
    if program.source == Source::Extension {
        out.push(w.t("applications.viaBrowser"));
    }
    out.join(", ")
}

fn row(s: &Applications, program: &Program, w: &mut Words) -> Item<Msg> {
    let mut has = Vec::new();
    let why = batch_ineligible_reason(program).map(|r| w.t(r.key())).unwrap_or_default();
    let tick = can_batch(program).then(|| Msg::Toggle(program.id.clone()));
    let name = w.named("applications.selectRow", "name", &program.name);
    has.push(Item::check(name, s.selected.contains(&program.id).into(), tick).about(why));

    let traced = s.showing_programs() && trace_for_program(program, &s.table.traces).is_some();
    for choice in menu::items(program, traced, is_program_hidden(program, &s.hidden)) {
        let missing = choice.action == Action::OpenFolder
            && program.install_location.as_ref().is_some_and(|l| s.folder_missing.contains(l));
        let word = w.t(if missing { "applications.reveal.notFound" } else { choice.key });
        has.push(Item::button(word, Some(choice.action.message(program))));
    }
    match program.source {
        Source::Extension => {
            let word = w.named("uninstallerV3.extensions.manageAria", "n", &program.name);
            has.push(Item::button(word, Some(Msg::ManageExtension(program.id.clone()))));
        }
        Source::Feature if program.feature_protected => {
            has.push(Item::text(w.named("sourcesV4.actions.requiredAria", "name", &program.name)));
        }
        _ => {}
    }
    Item::group(program.name.clone(), has).about(facts(s, program, w)).keyed(program.id.clone())
}

pub fn page(s: &Applications, c: &Ctx) -> Vec<Item<Msg>> {
    let t = |key: &str| c.catalog.t(key, &[]);
    let loading = s.table.loading();
    let failed = load_error(s, c);
    let nothing = (failed.is_none() && !loading && s.visible.rows.is_empty()).then(|| empty_words(s, c));
    // Always there, so that a change in it is read as one.
    let news = match (&failed, &nothing) {
        (Some(error), _) => error.clone(),
        (_, Some(empty)) => {
            [Some(empty.message.clone()), empty.second.clone()].into_iter().flatten().collect::<Vec<_>>().join(" ")
        }
        _ if loading => t("applications.loading"),
        _ => summary(c, s),
    };
    let mut out = vec![Item::live(news)];
    out.extend(TOOLS.map(|(key, tool)| Item::button(t(key), Some(tool.map_or(Msg::OpenQuarantine, Msg::Inert)))));
    if failed.is_some() || loading {
        return out;
    }

    out.push(Item::field(t("applications.search.placeholder"), s.query.clone(), Some(Msg::Query(String::new()))));
    if !filters_folded(s, c) {
        let filters = filter_entries(s).into_iter().map(|(filter, label)| {
            let word = match label {
                Some((key, n)) => c.catalog.t(key, &[("n", count(n))]),
                None => t("applications.filters.all"),
            };
            Item::radio(word, s.filter == filter, Some(Msg::Filter(filter)))
        });
        out.push(Item::group("", filters.collect()));
        if other_accounts_offered(s) {
            out.push(Item::button(t("otherV7.button"), Some(Msg::Inert(Tool::OtherAccounts))));
        }
        if s.visible.hidden_count > 0 {
            let word = c.catalog.t("hiddenProgramsV1.showHidden", &[("n", count(s.visible.hidden_count))]);
            out.push(Item::check(word, s.show_hidden.into(), Some(Msg::ShowHidden(!s.show_hidden))));
        }
    }
    out.extend(definition_key(s.filter).map(|key| Item::text(t(key))));
    if s.filter == Filter::OtherUsers {
        out.push(Item::button(t("otherV7.readAgain"), Some(Msg::Inert(Tool::OtherAccounts))));
    }
    if let Some(empty) = nothing {
        out.push(Item::button(empty.word, Some(empty.press)));
        return out;
    }

    let sorts = COLUMNS.map(|(column, key)| Item::radio(t(key), s.sort.column == column, Some(Msg::Sort(column))));
    out.push(Item::group(t("diskMapV3.filesView.sortBy"), sorts.into()));

    // What the ticks add up to, before the list they are in: the buttons that
    // act on them are not behind a few hundred programs.
    let selected = s.selected_rows();
    let all = s.all_selected();
    let toggled = match (all, selected.is_empty()) {
        (true, _) => Toggled::True,
        (_, true) => Toggled::False,
        _ => Toggled::Mixed,
    };
    let word = t(if all { "applications.clearSelection" } else { "applications.selectAll" });
    out.push(Item::check(word, toggled, (!s.selectable().is_empty()).then_some(Msg::ToggleAll)));
    out.push(Item::live(if selected.is_empty() { String::new() } else { selected_words(s, &selected, c) }));
    if !selected.is_empty() {
        let word = c.catalog.t("applications.footer.uninstallCount", &[("count", count(selected.len()))]);
        out.push(Item::button(word, Some(Msg::BatchUninstall)));
        out.push(Item::button(t("applications.footer.clear"), Some(Msg::ClearSelection)));
    }

    let mut words = Words { c: *c, known: HashMap::new() };
    out.extend(s.rows().take(MAX_ROWS).map(|program| row(s, program, &mut words)));
    out.extend(shown_words(s, c).into_iter().map(Item::text));
    out
}
