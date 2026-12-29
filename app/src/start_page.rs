//! The "Where do I start?" page: what to read first, and good files to start with.

use crate::load::RepoData;
use crate::text;
use crate::workspace::Workspace;
use first_merge_core::model::{GuideKind, StarterFile};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Context, Div, Element, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, StatefulInteractiveElement, Styled, TestSupportExt as _, div, px,
};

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
pub fn render(repo: &RepoData, cx: &mut Context<Workspace>) -> impl IntoElement {
    let mut guides = card(cx);
    for (index, kind) in GUIDE_KINDS.into_iter().enumerate() {
        let place = Place::new(index, GUIDE_KINDS.len());
        guides = guides.child(guide_row(repo, kind, place, cx));
    }

    let mut starters = card(cx);
    let shown = repo.starters.len().min(MAX_STARTERS);
    for (index, file) in repo.starters.iter().take(shown).enumerate() {
        starters = starters.child(starter_row(file, Place::new(index, shown), cx));
    }
    if repo.starters.is_empty() {
        starters = starters.child(
            row(Place::new(0, 1), cx)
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

/// Where a row is in its card.
#[derive(Clone, Copy)]
struct Place {
    index: usize,
    is_last: bool,
}

impl Place {
    fn new(index: usize, count: usize) -> Place {
        Place {
            index,
            is_last: index + 1 == count,
        }
    }
}

/// One row of a card, with a line above it unless it's the first.
fn row(place: Place, cx: &App) -> Div {
    let is_first = place.index == 0;
    // The card's border takes up one pixel, so the corners inside it are a bit less round.
    let radius = cx.theme().radius_lg - px(1.);
    h_flex()
        .w_full()
        .gap_4()
        .px_4()
        .py_3()
        .text_sm()
        .when(!is_first, |row| {
            row.border_t_1().border_color(cx.theme().border)
        })
        .when(is_first, |row| row.rounded_t(radius))
        .when(place.is_last, |row| row.rounded_b(radius))
}

/// Makes an element open the file at `path` when it's clicked, or when Enter is pressed on it.
fn opens(
    element: Div,
    id: String,
    path: &str,
    cx: &mut Context<Workspace>,
) -> impl Element + StatefulInteractiveElement + Styled + use<> {
    let target = path.to_string();
    element
        .id(ElementId::Name(id.into()))
        .test_support()
        .role(Role::Button)
        .aria_label(format!("Open {path}"))
        .tab_index(0)
        .cursor_pointer()
        .on_click(cx.listener(move |workspace, _, window, cx| {
            // A file name inside a row handles the click alone.
            cx.stop_propagation();
            workspace.open_document(target.clone(), window, cx);
        }))
}

/// Makes a whole row open the file at `path`.
fn open_row(row: Div, id: String, path: &str, cx: &mut Context<Workspace>) -> AnyElement {
    let highlight = cx.theme().list_hover;
    let arrow = Icon::new(IconName::ChevronRight)
        .xsmall()
        .flex_shrink_0()
        .text_color(cx.theme().muted_foreground);
    opens(row.child(arrow), id, path, cx)
        .hover(|row| row.bg(highlight))
        .focus_visible(|row| row.bg(highlight))
        .into_any_element()
}

/// Shows what one kind of guide is for and which files are of that kind.
///
/// Clicking the row opens the first file. If there are more, each name can be clicked too.
fn guide_row(
    repo: &RepoData,
    kind: GuideKind,
    place: Place,
    cx: &mut Context<Workspace>,
) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let (title, why) = text::guide(kind);

    let mut files = Vec::new();
    for guide in &repo.guides {
        if guide.kind == kind {
            files.push(guide.path.as_str());
        }
    }

    let start = row(place, cx).child(
        Icon::new(guide_icon(kind))
            .flex_shrink_0()
            .text_color(muted),
    );
    let Some(first_file) = files.first() else {
        return start
            .text_color(muted)
            .child(div().flex_1().child(title))
            .child(div().text_xs().child("Not in this project"))
            .into_any_element();
    };

    let mut names = v_flex()
        .max_w(px(280.))
        .items_end()
        .text_xs()
        .font_family(cx.theme().mono_font_family.clone());
    for (index, path) in files.iter().take(MAX_GUIDE_FILES).enumerate() {
        let name = div().child(path.to_string());
        names = if files.len() == 1 {
            names.child(name)
        } else {
            let id = format!("guide-{}-{index}", place.index);
            names.child(
                opens(name, id, path, cx)
                    .hover(|name| name.underline())
                    .focus_visible(|name| name.underline()),
            )
        };
    }
    if files.len() > MAX_GUIDE_FILES {
        let left_out = files.len() - MAX_GUIDE_FILES;
        names = names.child(
            div()
                .text_color(muted)
                .child(format!("and {left_out} more")),
        );
    }

    let row = start
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().font_medium().child(title))
                .child(div().text_xs().text_color(muted).child(why)),
        )
        .child(names);
    open_row(row, format!("guide-{}", place.index), first_file, cx)
}

/// Shows a file's path, how long it is and how often it changed. Clicking it opens the file.
fn starter_row(file: &StarterFile, place: Place, cx: &mut Context<Workspace>) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let (folder, name) = text::split_folder(&file.path);

    let row = row(place, cx)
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
        );
    open_row(row, format!("starter-{}", place.index), &file.path, cx)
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
