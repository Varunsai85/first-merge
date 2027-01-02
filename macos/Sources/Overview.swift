import SwiftUI

extension View {
    func panel() -> some View {
        padding(20).frame(maxWidth: .infinity, alignment: .leading)
            .background(Color(nsColor: .textBackgroundColor).opacity(0.82), in: RoundedRectangle(cornerRadius: 16))
            .overlay(RoundedRectangle(cornerRadius: 16).stroke(.primary.opacity(0.075)))
    }
}

struct Overview: View {
    let repo: Repository
    let select: (Page) -> Void

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                banner
                HStack(alignment: .top, spacing: 18) {
                    VStack(alignment: .leading, spacing: 16) {
                        heading(.branches, repo.branches.count)
                        Divider()
                        if repo.branches.isEmpty { Text("No local branches yet.").foregroundStyle(.secondary) }
                        ForEach(repo.orderedBranches.prefix(3), id: \.self) { name in
                            BranchRow(name: name, current: name == repo.head.branch).lineLimit(1)
                        }
                    }.frame(maxHeight: .infinity, alignment: .top).panel()
                    VStack(alignment: .leading, spacing: 16) {
                        heading(.remotes, repo.remotes.count)
                        Divider()
                        if repo.remotes.isEmpty { Text("No remotes configured.").foregroundStyle(.secondary) }
                        ForEach(repo.remotes.prefix(2), id: \.name) { remote in
                            RemoteRow(remote: remote).lineLimit(1).truncationMode(.middle)
                        }
                    }.frame(maxHeight: .infinity, alignment: .top).panel()
                }.fixedSize(horizontal: false, vertical: true)
                Loading(read: { [repo] () -> [Module] in try query("modules", repo.root) }) { modules in
                    VStack(alignment: .leading, spacing: 16) {
                        heading(.modules, modules.count)
                        if modules.isEmpty { Text("No committed files yet.").foregroundStyle(.secondary) }
                        ForEach(modules.prefix(5), id: \.path) { module in
                            Divider()
                            ModuleRow(module: module, largest: modules.first?.files ?? 1)
                        }
                    }.panel()
                }
                Loading(read: { [repo] () -> [Commit] in try query("commits", repo.root) }) { commits in
                    VStack(alignment: .leading, spacing: 16) {
                        heading(.commits, nil)
                        if commits.isEmpty { Text("No commits yet.").foregroundStyle(.secondary) }
                        ForEach(commits.prefix(3)) { commit in
                            Divider()
                            CommitRow(commit: commit)
                        }
                    }.panel()
                }
            }
            .frame(maxWidth: 1080)
            .padding(28)
            // Keep the cards centered while the scroll view spans the entire detail pane.
            .frame(maxWidth: .infinity)
        }
    }

    func heading(_ page: Page, _ total: Int?) -> some View {
        Button { select(page) } label: {
            HStack(spacing: 10) {
                Image(systemName: page.icon).foregroundStyle(page.tint)
                Text(page == .commits ? "Recent commits" : page.rawValue).font(.title3.bold())
                if let total {
                    Text(total.formatted()).font(.callout.weight(.medium))
                        .padding(.horizontal, 8).padding(.vertical, 3)
                        .background(page.tint.opacity(0.12), in: Capsule())
                }
                Spacer()
                Image(systemName: "chevron.right").foregroundStyle(.secondary)
            }.contentShape(Rectangle())
        }.buttonStyle(.plain).help("View all \(page.rawValue.lowercased())")
    }

    var banner: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(repo.name).font(.system(size: 30, weight: .bold, design: .rounded))
                .lineLimit(1).truncationMode(.middle)
            Text(repo.root).foregroundStyle(.white.opacity(0.8)).lineLimit(1).truncationMode(.middle)
            HStack(spacing: 18) {
                Label(repo.head.label, systemImage: "arrow.triangle.branch")
                    .font(.body.monospaced()).lineLimit(1)
                Button { select(.start) } label: {
                    Label("Where to start", systemImage: "book")
                        .font(.headline).padding(.horizontal, 14).padding(.vertical, 8)
                        .background(.white.opacity(0.18), in: Capsule())
                }.buttonStyle(.plain).fixedSize()
            }.padding(.top, 5)
        }
        .foregroundStyle(.white)
        .padding(24).padding(.trailing, 180)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(alignment: .trailing) {
            Canvas { context, size in
                for lane in 0...2 {
                    let y = CGFloat(38 + lane * 42)
                    let x = CGFloat(55 + lane * 38)
                    let color = [Color.mint, .white, .cyan][lane]
                    var path = Path()
                    path.move(to: CGPoint(x: x, y: y))
                    path.addCurve(to: CGPoint(x: x + 86, y: 80),
                                  control1: CGPoint(x: x + 48, y: y),
                                  control2: CGPoint(x: x + 38, y: 80))
                    path.addLine(to: CGPoint(x: size.width, y: 80))
                    context.stroke(path, with: .color(color.opacity(0.65)), lineWidth: 3)
                    context.fill(Path(ellipseIn: CGRect(x: x - 6, y: y - 6, width: 12, height: 12)),
                                 with: .color(color))
                }
            }.frame(width: 230, height: 160).accessibilityHidden(true)
        }
        .background(LinearGradient(colors: [Color(red: 0.12, green: 0.15, blue: 0.32), .indigo],
                                   startPoint: .leading, endPoint: .trailing),
                    in: RoundedRectangle(cornerRadius: 18))
    }
}

#if FIRST_MERGE_PREVIEWS
#Preview("Overview") {
    Workspace(repo: Sample.repo)
        .frame(width: 1120, height: 720)
}
#endif
