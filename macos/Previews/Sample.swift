import Foundation

enum Sample {
    static let repo = Repository(
        root: "/Projects/field-notes",
        head: .init(branch: "main", unborn: nil, commit: nil),
        branches: ["docs/setup", "feature/search", "main", "release/1.0"],
        remotes: [.init(name: "origin", url: "https://example.org/team/field-notes.git")]
    )
    static let empty = Repository(
        root: "/Projects/new-project", head: .init(branch: "main", unborn: true, commit: nil),
        branches: [], remotes: []
    )
    static let code = "core/src/search.rs"
    static let readme = "README.md"
    static let commits = [
        Commit(id: "ac742f1", shortID: "ac742f1", title: "Ignore case when searching notes",
               author: "Maya Rao", timestamp: 1767600000),
        Commit(id: "b820db4", shortID: "b820db4", title: "Merge branch 'docs/setup'",
               author: "Eli Park", timestamp: 1767513600),
        Commit(id: "71f89e3", shortID: "71f89e3", title: "Add note search and a setup guide",
               author: "Alex Lee", timestamp: 1767427200)
    ]
    static let onboarding = Onboarding(
        guides: [.init(path: "CONTRIBUTING.md", kind: "Contributing"), .init(path: readme, kind: "Readme")],
        starters: [.init(path: code, lines: 24, changes: 2)]
    )
    static let source = """
    pub fn matches(note: &str, query: &str) -> bool {
        note.to_lowercase().contains(&query.to_lowercase())
    }
    """
    static let documents = [
        code: source,
        readme: "# Field Notes\n\nSearch local notes from the terminal.\n\nRead [the contribution guide](CONTRIBUTING.md) or [the search code](core/src/search.rs).",
        "CONTRIBUTING.md": "# Contributing\n\nRun `cargo test` before opening a pull request.\n\n[Back to the README](README.md)"
    ]
    static func detail(_ id: String) throws -> CommitDetail {
        guard let commit = commits.first(where: { $0.id == id }) else {
            throw ReadError(message: "Unknown sample commit.")
        }
        let initial = commit == commits[2]
        let search = commit == commits[0]
        let paths = initial ? documents.keys.sorted() : [search ? code : readme]
        let files = paths.map {
            ChangedFile(path: $0, before: initial ? nil : "previous", after: $0, submodule: false)
        }
        let body = search ? "\n\nMatch both the note and the search term in lowercase.\n\nThis also handles mixed-case titles." : ""
        return CommitDetail(message: commit.title + body, parent: initial ? nil : commits[2].id, files: files)
    }

    static func patch(_ pair: String) -> Patch {
        if pair.hasPrefix(":") {
            let lines = (documents[String(pair.dropFirst())] ?? "").components(separatedBy: "\n")
            return Patch(text: "@@ -0,0 +1,\(lines.count) @@\n+" + lines.joined(separator: "\n+"),
                         reason: nil, added: lines.count, removed: 0)
        }
        if pair.hasSuffix(code) {
            return Patch(text: """
            @@ -1,3 +1,3 @@
             pub fn matches(note: &str, query: &str) -> bool {
            -    note.contains(query)
            +    note.to_lowercase().contains(&query.to_lowercase())
             }
            """, reason: nil, added: 1, removed: 1)
        }
        return Patch(text: "@@ -1 +1,2 @@\n # Field Notes\n+Search local notes from the terminal.",
                     reason: nil, added: 1, removed: 0)
    }
}

// Match the bridge's typed responses so navigation and background loading use the real views.
func query<T: Decodable>(_ operation: String, _ root: String, _ file: String = "") throws -> T {
    let empty = root == Sample.empty.root
    let value: Any
    switch operation {
    case "modules":
        value = empty ? [Module]() : [
            Module(path: "core", languages: ["Rust"], files: 42),
            Module(path: "cli", languages: ["Rust", "Shell"], files: 17),
            Module(path: "", languages: ["Shell"], files: 5)
        ]
    case "examples":
        value = empty ? [] : [SmallChange(commit: Sample.commits[0], paths: [Sample.code],
                                          tests: [], added: 1, removed: 1)]
    case "commits": value = empty ? [] : Sample.commits
    case "merges": value = empty ? [] : [Merge(commit: Sample.commits[1], branch: "docs/setup", count: 2)]
    case "hotspots":
        value = empty ? [] : [Hotspot(path: Sample.code, changes: 2)]
    case "start": value = empty ? Onboarding(guides: [], starters: []) : Sample.onboarding
    case "history":
        value = Sample.commits.filter { commit in
            (try? Sample.detail(commit.id).change(for: file)) != nil
        }
    case "detail": value = try Sample.detail(file)
    case "patch": value = Sample.patch(file)
    case "resolve": value = file
    case "markdown", "light", "dark":
        guard let text = Sample.documents[file] else { throw ReadError(message: "Unknown sample file.") }
        value = Document(text: text, spans: file == Sample.code ? [[6, 0xAB68D4]] : [])
    default: throw ReadError(message: "Missing preview data for \(operation).")
    }
    guard let result = value as? T else { throw ReadError(message: "Unexpected type for \(operation).") }
    return result
}
