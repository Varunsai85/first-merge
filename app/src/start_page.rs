//! The "Where do I start?" page: what to read first, and good files to start with.

use crate::load::RepoData;
use crate::text;
use first_merge_core::model::{GuideKind, StarterFile};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{App, Div, IntoElement, ParentElement as _, Styled as _, div, px};

/// How many starter files to show. More than a few would make it hard to choose.
const MAX_STARTERS: usize = 8;

/// How many files to name for one kind of guide.
const MAX_GUIDE_FILES: usize = 3;

/// Every kind of guide, in the order to read them.
const GUIDE_KINDS: [GuideKind; 5] = [
    GuideKind::Contributing,
    GuideKind::Readme,
    GuideKind::License,
    GuideKind::CodeOfConduct,
    GuideKind::PullRequestTemplate,
];

/// Draws the page for `repo`.
pub fn render(repo: &RepoData, cx: &App) -> impl IntoElement {
    let mut guides = card(cx);
    for (index, kind) in GUIDE_KINDS.into_iter().enumerate() {
        guides = guides.child(guide_row(repo, kind, index == 0, cx));
    }

    let mut starters = card(cx);
    for (index, file) in repo.starters.iter().take(MAX_STARTERS).enumerate() {
        starters = starters.child(starter_row(file, index == 0, cx));
    }
    if repo.starters.is_empty() {
        starters = starters.child(
            row(true, cx)
                .text_color(cx.theme().muted_foreground)
                .child("No short files with tests were found in the latest commits."),
        );
    }

    v_flex()
        .w_full()
        .max_w(px(760.))
        .mx_auto()
        .px_6()
        .py_8()
        .gap_8()
        .child(div().text_2xl().font_semibold().child("Where do I start?"))
        .child(section(
            "Read these first",
            "From top to bottom, before you change anything.",
            guides,
            cx,
        ))
        .child(section(
            "Good files to start with",
            "They're short, they have tests, and people still work on them. Shortest first.",
            starters,
            cx,
        ))
}

/// A heading and an explanation above some content.
fn section(title: &'static str, explanation: &'static str, content: Div, cx: &App) -> Div {
    v_flex()
        .gap_3()
        .child(
            v_flex()
                .gap_1()
                .child(div().text_lg().font_semibold().child(title))
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(explanation),
                ),
        )
        .child(content)
}

/// A bordered box for rows.
fn card(cx: &App) -> Div {
    v_flex()
        .w_full()
        .border_1()
        .border_color(cx.theme().border)
        .rounded(cx.theme().radius_lg)
}

/// One row of a card, with a line above it unless it's the first.
fn row(first: bool, cx: &App) -> Div {
    h_flex()
        .w_full()
        .gap_4()
        .px_4()
        .py_3()
        .text_sm()
        .when(!first, |row| {
            row.border_t_1().border_color(cx.theme().border)
        })
}

/// Shows what one kind of guide is for and which files are of that kind.
fn guide_row(repo: &RepoData, kind: GuideKind, first: bool, cx: &App) -> Div {
    let muted = cx.theme().muted_foreground;
    let (title, why) = text::guide(kind);

    let mut files = Vec::new();
    for guide in &repo.guides {
        if guide.kind == kind {
            files.push(guide.path.clone());
        }
    }
    let found = !files.is_empty();
    let left_out = files.len().saturating_sub(MAX_GUIDE_FILES);
    files.truncate(MAX_GUIDE_FILES);
    if left_out > 0 {
        files.push(format!("and {left_out} more"));
    }

    let names = v_flex()
        .max_w(px(280.))
        .items_end()
        .text_xs()
        .map(|names| match found {
            true => names
                .font_family(cx.theme().mono_font_family.clone())
                .children(files),
            false => names.text_color(muted).child("Not in this project"),
        });

    row(first, cx)
        .child(
            Icon::new(guide_icon(kind))
                .flex_shrink_0()
                .text_color(muted),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .font_medium()
                        .when(!found, |title| title.text_color(muted))
                        .child(title),
                )
                .when(found, |column| {
                    column.child(div().text_xs().text_color(muted).child(why))
                }),
        )
        .child(names)
}

/// Shows a file's path, how long it is and how often it changed.
fn starter_row(file: &StarterFile, first: bool, cx: &App) -> Div {
    let muted = cx.theme().muted_foreground;
    let (folder, name) = text::split_folder(&file.path);

    row(first, cx)
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .font_family(cx.theme().mono_font_family.clone())
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(muted)
                        .child(folder.to_string()),
                )
                .child(div().flex_shrink_0().child(name.to_string())),
        )
        .child(
            h_flex()
                .flex_shrink_0()
                .text_xs()
                .text_color(muted)
                .child(number(text::count(file.line_count, "line")))
                .child(number(text::count(file.change_count, "change"))),
        )
}

/// A fixed-width cell, so that numbers line up from row to row.
fn number(label: String) -> Div {
    div().w(px(88.)).text_right().child(label)
}

/// The icon for a kind of guide.
fn guide_icon(kind: GuideKind) -> IconName {
    match kind {
        GuideKind::Contributing => IconName::GitPullRequest,
        GuideKind::Readme => IconName::BookOpen,
        GuideKind::License => IconName::Scale,
        GuideKind::CodeOfConduct => IconName::Handshake,
        GuideKind::PullRequestTemplate => IconName::FileText,
    }
}
