import SwiftUI

struct CommitRoute: Hashable {
    let initial: Commit
    let commits: [Commit]
}

struct CommitPage: View {
    let root: String
    let route: CommitRoute
    @ViewState private var selected: Commit?

    @ViewState private var detail: CommitDetail?
    @ViewState private var failure: String?

    var body: some View {
        let current = selected ?? route.initial
        HSplitView {
            Group {
                if let detail {
                    Changes(root: root, detail: detail)
                } else if let failure {
                    ContentUnavailableView("Unable to load changes", systemImage: "exclamationmark.triangle",
                                           description: Text(failure))
                } else {
                    ProgressView()
                }
            }
            .id(current.id)
            .frame(minWidth: 340, maxWidth: .infinity, maxHeight: .infinity)
            .layoutPriority(1)
            VSplitView {
                message(current, detail?.message ?? current.title)
                    .id(current.id)
                    .frame(minHeight: 235, idealHeight: 260, maxHeight: .infinity)
                commitList(current).frame(minHeight: 160, maxHeight: .infinity).layoutPriority(1)
            }
            .frame(minWidth: 290, idealWidth: 315, maxWidth: 380)
            .background(Color(nsColor: .windowBackgroundColor))
        }
        .task(id: current.id) {
            detail = nil
            failure = nil
            do {
                let result = try await Task.detached(priority: .userInitiated) { [root] () -> CommitDetail in
                    try query("detail", root, current.id)
                }.value
                if !Task.isCancelled { detail = result }
            } catch {
                if !Task.isCancelled { failure = error.localizedDescription }
            }
        }
        .navigationTitle("Commit \(current.shortID)")
        .navigationSubtitle(current.title)
    }

    private func message(_ commit: Commit, _ text: String) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Label("Commit message", systemImage: "text.alignleft").font(.headline)
            HStack {
                Text(commit.author).lineLimit(1)
                Spacer()
                Text(Date(timeIntervalSince1970: commit.timestamp), style: .date)
            }.foregroundStyle(.secondary)
            Divider()
            ScrollView {
                Text(verbatim: text.isEmpty ? "No commit message" : text)
                    .lineSpacing(4).textSelection(.enabled)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }.padding(16)
    }

    private func commitList(_ current: Commit) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            Label("Commits", systemImage: "clock").font(.headline).padding(16)
            Divider()
            ScrollViewReader { proxy in
                ScrollView {
                    LazyVStack(spacing: 0) {
                        ForEach(route.commits) { item in
                            HistoryButton(item: item, active: item.id == current.id) { selected = item }
                                .id(item.id)
                            Divider()
                        }
                    }
                }
                .onAppear { proxy.scrollTo(current.id, anchor: .center) }
            }
        }
    }
}

struct HistoryButton: View {
    let item: Commit
    let active: Bool
    var showDate = false
    let select: () -> Void

    var body: some View {
        Button(action: select) {
            VStack(alignment: .leading, spacing: 7) {
                Text(item.title).fontWeight(active ? .semibold : .medium).lineLimit(2)
                HStack {
                    Text(item.author).foregroundStyle(.secondary).lineLimit(1)
                    Spacer()
                    if showDate {
                        Text(Date(timeIntervalSince1970: item.timestamp), style: .date)
                            .foregroundStyle(.secondary).fixedSize()
                    }
                    Text(item.shortID).monospaced().foregroundStyle(active ? Color.primary : .secondary)
                }.font(.caption)
            }
            .padding(14)
            .background {
                if active { Rectangle().fill(Color.accentColor.opacity(0.18)) }
            }
            .overlay(alignment: .leading) {
                if active { Rectangle().fill(Color.accentColor).frame(width: 4) }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(InteractiveStyle())
        .accessibilityAddTraits(active ? .isSelected : [])
    }
}

private struct Changes: View {
    let root: String
    let detail: CommitDetail

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Text(count(detail.files.count, "file") + " changed").font(.headline)
                Spacer()
                Text(detail.parent.map { "vs " + $0.prefix(7) } ?? "Initial commit")
                    .font(.caption.monospaced()).foregroundStyle(.secondary)
            }.padding(16)
            Divider()
            if detail.files.isEmpty {
                ContentUnavailableView("No file changes", systemImage: "doc")
            } else {
                ScrollView {
                    LazyVStack(spacing: 14) {
                        ForEach(detail.files.indices, id: \.self) { index in
                            FileDiff(root: root, file: detail.files[index])
                        }
                    }.padding(14)
                }
            }
        }.background(Color(nsColor: .windowBackgroundColor))
    }
}

struct FileDiff: View {
    let root: String
    let file: ChangedFile
    @ViewState private var expanded = true

    var body: some View {
        VStack(spacing: 0) {
            Button { expanded.toggle() } label: {
                HStack {
                    Image(systemName: expanded ? "chevron.down" : "chevron.right").font(.caption)
                    Text(file.path).font(.headline.monospaced()).lineLimit(2).truncationMode(.middle)
                    Spacer()
                    Text(file.status).font(.caption).foregroundStyle(.secondary)
                }.padding(12).contentShape(Rectangle())
            }.buttonStyle(.plain).help(file.path)
            if expanded {
                Divider()
                if file.submodule {
                    Text("Submodule reference changed").padding()
                } else if file.before == file.after {
                    Text("File mode changed").padding()
                } else {
                    Loading(read: { [root, file] () -> Patch in try query("patch", root, file.pair) }) { patch in
                        PatchView(patch: patch)
                    }
                }
            }
        }
        .background { Rectangle().fill(Color(nsColor: .textBackgroundColor)) }
        .overlay(Rectangle().strokeBorder(.primary.opacity(0.1)))
    }
}

private struct PatchView: View {
    let patch: Patch

    var body: some View {
        if let text = patch.text, !text.isEmpty {
            let lines = text.split(whereSeparator: \.isNewline)
            LazyVStack(alignment: .leading, spacing: 0) {
                HStack {
                    Text("+\(patch.added ?? 0)").foregroundStyle(.green)
                    Text("−\(patch.removed ?? 0)").foregroundStyle(.red)
                }.fontWeight(.semibold).padding(8)
                ForEach(lines.indices, id: \.self) { index in
                    let line = lines[index]
                    let color: Color = switch line.first {
                    case "+": .green
                    case "-": .red
                    case "@": .blue
                    default: .clear
                    }
                    Text(verbatim: String(line))
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.horizontal, 10).padding(.vertical, 2)
                        .background { Rectangle().fill(color.opacity(0.14)) }
                }
            }.font(.system(size: 12, design: .monospaced)).textSelection(.enabled)
        } else {
            switch patch.reason {
            case "large": Text("Diff unavailable for files over 1 MiB.").padding()
            case "binary": Text("Binary or non-UTF-8 file").padding()
            default: Text("Empty file").padding()
            }
        }
    }
}

#if FIRST_MERGE_PREVIEWS
#Preview("Commit diff") {
    CommitPage(root: Sample.repo.root, route: CommitRoute(initial: Sample.commits[0], commits: Sample.commits))
        .frame(width: 1120, height: 720)
}
#endif
