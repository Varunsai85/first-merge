import SwiftUI

func count(_ value: Int, _ unit: String) -> String {
    "\(value.formatted()) \(unit)\(value == 1 ? "" : "s")"
}

struct BranchRow: View {
    let name: String
    let current: Bool

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: "arrow.triangle.branch").foregroundStyle(.teal)
            Text(name).font(.body.monospaced()).textSelection(.enabled)
            Spacer()
            if current {
                Text("Current").font(.caption.bold()).foregroundStyle(.teal)
                    .padding(.horizontal, 10).padding(.vertical, 4).background(.teal.opacity(0.12), in: Capsule())
            }
        }
    }
}

struct RemoteRow: View {
    let remote: Repository.Remote

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: "network").foregroundStyle(.blue)
            VStack(alignment: .leading, spacing: 4) {
                Text(remote.name).font(.headline)
                Text(remote.address).foregroundStyle(.secondary).textSelection(.enabled)
            }
            Spacer()
            if remote.url != nil {
                Button("Copy address", systemImage: "doc.on.doc") {
                    NSPasteboard.general.clearContents()
                    NSPasteboard.general.setString(remote.address, forType: .string)
                }.labelStyle(.iconOnly).buttonStyle(.borderless).help("Copy displayed address")
            }
        }
    }
}

struct ModuleRow: View {
    let module: Module
    let largest: Int

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: "folder.fill").foregroundStyle(.indigo)
            Text(module.name).font(.headline).lineLimit(2).truncationMode(.middle)
            Spacer()
            Text(module.languages.joined(separator: " · ")).foregroundStyle(.secondary)
                .lineLimit(2).help(module.languages.joined(separator: ", "))
            GeometryReader { proxy in
                Capsule().fill(.indigo.opacity(0.13))
                    .overlay(alignment: .leading) {
                        Capsule().fill(.indigo.gradient)
                            .frame(width: proxy.size.width * CGFloat(module.files) / CGFloat(largest))
                    }
            }.frame(width: 100, height: 7).accessibilityHidden(true)
            Text(count(module.files, "file")).monospacedDigit().frame(minWidth: 68, alignment: .trailing)
        }
    }
}

extension Commit {
    var searchText: String { "\(title) \(author) \(id)" }
}

struct CommitRow: View {
    let commit: Commit
    var merge: Merge?

    var body: some View {
        HStack(alignment: .top, spacing: 14) {
            Image(systemName: merge == nil ? "circle.inset.filled" : "arrow.triangle.merge")
                .foregroundStyle(.indigo)
            VStack(alignment: .leading, spacing: 6) {
                Text(commit.title).font(.headline)
                if let merge {
                    Text("\(count(merge.count, "commit")) from \(merge.branch ?? "an unnamed branch")")
                        .foregroundStyle(.indigo)
                }
                HStack {
                    Text(commit.author)
                    Text("·")
                    Text(Date(timeIntervalSince1970: commit.timestamp), style: .date)
                }.foregroundStyle(.secondary)
            }
            Spacer()
            Text(commit.shortID).font(.body.monospaced()).foregroundStyle(.secondary)
                .help(commit.id)
        }
    }
}

struct FileLink: View {
    let path, title, icon: String
    let tint: Color
    let caption: String

    var body: some View {
        NavigationLink(value: path) {
            HStack(spacing: 14) {
                Image(systemName: icon).foregroundStyle(tint)
                Text(title).font(.headline).lineLimit(2).truncationMode(.middle)
                Spacer()
                Text(caption).foregroundStyle(.secondary)
                Image(systemName: "chevron.right").font(.caption).foregroundStyle(.tertiary)
            }.contentShape(Rectangle())
        }.buttonStyle(.plain)
    }
}

struct StartPage: View {
    let data: Onboarding

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 22) {
                Text("Where do I start?").font(.largeTitle.bold())
                VStack(alignment: .leading, spacing: 18) {
                    Text("Read these first").font(.title2.bold())
                    if data.guides.isEmpty { Text("No project guides found.") }
                    ForEach(data.guides, id: \.path) { guide in
                        Divider()
                        FileLink(path: guide.path, title: guide.title, icon: "book", tint: .teal, caption: guide.path)
                    }
                }.panel()
                VStack(alignment: .leading, spacing: 18) {
                    Text("Short files with tests").font(.title2.bold())
                    if data.starters.isEmpty { Text("No short files with tests found in recent commits.") }
                    ForEach(data.starters, id: \.path) { file in
                        Divider()
                        FileLink(path: file.path, title: file.path, icon: "chevron.left.forwardslash.chevron.right",
                                 tint: .indigo, caption: count(file.lines, "line") + " · " + count(file.changes, "change"))
                    }
                }.panel()
            }.padding(28)
        }
    }
}

#if FIRST_MERGE_PREVIEWS
#Preview("Where to start") {
    Workspace(repo: Sample.repo, page: .start)
        .frame(width: 1120, height: 720)
}
#endif
