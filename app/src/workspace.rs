//! The main window: its title bar, and the screen for the state it's in.

use crate::document::Document;
use crate::load::{RepoData, load, load_file};
use crate::{GoBack, OpenRepo, start_page, text};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{
    ActiveTheme as _, Icon, Sizable as _, StyledExt as _, Theme, TitleBar, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, Context, Div, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, PathPromptOptions, Render, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, Window, div, px,
};
use std::path::{Path, PathBuf};

/// What the window is showing.
enum Screen {
    /// No repo is open yet.
    Welcome,

    /// A repo is being read. Holds its name.
    Loading(String),

    /// A repo is open.
    Ready(RepoData),

    /// Opening a repo failed. Holds its path and the reason.
    Failed { path: PathBuf, reason: String },
}

/// The contents of the main window.
pub struct Workspace {
    screen: Screen,
    focus: FocusHandle,

    /// The files that were opened from the start page, one from the other. The last is on screen.
    pub documents: Vec<Document>,

    /// Remembers how far down the start page the reader was.
    start_scroll: ScrollHandle,

    /// The file that is being read. Replacing it cancels the old one.
    reading: Option<Task<()>>,

    /// Whether the folder picker is open.
    choosing: bool,

    /// The running load or folder picker. Replacing it cancels the old one, so opening a second
    /// repo can't be overwritten by a slower first one.
    task: Option<Task<()>>,

    _appearance: Subscription,
}

impl Workspace {
    /// Creates the window's contents and starts opening `repo`, if given.
    pub fn new(repo: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Follow the system's light or dark setting, now and when it changes.
        Theme::sync_system_appearance(Some(window), cx);
        let appearance = cx.observe_window_appearance(window, |_, window, cx| {
            Theme::sync_system_appearance(Some(window), cx);
        });

        // Keyboard shortcuts only reach this view while something in it has focus.
        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        let mut workspace = Workspace {
            screen: Screen::Welcome,
            focus,
            documents: Vec::new(),
            start_scroll: ScrollHandle::new(),
            reading: None,
            choosing: false,
            task: None,
            _appearance: appearance,
        };
        if let Some(path) = repo {
            workspace.open(path, window, cx);
        }
        workspace
    }

    /// Asks for a folder and opens the repo in it.
    fn choose_repo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // One picker at a time. While a repo is loading, choosing another would cancel it.
        if self.choosing || matches!(self.screen, Screen::Loading(_)) {
            return;
        }

