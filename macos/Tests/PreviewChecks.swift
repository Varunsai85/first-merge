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

        let examples: [SmallChange] = try query("examples", root)
        let none: [SmallChange] = try query("examples", Sample.empty.root)
        precondition(none.isEmpty && examples.count == 1)
        let example = examples[0]
        let detail: CommitDetail = try query("detail", root, example.id)
        precondition(detail.files.map(\.path) == example.paths)
        let diff: Patch = try query("patch", root, detail.files[0].pair)
        precondition(diff.added == example.added && diff.removed == example.removed)

        let start: Onboarding = try query("start", root)
        let hotspots: [Hotspot] = try query("hotspots", root)
        precondition(!hotspots.contains { $0.path == Sample.readme })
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
