import SwiftUI

struct Reader: View {
    let root: String
    let file: String
    let follow: (String) -> Void
    @Environment(\.colorScheme) private var scheme
    @ViewState private var showHistory = true
    @ViewState private var selected: Commit?

    var body: some View {
        HSplitView {
            Group {
                if let selected {
                    revision(selected).id(selected.id)
                } else {
                    document
                }
            }
            .frame(minWidth: 380, maxWidth: .infinity, maxHeight: .infinity)
            .layoutPriority(1)
            if showHistory {
                history.frame(minWidth: 275, idealWidth: 300, maxWidth: 360)
            }
        }
        .background(Color(nsColor: .windowBackgroundColor))
        .navigationTitle((file as NSString).lastPathComponent)
        .navigationSubtitle(file)
        .toolbar {
            Toggle("File History", systemImage: "clock.arrow.circlepath", isOn: $showHistory)
        }
    }

    private var history: some View {
        Loading(read: { [root, file] () -> [Commit] in try query("history", root, file) }) { commits in
            VStack(alignment: .leading, spacing: 0) {
                Label("Recent changes", systemImage: "clock").font(.headline).padding(16)
                Divider()
                ScrollView {
                    LazyVStack(spacing: 0) {
                        if commits.isEmpty { Text("No changes found.").padding() }
                        ForEach(commits) { commit in
                            HistoryButton(item: commit, active: commit.id == selected?.id, showDate: true) {
                                selected = commit
                            }
                            Divider()
                        }
                    }
                }
            }
        }
    }

    private func revision(_ commit: Commit) -> some View {
        VStack(spacing: 0) {
            HStack(spacing: 10) {
                Text(commit.shortID).font(.body.monospaced()).foregroundStyle(.secondary)
                Text(commit.title).font(.headline).lineLimit(1).help(commit.title)
                Spacer()
                Button {
                    selected = nil
                } label: {
                    Text("Latest file").padding(.horizontal, 10).padding(.vertical, 5)
                        .background(.secondary.opacity(0.1))
                }
                .buttonStyle(InteractiveStyle())
                .help("Return to the latest committed version")
            }.padding(14)
            Divider()
            Loading(read: { [root, file] () -> ChangedFile in
                let detail: CommitDetail = try query("detail", root, commit.id)
                return try detail.change(for: file)
            }) { change in
                ScrollView {
                    FileDiff(root: root, file: change).padding(14)
                }
            }
        }
    }

    private var document: some View {
        let markdown = ["md", "markdown"].contains((file as NSString).pathExtension.lowercased())
        let mode = markdown ? "markdown" : (scheme == .dark ? "dark" : "light")
        return Loading(read: { [root, file] () -> Document in try query(mode, root, file) }) { doc in
            ScrollView {
                if markdown {
                    MarkdownPage(source: doc.text)
                        .frame(maxWidth: 780, alignment: .leading).padding(28)
                } else {
                    Text(colored(doc)).font(.system(.body, design: .monospaced))
                        .frame(maxWidth: .infinity, alignment: .leading).padding(20)
                }
            }
            .textSelection(.enabled)
            .environment(\.openURL, OpenURLAction { url in
                if let scheme = url.scheme?.lowercased(), ["https", "http", "mailto"].contains(scheme) {
                    return .systemAction
                }
                guard let target = linkedFile(from: file, url: url) else { return .discarded }
                follow(target)
                return .handled
            })
        }
        .id(mode + file)
    }

    private func colored(_ doc: Document) -> AttributedString {
        let result = NSMutableAttributedString(string: doc.text)
        var start = 0
        for span in doc.spans {
            let rgb = span[1]
            let color = NSColor(srgbRed: CGFloat(rgb >> 16) / 255,
                                green: CGFloat(rgb >> 8 & 255) / 255,
                                blue: CGFloat(rgb & 255) / 255, alpha: 1)
            result.addAttribute(.foregroundColor, value: color, range: NSRange(location: start, length: span[0]))
            start += span[0]
        }
        return AttributedString(result)
    }
}

struct MarkdownPage: View {
    let source: String

    var body: some View {
        if let parsed = try? AttributedString(markdown: source) {
            VStack(alignment: .leading, spacing: 12) {
                ForEach(Array(parsed.runs[\.presentationIntent].enumerated()), id: \.offset) { _, run in
                    let (intent, range) = run
                    let block = Text(AttributedString(parsed[range]))
                    switch intent?.components.first?.kind {
                    case .header(let level):
                        block.font(level == 1 ? .largeTitle : level == 2 ? .title2 : .headline)
                            .bold().padding(.top, 8)
                    case .codeBlock:
                        block.font(.system(.body, design: .monospaced)).padding(12)
                            .background(.quaternary, in: Rectangle())
                    default:
                        if let item = intent?.components.first(where: {
                            if case .listItem = $0.kind { return true }
                            return false
                        }), case .listItem(let ordinal) = item.kind {
                            HStack(alignment: .top) {
                                Text(intent?.components.contains { $0.kind == .orderedList } == true ? "\(ordinal)." : "•")
                                block
                            }.padding(.leading, 12)
                        } else {
                            block
                        }
                    }
                }
            }
        } else {
            Text(source)
        }
    }
}

#if FIRST_MERGE_PREVIEWS
#Preview("Source and history") {
    SampleReader(file: Sample.code)
        .frame(width: 1120, height: 720)
}
#Preview("Markdown") {
    SampleReader(file: Sample.readme)
        .frame(width: 1120, height: 720)
}
#endif
