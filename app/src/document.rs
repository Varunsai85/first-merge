//! The page that shows one file of the repo.

use crate::text::{self, Link};
use crate::workspace::Workspace;
use first_merge_core::error::Result;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Editor, EditorState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::text::TextView;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, px, relative,
};

/// An open file.
pub struct Document {
    /// The file's path inside the repo.
    pub path: String,

    pub content: Content,

    /// Remembers how far down the reader was, for when they come back.
    scroll: ScrollHandle,
}

/// What there is to show of a file.
pub enum Content {
    /// The file is being read.
    Loading,

    /// Formatted text.
    Markdown(SharedString),

    /// Any other text, such as code. Shown exactly as it is, with line numbers.
    Plain(Entity<EditorState>),

    /// There's nothing to show. Holds the reason.
    Unavailable(String),
}

impl Document {
    /// A file that is still being read.
    pub fn loading(path: String) -> Document {
        Document {
            path,
            content: Content::Loading,
            scroll: ScrollHandle::new(),
        }
    }

    /// Fills in the text once it has been read. `None` means that it isn't a text file.
    pub fn show(
        &mut self,
        text: Result<Option<String>>,
        window: &mut Window,
        cx: &mut Context<Workspace>,
    ) {
        self.content = match text {
            Ok(Some(text)) if text::is_markdown(&self.path) => Content::Markdown(text.into()),
            Ok(Some(text)) => {
                let language = text::extension(&self.path).to_string();
                Content::Plain(cx.new(|cx| {
                    EditorState::new(window, cx)
                        .language(language)
                        .default_value(text)
                }))
            }
            Ok(None) => Content::Unavailable(String::from(
                "This isn't a text file in the project's latest commit.",
            )),
            Err(error) => Content::Unavailable(error.to_string()),
        };
    }

    /// Draws the page. `depth` tells pages for the same file apart when links lead in a circle.
    pub fn render(&self, depth: usize, cx: &mut Context<Workspace>) -> AnyElement {
        let muted = cx.theme().muted_foreground;
        let id = SharedString::from(format!("{depth}:{}", self.path));

        let content = match &self.content {
            // Reading takes a moment at most, so a spinner would only flicker.
            Content::Loading => div().into_any_element(),
            Content::Markdown(text) => {
                let workspace = cx.weak_entity();
                let view = TextView::markdown(id.clone(), text.clone())
                    .selectable(true)
                    .on_link_click(move |link, _, window, cx| {
                        // Fails only if the window is already closed.
                        let _ = workspace.update(cx, |workspace, cx| {
                            workspace.follow_link(link, window, cx);
                        });
                    });
                div()
                    .id(id)
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .vertical_scrollbar(&self.scroll)
                    .child(
                        div()
                            .w_full()
                            .max_w(px(760.))
                            .mx_auto()
                            .px_6()
                            .py_8()
                            .child(view),
                    )
                    .into_any_element()
            }
            Content::Plain(editor) => Editor::new(editor)
                .readonly(true)
                .appearance(false)
                .bordered(false)
                .aria_label(self.path.clone())
                .h(relative(1.))
                .into_any_element(),
            Content::Unavailable(reason) => v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .p_8()
                .text_color(muted)
                .child(reason.clone())
                .into_any_element(),
        };

        v_flex()
            .size_full()
            .child(
                h_flex()
                    .flex_shrink_0()
                    .gap_3()
                    .px_3()
                    .py_2()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        Button::new("back")
                            .icon(IconName::ArrowLeft)
                            .label("Back")
                            .ghost()
                            .small()
                            .on_click(cx.listener(|workspace, _, window, cx| {
                                workspace.go_back(window, cx);
                            })),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .text_color(muted)
                            .font_family(cx.theme().mono_font_family.clone())
                            .child(self.path.clone()),
                    ),
            )
            .child(div().flex_1().min_h_0().child(content))
            .into_any_element()
    }
}

impl Workspace {
    /// Opens a link that was clicked in the document on screen.
    pub fn follow_link(&mut self, link: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.documents.last() else {
            return;
        };
        match text::link(&document.path, link) {
            Link::Web(url) => cx.open_url(&url),
            Link::File(path) => self.open_document(path, window, cx),
            Link::Nowhere => {}
        }
    }
}
