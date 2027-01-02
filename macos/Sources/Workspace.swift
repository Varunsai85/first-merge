import SwiftUI

enum Page: String, CaseIterable, Identifiable {
    case overview = "Overview", start = "Where to start", modules = "Modules"
    case branches = "Branches", remotes = "Remotes"
    case commits = "Commits", merges = "Merges", hotspots = "Hotspots"

    var id: Self { self }
    var icon: String {
        switch self {
        case .overview: "square.grid.2x2"
        case .start: "book"
        case .modules: "shippingbox"
        case .branches: "arrow.triangle.branch"
        case .remotes: "network"
        case .commits: "clock"
        case .merges: "arrow.triangle.merge"
        case .hotspots: "flame"
        }
    }

    var tint: Color {
        switch self {
        case .branches, .start: .teal
        case .remotes, .commits: .blue
        case .hotspots: .orange
        default: .indigo
        }
    }
}

struct Workspace: View {
    let repo: Repository
    @ViewState private var selection: Page
    @ViewState private var path = NavigationPath()

    init(repo: Repository, page: Page = .overview) {
        self.repo = repo
        _selection = ViewState(initialValue: page)
    }

    var body: some View {
        NavigationSplitView {
            VStack(alignment: .leading, spacing: 0) {
                ScrollView {
                    VStack(alignment: .leading, spacing: 3) {
                        links("Explore", [.overview, .start, .modules])
                        links("Repository", [.branches, .remotes])
                        links("Activity", [.commits, .merges, .hotspots])
                    }.padding(.horizontal, 12)
                }
                Divider()
                Label("Read only", systemImage: "lock").font(.caption)
                    .foregroundStyle(.secondary).padding()
            }
            .background(Color(nsColor: .windowBackgroundColor))
            .navigationSplitViewColumnWidth(min: 180, ideal: 210, max: 260)
            .navigationTitle(repo.name)
        } detail: {
            NavigationStack(path: $path) {
                let page = selection
                detail(page)
                    .id(page)
                    .background(Color(nsColor: .windowBackgroundColor))
                    .navigationTitle(page.rawValue)
                    .navigationSubtitle(repo.name)
                    .navigationDestination(for: CommitRoute.self) { route in
                        CommitPage(root: repo.root, route: route)
                    }
                    .navigationDestination(for: String.self) { file in
                        Reader(root: repo.root, file: file) { path.append($0) }
                    }
            }
        }
        .onChange(of: selection) { path = NavigationPath() }
    }

    @ViewBuilder func links(_ title: String, _ pages: [Page]) -> some View {
        Text(title.uppercased()).font(.caption.bold()).tracking(1.1).foregroundStyle(.secondary)
            .padding(.leading, 10).padding(.top, 20).padding(.bottom, 5)
        ForEach(pages) { page in
            let selected = selection == page
            Button {
                path = NavigationPath()
                selection = page
            } label: {
                HStack(spacing: 10) {
                    Image(systemName: page.icon).frame(width: 18)
                        .foregroundStyle(selected ? .white : page.tint)
                    Text(page.rawValue).fontWeight(selected ? .semibold : .regular)
                    Spacer(minLength: 0)
                    if page == .branches || page == .remotes {
                        Text((page == .branches ? repo.branches.count : repo.remotes.count).formatted())
                            .font(.caption.monospacedDigit())
                    }
                }
                .padding(10)
                .foregroundStyle(selected ? Color.white : Color.primary)
                .background(selected ? Color(red: 0.31, green: 0.32, blue: 0.78) : .clear,
                            in: RoundedRectangle(cornerRadius: 9))
                .contentShape(Rectangle())
            }.buttonStyle(.plain).accessibilityAddTraits(selected ? .isSelected : [])
        }
    }

