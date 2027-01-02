import SwiftUI

struct Overview: View {
    let repo: Repository
    let select: (Page) -> Void

    var body: some View {
        GeometryReader { geometry in
            let wide = geometry.size.width >= 810
            let layout = wide ? AnyLayout(HStackLayout(alignment: .top, spacing: 18))
                              : AnyLayout(VStackLayout(spacing: 18))
            ScrollView {
                VStack(alignment: .leading, spacing: 24) {
                    HStack(spacing: 15) {
                        ProjectMark(size: 52)
                        VStack(alignment: .leading, spacing: 4) {
                            Text(repo.name).font(.largeTitle.bold()).lineLimit(1)
                            Text(repo.root).foregroundStyle(.secondary).lineLimit(1)
                                .truncationMode(.middle).help(repo.root)
                        }
                        Spacer()
                        Button { select(.start) } label: {
                            Label("Where to start", systemImage: "book.fill").fontWeight(.medium)
                        }.buttonStyle(PrimaryActionStyle()).fixedSize()
                    }
                    layout {
                        Loading(read: { [repo] () -> [Commit] in try query("commits", repo.root) }) { commits in
                            Activity(commits: commits) { select(.commits) }
                        }.fixedSize(horizontal: false, vertical: true)
                        VStack(spacing: 18) {
                            modules.fixedSize(horizontal: false, vertical: true)
                            branches
                            remotes
                        }
                        .frame(width: wide ? min(380, geometry.size.width * 0.37) : nil)
                    }
                }
                .frame(maxWidth: 1160).padding(26)
                .frame(maxWidth: .infinity)
            }
        }
    }

    private var modules: some View {
        Loading(read: { [repo] () -> [Module] in try query("modules", repo.root) }) { modules in
            VStack(alignment: .leading, spacing: 14) {
                heading(.modules, modules.count)
                if modules.isEmpty { Text("No committed files yet.").foregroundStyle(.secondary) }
                ForEach(modules.prefix(4), id: \.path) { module in
                    VStack(spacing: 6) {
                        HStack {
                            Text(module.name).fontWeight(.medium).lineLimit(1).truncationMode(.middle)
                            Spacer()
                            Text(count(module.files, "file")).foregroundStyle(.secondary).monospacedDigit()
                        }
                        GeometryReader { proxy in
                            Rectangle().fill(.indigo.opacity(0.12)).overlay(alignment: .leading) {
                                Rectangle().fill(LinearGradient(colors: [.indigo, .cyan],
                                    startPoint: .leading, endPoint: .trailing))
                                    .frame(width: proxy.size.width * CGFloat(module.files) / CGFloat(modules[0].files))
                            }
                        }.frame(height: 6)
                    }.help(module.languages.joined(separator: ", "))
                }
            }.panel()
        }
    }

    private var branches: some View {
        VStack(alignment: .leading, spacing: 12) {
            heading(.branches, repo.branches.count)
            if repo.head.commit != nil || repo.branches.isEmpty {
                Text(repo.head.label).foregroundStyle(.secondary)
            }
            ForEach(repo.orderedBranches.prefix(3), id: \.self) { name in
                BranchRow(name: name, current: repo.head.branch == name).lineLimit(1)
            }
        }.panel()
    }

    private var remotes: some View {
        VStack(alignment: .leading, spacing: 12) {
            heading(.remotes, repo.remotes.count)
            if repo.remotes.isEmpty { Text("No remotes configured.").foregroundStyle(.secondary) }
            ForEach(repo.remotes.prefix(2), id: \.name) { remote in
                RemoteRow(remote: remote).lineLimit(1).truncationMode(.middle)
            }
        }.panel()
    }

    private func heading(_ page: Page, _ total: Int) -> some View {
        Button { select(page) } label: {
            HStack(spacing: 10) {
                TileIcon(symbol: page.icon, tint: page.tint)
                Text(page.rawValue).font(.title3.bold())
                Text(total.formatted()).foregroundStyle(.secondary)
                Spacer()
                Image(systemName: "arrow.up.right").foregroundStyle(.secondary)
            }
        }.buttonStyle(InteractiveStyle(tint: page.tint, inset: 6))
            .help("View all \(page.rawValue.lowercased())")
    }
}

private struct Activity: View {
    let commits: [Commit]
    let showAll: () -> Void
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @ViewState private var period = 14
    @ViewState private var selected: Date?
    @ViewState private var hovered: Date?

