import SwiftUI

enum Page: String, CaseIterable, Identifiable {
    case overview = "Overview", start = "Where to start", modules = "Modules"
    case examples = "Small contributions"
    case branches = "Branches", remotes = "Remotes"
    case commits = "Commits", merges = "Merges", hotspots = "Hotspots"

    var id: Self { self }
    var icon: String {
        switch self {
        case .overview: "square.grid.2x2"
        case .start: "book"
        case .examples: "graduationcap"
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
                        links("Learn", [.examples])
                        links("Repository", [.branches, .remotes])
                        links("Activity", [.commits, .merges, .hotspots])
                    }.padding(.horizontal, 12)
                }
                Divider()
                VStack(alignment: .leading, spacing: 7) {
                    Label(repo.head.label, systemImage: "arrow.triangle.branch")
                        .font(.callout.monospaced()).lineLimit(1).truncationMode(.middle)
                    Label("Read only", systemImage: "lock").font(.caption).foregroundStyle(.secondary)
                }.padding()
            }
            .background(.thinMaterial)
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
                    .navigationDestination(for: SmallChange.self) { example in
                        ContributionGuide(root: repo.root, example: example)
                    }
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
                        .foregroundStyle(page.tint)
                    Text(page.rawValue).fontWeight(selected ? .semibold : .regular)
                    Spacer(minLength: 0)
                    if page == .branches || page == .remotes {
                        Text((page == .branches ? repo.branches.count : repo.remotes.count).formatted())
                            .font(.caption.monospacedDigit())
                    }
                }
                .padding(10)
                .foregroundStyle(Color.primary)
                .contentShape(Rectangle())
            }
            .buttonStyle(InteractiveStyle(tint: page.tint, selected: selected, focusOpacity: 0.16))
            .accessibilityAddTraits(selected ? .isSelected : [])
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
                Browser(title: "Modules", note: "Packages in the latest commit. Each file counts once.",
                        items: modules, key: \.path, search: { $0.name + " " + $0.languages.joined(separator: " ") }) {
                    ModuleRow(module: $0, largest: modules.first?.files ?? 1)
                }
            }
        case .start:
            Loading(read: { [repo] () -> Onboarding in try query("start", repo.root) }) {
                StartPage(data: $0)
            }
        case .examples:
            Loading(read: { [repo] () -> [SmallChange] in try query("examples", repo.root) }) { examples in
                Browser(hoverTint: .indigo, title: Page.examples.rawValue,
                        note: "Explore a change from the latest 100 commits. Each example touches up to 3 text files and adds or removes at most 50 lines in total.",
                        items: examples, key: \.id,
                        search: { $0.commit.searchText + " " + $0.paths.joined(separator: " ") }) {
                    ContributionLink(example: $0)
                }
            }
        case .commits:
            Loading(read: { [repo] () -> [Commit] in try query("commits", repo.root) }) { commits in
                Browser(hoverTint: .indigo, title: "Commits", note: "The latest 100 commits reachable from HEAD.",
                        items: commits, key: \.id, search: { $0.searchText }) {
                    CommitLink(commit: $0, commits: commits)
                }
            }
        case .merges:
            Loading(read: { [repo] () -> [Merge] in try query("merges", repo.root) }) { merges in
                let mergeCommits = merges.map(\.commit)
                Browser(hoverTint: .teal, title: "Merges", note: "Up to 50 merge commits. Squash and fast-forward merges leave no merge commit.",
                        items: merges, key: \.commit.id, search: { $0.commit.searchText + " " + ($0.branch ?? "") }) {
                    CommitLink(commit: $0.commit, commits: mergeCommits, merge: $0)
                }
            }
        case .hotspots:
            Loading(read: { [repo] () -> [Hotspot] in try query("hotspots", repo.root) }) { files in
                Browser(hoverTint: .orange, title: "Hotspots", note: "Files changed most often across the latest 500 non-merge commits.",
                        items: files, key: \.path, search: { $0.path }) { file in
                    FileLink(path: file.path, title: file.path, icon: "flame.fill", tint: .orange,
                             caption: count(file.changes, "change"),
                             fraction: Double(file.changes) / Double(max(1, files.first?.changes ?? 1)))
                }
            }
        }
    }
}