    @ViewBuilder func detail(_ page: Page) -> some View {
        switch page {
        case .overview:
            Overview(repo: repo) { selection = $0 }
        case .branches:
            Browser(title: "Local branches", note: "HEAD points to \(repo.head.label).",
                    items: repo.orderedBranches, key: \.self, search: { $0 }) { name in
                BranchRow(name: name, current: repo.head.branch == name)
            }
        case .remotes:
            Browser(title: "Remotes", note: "Fetch addresses configured for this repository.",
                    items: repo.remotes, key: \.name, search: { $0.name + " " + $0.address }) {
                RemoteRow(remote: $0)
            }
        case .modules:
            Loading(read: { [repo] () -> [Module] in try query("modules", repo.root) }) { modules in
                Browser(title: "Modules", note: "Packages in the latest commit, largest first. Each file counts once.",
                        items: modules, key: \.path, search: { $0.name + " " + $0.languages.joined(separator: " ") }) {
                    ModuleRow(module: $0, largest: modules.first?.files ?? 1)
                }
            }
        case .start:
            Loading(read: { [repo] () -> Onboarding in try query("start", repo.root) }) {
                StartPage(data: $0)
            }
        case .commits:
            Loading(read: { [repo] () -> [Commit] in try query("commits", repo.root) }) { commits in
                Browser(title: "Commits", note: "The latest 100 commits reachable from HEAD.",
                        items: commits, key: \.id, search: { $0.searchText }) {
                    let commit = $0
                    Button {
                        path.append(CommitRoute(initial: commit, commits: commits))
                    } label: {
                        HStack {
                            CommitRow(commit: commit)
                            Image(systemName: "chevron.right").foregroundStyle(.secondary)
                        }.contentShape(Rectangle())
                    }.buttonStyle(.plain)
                }
            }
        case .merges:
            Loading(read: { [repo] () -> [Merge] in try query("merges", repo.root) }) { merges in
                Browser(title: "Merges", note: "Up to 50 merge commits. Squash and fast-forward merges leave no merge commit.",
                        items: merges, key: \.commit.id, search: { $0.commit.searchText + " " + ($0.branch ?? "") }) {
                    CommitRow(commit: $0.commit, merge: $0)
                }
            }
        case .hotspots:
            Loading(read: { [repo] () -> [Hotspot] in try query("hotspots", repo.root) }) { files in
                Browser(title: "Hotspots", note: "Files changed most often across the latest 500 non-merge commits.",
                        items: files, key: \.path, search: { $0.path }) { file in
                    FileLink(path: file.path, title: file.path, icon: "flame.fill", tint: .orange,
                             caption: count(file.changes, "change"))
                }
            }
        }
    }
}

struct Browser<Item, Row: View>: View {
    let title, note: String
    let items: [Item]
    let key: KeyPath<Item, String>
    let search: (Item) -> String
    @ViewBuilder let row: (Item) -> Row
    @ViewState private var filter = ""

    var body: some View {
        let matches = filter.isEmpty ? items : items.filter { search($0).localizedCaseInsensitiveContains(filter) }
        VStack(alignment: .leading, spacing: 14) {
            HStack {
                Text(title).font(.largeTitle.bold())
                Text(matches.count.formatted()).foregroundStyle(.secondary)
                Spacer()
                TextField("Filter \(title.lowercased())", text: $filter)
                    .textFieldStyle(.roundedBorder).frame(width: 210)
            }
            .padding(.horizontal, 28)
            Text(note).foregroundStyle(.secondary).padding(.horizontal, 28)
            if matches.isEmpty {
                Label(filter.isEmpty ? "No \(title.lowercased()) found" : "No matches",
                      systemImage: "magnifyingglass")
                    .foregroundStyle(.secondary)
                    .padding(.horizontal, 28)
                    .padding(.vertical, 12)
            } else {
                List(matches, id: key) { item in
                    row(item)
                        .padding(.vertical, 9)
                        .listRowBackground(Color.clear)
                        .listRowInsets(EdgeInsets(top: 4, leading: 28, bottom: 4, trailing: 28))
                }
                .listStyle(.plain)
                .scrollContentBackground(.hidden)
            }
        }
        .padding(.top, 28)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    }
}

#if FIRST_MERGE_PREVIEWS
#Preview("Overview") {
    Workspace(repo: Sample.repo, page: .overview)
        .frame(width: 1120, height: 720)
}
#Preview("Where to start") {
    Workspace(repo: Sample.repo, page: .start)
        .frame(width: 1120, height: 720)
}
#Preview("Modules") {
    Workspace(repo: Sample.repo, page: .modules)
        .frame(width: 1120, height: 720)
}
#Preview("Branches") {
    Workspace(repo: Sample.repo, page: .branches)
        .frame(width: 1120, height: 720)
}
#Preview("Remotes") {
    Workspace(repo: Sample.repo, page: .remotes)
        .frame(width: 1120, height: 720)
}
#Preview("Commits") {
    Workspace(repo: Sample.repo, page: .commits)
        .frame(width: 1120, height: 720)
}
#Preview("Merges") {
    Workspace(repo: Sample.repo, page: .merges)
        .frame(width: 1120, height: 720)
}
#Preview("Hotspots") {
    Workspace(repo: Sample.repo, page: .hotspots)
        .frame(width: 1120, height: 720)
}
#Preview("Empty repository") {
    Workspace(repo: Sample.empty, page: .merges)
        .frame(width: 1120, height: 720)
}
#endif
