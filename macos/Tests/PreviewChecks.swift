import Foundation

@main
struct PreviewChecks {
    static func main() throws {
        let root = Sample.repo.root
        let modules: [Module] = try query("modules", root)
        let commits: [Commit] = try query("commits", root)
        let merges: [Merge] = try query("merges", root)
        precondition(!modules.isEmpty && !commits.isEmpty && !merges.isEmpty)
        let empty: [Merge] = try query("merges", Sample.empty.root)
        precondition(empty.isEmpty)

        let start: Onboarding = try query("start", root)
        let hotspots: [Hotspot] = try query("hotspots", root)
        let paths = start.guides.map(\.path) + start.starters.map(\.path) + hotspots.map(\.path)
        for path in Set(paths) {
            let document: Document = try query(path.hasSuffix(".md") ? "markdown" : "dark", root, path)
            let history: [Commit] = try query("history", root, path)
            precondition(!document.text.isEmpty && !history.isEmpty)
            for commit in history {
                let detail: CommitDetail = try query("detail", root, commit.id)
                let change = try detail.change(for: path)
                let patch: Patch = try query("patch", root, change.pair)
                precondition(patch.text?.isEmpty == false)
            }
        }
        print("Preview data checks passed")
    }
}