    var body: some View {
        let calendar = Calendar.current
        let grouped = Dictionary(grouping: commits) {
            calendar.startOfDay(for: Date(timeIntervalSince1970: $0.timestamp))
        }
        let end = grouped.keys.max() ?? calendar.startOfDay(for: Date())
        let days = (0..<period).reversed().compactMap { calendar.date(byAdding: .day, value: -$0, to: end) }
        let peak = max(1, days.map { grouped[$0]?.count ?? 0 }.max() ?? 0)
        let visible = selected.map { grouped[$0] ?? [] } ?? Array(commits.prefix(5))
        VStack(spacing: 18) {
            VStack(alignment: .leading, spacing: 14) {
                HStack {
                    Label("Activity", systemImage: "chart.bar.fill").font(.title3.bold())
                    Spacer()
                    HStack(spacing: 0) {
                        ForEach([14, 30], id: \.self) { days in
                            Button {
                                period = days
                            } label: {
                                Text(days == 14 ? "2 weeks" : "30 days")
                                    .font(.callout.weight(period == days ? .bold : .regular))
                                    .foregroundStyle(.primary)
                                    .padding(.horizontal, 10).padding(.vertical, 5)
                            }
                            .buttonStyle(InteractiveStyle(tint: .indigo, selected: period == days))
                            .accessibilityAddTraits(period == days ? .isSelected : [])
                        }
                    }
                    .fixedSize()
                    .accessibilityElement(children: .contain)
                    .accessibilityLabel("Period")
                    .onChange(of: period) { selected = nil; hovered = nil }
                }
                if commits.isEmpty {
                    Text("No commits yet.").foregroundStyle(.secondary)
                } else {
                    if let date = hovered ?? selected {
                        Text("\(date.formatted(date: .abbreviated, time: .omitted)) · \(count(grouped[date]?.count ?? 0, "commit"))")
                            .monospacedDigit()
                    } else {
                        Text("Daily activity · \(count(commits.count, "commit")) sampled")
                            .foregroundStyle(.secondary)
                    }
                    HStack(alignment: .bottom, spacing: 0) {
                        ForEach(days, id: \.self) { day in
                            bar(day, total: grouped[day]?.count ?? 0, peak: peak)
                        }
                    }.frame(height: 90)
                        .animation(reduceMotion ? nil : .easeInOut(duration: 0.2), value: period)
                    HStack {
                        Text(days.first ?? end, format: .dateTime.month().day())
                        Spacer()
                        Text(end, format: .dateTime.month().day().year())
                    }.font(.caption).foregroundStyle(.secondary)
                }
            }.panel()
            if !commits.isEmpty {
                VStack(alignment: .leading, spacing: 12) {
                    HStack {
                        if let selected {
                            Text(selected, format: .dateTime.month(.wide).day()).font(.title3.bold())
                            Button("Clear date", systemImage: "xmark.square.fill") { self.selected = nil }
                                .labelStyle(.iconOnly).buttonStyle(.borderless).help("Clear date")
                        } else {
                            Text("Recent commits").font(.title3.bold())
                        }
                        Spacer()
                        Button("View all", action: showAll).buttonStyle(.link)
                    }
                    ForEach(visible) { commit in
                        Divider()
                        CommitLink(commit: commit, commits: commits)
                            .buttonStyle(InteractiveStyle(tint: .indigo, inset: 8))
                    }
                }.panel()
            }
        }
    }

    private func bar(_ day: Date, total: Int, peak: Int) -> some View {
        let active = hovered == day || selected == day
        return Button {
            withAnimation(reduceMotion ? nil : .easeInOut(duration: 0.16)) {
                selected = selected == day ? nil : day
            }
        } label: {
            ZStack(alignment: .bottom) {
                Rectangle().fill(.secondary.opacity(active ? 0.16 : 0.055))
                Rectangle()
                    .fill((active ? Color.cyan : .indigo).gradient)
                    .opacity(total == 0 ? 0.18 : 1)
                    .frame(height: max(3, 90 * CGFloat(total) / CGFloat(peak)))
            }.padding(.horizontal, 2).contentShape(Rectangle())
        }
        .buttonStyle(.plain).disabled(total == 0)
        .onHover { inside in
            if inside { hovered = day } else if hovered == day { hovered = nil }
        }
        .accessibilityLabel("\(day.formatted(date: .abbreviated, time: .omitted)), \(count(total, "commit"))")
        .accessibilityAddTraits(selected == day ? .isSelected : [])
        .help(total > 0 ? "Filter commits by this date" : "No activity")
    }
}

#if FIRST_MERGE_PREVIEWS
#Preview("Overview") {
    Workspace(repo: Sample.repo)
        .frame(width: 1120, height: 720)
}
#endif