struct Browser<Item, Row: View>: View {
    var hoverTint: Color? = nil
    let title, note: String
    let items: [Item]
    let key: KeyPath<Item, String>
    let search: (Item) -> String
    @ViewBuilder let row: (Item) -> Row
    @ViewState private var filter = ""
    @ViewState private var reversed = false
    @FocusState private var searching: Bool

    var body: some View {
        let filtered = filter.isEmpty ? items : items.filter { search($0).localizedCaseInsensitiveContains(filter) }
        let matches = reversed ? Array(filtered.reversed()) : filtered
        VStack(alignment: .leading, spacing: 14) {
            HStack {
                Text(title).font(.largeTitle.bold())
                Text(matches.count.formatted()).font(.callout.weight(.medium).monospacedDigit())
                    .padding(.horizontal, 9).padding(.vertical, 4)
                    .background(.indigo.opacity(0.12), in: Rectangle())
                Spacer()
                HStack(spacing: 7) {
                    Button("Search", systemImage: "magnifyingglass") { searching = true }
                        .keyboardShortcut("f").help("Filter (⌘F)")
                    TextField("Filter \(title.lowercased())", text: $filter)
                        .textFieldStyle(.plain).focused($searching)
                        .onExitCommand { filter = ""; searching = false }
                    if filter.isEmpty {
                        Text("⌘F").foregroundStyle(.secondary).font(.caption)
                    } else {
                        Button("Clear filter", systemImage: "xmark.square.fill") { filter = ""; searching = true }
                    }
                }
                .labelStyle(.iconOnly).buttonStyle(.plain)
                .padding(.horizontal, 12).frame(width: 215, height: 34)
                .background(.secondary.opacity(0.08), in: Rectangle())
                .overlay(Rectangle().strokeBorder(searching ? Color.accentColor : .secondary.opacity(0.15)))
                Button {
                    reversed.toggle()
                } label: {
                    Image(systemName: reversed ? "arrow.up" : "arrow.down")
                        .frame(width: 34, height: 34)
                        .foregroundStyle(.primary)
                        .background(.secondary.opacity(0.08), in: Rectangle())
                }
                .buttonStyle(InteractiveStyle(selected: reversed))
                .contentShape(Rectangle())
                .accessibilityLabel("Reverse order")
                .help(reversed ? "Restore original order" : "Reverse order")
            }
            .padding(.horizontal, 28)
            Text(note).foregroundStyle(.secondary).padding(.horizontal, 28)
            if matches.isEmpty {
                Label(filter.isEmpty ? "No \(title.lowercased()) found" : "No matches",
                      systemImage: "magnifyingglass")
                    .foregroundStyle(.secondary)
                    .padding(.horizontal, 28)
                    .padding(.vertical, 12)
            } else if let hoverTint {
                // List adds its own horizontal gutters even with zero row insets.
                ScrollView {
                    LazyVStack(spacing: 0) {
                        ForEach(matches, id: key) { item in
                            row(item)
                                .buttonStyle(InteractiveStyle(tint: hoverTint, labelPadding: 8))
                                .padding(.horizontal, 20)
                                .padding(.vertical, 5)
                            Divider().padding(.horizontal, 28)
                        }
                    }
                }
                .id(reversed)
            } else {
                List(matches, id: key) { item in
                    row(item)
                        .padding(.vertical, 9)
                        .listRowBackground(Color.clear)
                        .listRowInsets(EdgeInsets(top: 4, leading: 28, bottom: 4, trailing: 28))
                }
                .id(reversed)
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