        self.choosing = true;
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open".into()),
        });
        self.task = Some(cx.spawn_in(window, async move |this, cx| {
            // Anything else means that no folder was chosen.
            let chosen = match answer.await {
                Ok(Ok(Some(mut paths))) => paths.pop(),
                _ => None,
            };

            // This fails only if the window is already closed.
            let _ = this.update_in(cx, |this, window, cx| {
                this.choosing = false;
                if let Some(path) = chosen {
                    this.open(path, window, cx);
                }
            });
        }));
    }

    /// Reads the repo at `path` in the background, then shows it.
    fn open(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        // Searching the parent folders for a repo needs the full path.
        let path = std::path::absolute(&path).unwrap_or(path);
        self.screen = Screen::Loading(text::repo_name(&path));
        self.documents.clear();
        self.reading = None;
        self.start_scroll = ScrollHandle::new();
        cx.notify();

        let reading = cx.background_executor().spawn({
            let path = path.clone();
            async move { load(&path) }
        });
        self.task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = reading.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.screen = match result {
                    Ok(repo) => {
                        window.set_window_title(&text::repo_name(&repo.summary.repo_path));
                        Screen::Ready(repo)
                    }
                    Err(error) => Screen::Failed {
                        path,
                        reason: error.to_string(),
                    },
                };
                cx.notify();
            });
        }));
    }

    /// Opens a file of the repo on top of the page on screen.
    pub fn open_document(&mut self, path: String, window: &mut Window, cx: &mut Context<Self>) {
        let Screen::Ready(repo) = &self.screen else {
            return;
        };
        let repo = repo.summary.repo_path.clone();
        self.documents.push(Document::loading(path.clone()));
        self.page_changed(window, cx);

        let text = cx
            .background_executor()
            .spawn(async move { load_file(&repo, &path) });
        self.reading = Some(cx.spawn_in(window, async move |this, cx| {
            let text = text.await;
            // This fails only if the window is already closed.
            let _ = this.update_in(cx, |this, window, cx| {
                // Going back or opening another file cancels this task, so the last one is ours.
                if let Some(document) = this.documents.last_mut() {
                    document.show(text, window, cx);
                    cx.notify();
                }
            });
        }));
    }

    /// Returns to the page that the file on screen was opened from.
    pub fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reading = None;
        if self.documents.pop().is_some() {
            self.page_changed(window, cx);
        }
    }

    /// Redraws the window for another page. Whatever had focus may be gone, and shortcuts need it.
    fn page_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// The page of the open repo that is on screen: a file, or the start page.
    fn page(&self, repo: &RepoData, cx: &mut Context<Self>) -> AnyElement {
        if let Some(document) = self.documents.last() {
            return document.render(self.documents.len(), cx);
        }
        div()
            .id("start-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.start_scroll)
            .vertical_scrollbar(&self.start_scroll)
            .child(start_page::render(repo, cx))
            .into_any_element()
    }

    /// The title bar: the open repo and its branch, and a button to open another one.
    fn title_bar(&self, cx: &mut Context<Self>) -> TitleBar {
        let muted = cx.theme().muted_foreground;
        let left = h_flex().gap_3().min_w_0().text_sm();
        let left = match &self.screen {
            Screen::Ready(repo) => left
                .child(
                    div()
                        .font_semibold()
                        .child(text::repo_name(&repo.summary.repo_path)),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .text_color(muted)
                        .child(Icon::new(IconName::GitBranch).xsmall())
                        .child(text::head(&repo.summary.head_state)),
                ),
            _ => left.child("First Merge"),
        };

        TitleBar::new()
            .child(left)
            .when(matches!(self.screen, Screen::Ready(_)), |bar| {
                bar.child(
                    h_flex().pr_2().child(
                        self.open_button("open-another", cx)
                            .ghost()
                            .small()
                            .label("Open…"),
                    ),
                )
            })
    }

    /// A button that asks for a repo to open. The caller chooses its look and label.
    fn open_button(&self, id: &'static str, cx: &mut Context<Self>) -> Button {
        Button::new(id)
            .icon(IconName::FolderOpen)
            .on_click(cx.listener(|this, _, window, cx| this.choose_repo(window, cx)))
    }

    /// The screen shown before any repo is open.
    fn welcome(&self, cx: &mut Context<Self>) -> Div {
        message(
            "Land your first contribution",
            "Open a project you've cloned, and see what to read first and which files are \
             good to start with.",
            cx,
        )
        .child(
            self.open_button("open-first", cx)
                .primary()
                .label("Open a repository"),
        )
    }

    /// The screen shown when a repo can't be opened.
    fn failed(&self, path: &Path, reason: &str, cx: &mut Context<Self>) -> Div {
        message(
            "Couldn't open this folder",
            "Choose a folder that was cloned with git, or any folder inside one.",
            cx,
        )
        .child(
            v_flex()
                .max_w(px(560.))
                .gap_1()
                .p_3()
                .rounded(cx.theme().radius)
                .bg(cx.theme().muted)
                .text_xs()
                .child(path.display().to_string())
                .child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child(reason.to_string()),
                ),
        )
        .child(
            self.open_button("open-again", cx)
                .primary()
                .label("Choose another folder"),
        )
    }
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen: AnyElement = match &self.screen {
            Screen::Welcome => self.welcome(cx).into_any_element(),
            Screen::Loading(name) => centered()
                .child(Spinner::new())
                .child(format!("Reading the history of {name}…"))
                .into_any_element(),
            Screen::Ready(repo) => self.page(repo, cx),
            Screen::Failed { path, reason } => self.failed(path, reason, cx).into_any_element(),
        };

        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &OpenRepo, window, cx| this.choose_repo(window, cx)))
            .on_action(cx.listener(|this, _: &GoBack, window, cx| this.go_back(window, cx)))
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(self.title_bar(cx))
            .child(div().flex_1().min_h_0().child(screen))
    }
}

/// An area that centers its contents in the window.
fn centered() -> Div {
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap_4()
        .p_8()
}

/// A centered title and explanation, to add a button to.
fn message(
    title: impl Into<SharedString>,
    explanation: impl Into<SharedString>,
    cx: &Context<Workspace>,
) -> Div {
    centered()
        .child(div().text_2xl().font_semibold().child(title.into()))
        .child(
            div()
                .max_w(px(420.))
                .text_center()
                .text_color(cx.theme().muted_foreground)
                .child(explanation.into()),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Content;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AnyWindowHandle, AppContext as _, Entity, TestAppContext, WindowOptions};
    use std::fs;
    use std::process::Command;
    use tempfile::TempDir;

    /// Opens the window without a repo.
    async fn open_window(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Workspace>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::set_up_menus(cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                cx.new(|cx| Workspace::new(None, window, cx))
            })
        })
        .await
        .unwrap()
    }

    /// Presses the shortcut for opening a repo.
    fn press_open(window: AnyWindowHandle, cx: &mut TestAppContext) {
        window
            .update(cx, |_, window, cx| window.press(crate::SHORTCUTS[0], cx))
            .unwrap();
        cx.run_until_parked();
    }

    /// Answers the folder picker, then waits until the window has reacted.
    fn answer(path: Option<&Path>, cx: &mut TestAppContext) {
        let paths = path.map(|path| vec![path.to_path_buf()]);
        cx.simulate_path_prompt_response(|_| paths);
        cx.run_until_parked();
    }

    /// Runs a git command in `folder` and panics if it fails.
    fn git(folder: &Path, args: &[&str]) {
        let status = Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(folder)
            .status()
            .expect("git should be installed");
        assert!(status.success(), "git {args:?} failed");
    }

    /// Creates a repo with no commits.
    fn empty_repo() -> TempDir {
        let folder = tempfile::tempdir().unwrap();
        git(folder.path(), &["init", "--quiet", "-b", "main"]);
        folder
    }

    /// Opens the window with a repo that has a README, two licenses and a tested source file.
    async fn open_project(
        cx: &mut TestAppContext,
    ) -> (AnyWindowHandle, Entity<Workspace>, TempDir) {
        let folder = empty_repo();
        let code = "#[test]\n".repeat(30);
        let files = [
            ("README.md", "# Hello"),
            ("LICENSE-APACHE", "Apache"),
            ("LICENSE-MIT", "MIT"),
            ("lib.rs", &code),
        ];
        for (name, text) in files {
            fs::write(folder.path().join(name), text).unwrap();
        }
        git(folder.path(), &["add", "."]);
        git(folder.path(), &["commit", "--quiet", "-m", "First"]);

        let (window, workspace) = open_window(cx).await;
        press_open(window, cx);
        answer(Some(folder.path()), cx);
        (window, workspace, folder)
    }

    /// Clicks an element, then waits until the window has reacted.
    fn click(window: AnyWindowHandle, id: &'static str, cx: &mut TestAppContext) {
        window
            .update(cx, |_, window, cx| window.click(id, cx))
            .unwrap();
        cx.run_until_parked();
    }

    /// Follows a link in the document on screen, then waits until the window has reacted.
    fn follow(
        window: AnyWindowHandle,
        workspace: &Entity<Workspace>,
        link: &str,
        cx: &mut TestAppContext,
    ) {
        window
            .update(cx, |_, window, cx| {
                workspace.update(cx, |workspace, cx| workspace.follow_link(link, window, cx));
            })
            .unwrap();
        cx.run_until_parked();
    }

    /// The paths of the open files. The last is on screen.
    fn open_paths(workspace: &Entity<Workspace>, cx: &TestAppContext) -> Vec<String> {
        workspace.read_with(cx, |workspace, _| {
            let mut paths = Vec::new();
            for document in &workspace.documents {
                paths.push(document.path.clone());
            }
            paths
        })
    }

    #[gpui_kit::test]
    async fn shortcut_opens_the_chosen_repo(cx: &mut TestAppContext) {
        let repo = empty_repo();
        let (window, workspace) = open_window(cx).await;

        press_open(window, cx);
        answer(Some(repo.path()), cx);

        workspace.read_with(cx, |workspace, _| match &workspace.screen {
            Screen::Ready(data) => assert_eq!(
                text::repo_name(&data.summary.repo_path),
                text::repo_name(repo.path())
            ),
            _ => panic!("the repo should be open"),
        });
    }

    #[gpui_kit::test]
    async fn button_opens_the_picker(cx: &mut TestAppContext) {
        let (window, _) = open_window(cx).await;
        assert!(!cx.did_prompt_for_paths());

        window
            .update(cx, |_, window, cx| window.click("open-first", cx))
            .unwrap();
        assert!(cx.did_prompt_for_paths());
    }

    #[gpui_kit::test]
    async fn folder_without_a_repo_shows_why(cx: &mut TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        let (window, workspace) = open_window(cx).await;

        press_open(window, cx);
        answer(Some(folder.path()), cx);

        workspace.read_with(cx, |workspace, _| match &workspace.screen {
            Screen::Failed { path, reason } => {
                assert_eq!(path, folder.path());
                assert!(reason.contains("could not open"), "{reason}");
            }
            _ => panic!("opening should have failed"),
        });
    }

    #[gpui_kit::test]
    async fn cancelling_changes_nothing_and_can_be_repeated(cx: &mut TestAppContext) {
        let (window, workspace) = open_window(cx).await;

        press_open(window, cx);
        answer(None, cx);
        workspace.read_with(cx, |workspace, _| {
            assert!(matches!(workspace.screen, Screen::Welcome));
        });

        press_open(window, cx);
        assert!(cx.did_prompt_for_paths());
    }

    #[gpui_kit::test]
    async fn only_one_picker_opens_at_a_time(cx: &mut TestAppContext) {
        let (window, _) = open_window(cx).await;

        press_open(window, cx);
        press_open(window, cx);
        answer(None, cx);
        assert!(!cx.did_prompt_for_paths());
    }

    #[gpui_kit::test]
    async fn guide_opens_as_formatted_text(cx: &mut TestAppContext) {
        let (window, workspace, _folder) = open_project(cx).await;
        // The README is the second kind of guide.
        click(window, "guide-1", cx);

        assert_eq!(open_paths(&workspace, cx), ["README.md"]);
        workspace.read_with(cx, |workspace, _| match &workspace.documents[0].content {
            Content::Markdown(text) => assert_eq!(text.as_ref(), "# Hello"),
            _ => panic!("the README should be formatted"),
        });
    }

    #[gpui_kit::test]
    async fn starter_file_opens_as_code(cx: &mut TestAppContext) {
        let (window, workspace, _folder) = open_project(cx).await;
        click(window, "starter-0", cx);

        assert_eq!(open_paths(&workspace, cx), ["lib.rs"]);
        workspace.read_with(cx, |workspace, _| {
            assert!(matches!(workspace.documents[0].content, Content::Plain(_)));
        });
    }

    #[gpui_kit::test]
    async fn each_of_several_guides_can_be_opened(cx: &mut TestAppContext) {
        let (window, workspace, _folder) = open_project(cx).await;
        // The second file of the third kind. The row around it must not react as well.
        click(window, "guide-2-1", cx);
        assert_eq!(open_paths(&workspace, cx), ["LICENSE-MIT"]);
    }

    #[gpui_kit::test]
    async fn back_returns_to_the_previous_page(cx: &mut TestAppContext) {
        let (window, workspace, _folder) = open_project(cx).await;
        click(window, "guide-1", cx);
        follow(window, &workspace, "LICENSE-MIT", cx);
        assert_eq!(open_paths(&workspace, cx), ["README.md", "LICENSE-MIT"]);

        click(window, "back", cx);
        assert_eq!(open_paths(&workspace, cx), ["README.md"]);

        // The shortcut works too, and does nothing on the start page.
        for _ in 0..2 {
            window
                .update(cx, |_, window, cx| window.press(crate::SHORTCUTS[1], cx))
                .unwrap();
            assert!(open_paths(&workspace, cx).is_empty());
        }
    }

    #[gpui_kit::test]
    async fn links_open_files_or_the_browser(cx: &mut TestAppContext) {
        let (window, workspace, _folder) = open_project(cx).await;
        click(window, "guide-1", cx);

        follow(window, &workspace, "https://example.com", cx);
        assert_eq!(cx.opened_url().as_deref(), Some("https://example.com"));
        follow(window, &workspace, "file:///etc/hosts", cx);
        assert_eq!(open_paths(&workspace, cx), ["README.md"]);

        follow(window, &workspace, "missing.md", cx);
        workspace.read_with(cx, |workspace, _| {
            assert!(matches!(
                workspace.documents[1].content,
                Content::Unavailable(_)
            ));
        });
    }

    #[gpui_kit::test]
    async fn another_repo_closes_the_open_files(cx: &mut TestAppContext) {
        let (window, workspace, _folder) = open_project(cx).await;
        click(window, "guide-1", cx);

        let other = empty_repo();
        press_open(window, cx);
        answer(Some(other.path()), cx);
        assert!(open_paths(&workspace, cx).is_empty());
    }
}
