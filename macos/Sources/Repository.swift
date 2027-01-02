import Foundation

struct Repository: Decodable, Sendable {
    struct Head: Decodable {
        let branch: String?
        let unborn: Bool?
        let commit: String?

        var label: String {
            if let commit { return "Detached at \(commit.prefix(7))" }
            return (branch ?? "") + (unborn == true ? " (no commits yet)" : "")
        }
    }

    struct Remote: Decodable {
        let name: String
        let url: String?

        // Fetch addresses can contain credentials or signed query parameters.
        var address: String {
            guard let url else { return "No fetch address" }
            guard url.contains("://") else { return url }
            guard var parts = URLComponents(string: url) else { return "Address unavailable" }
            parts.user = nil
            parts.password = nil
            parts.query = nil
            parts.fragment = nil
            return parts.string ?? "Address unavailable"
        }
    }

    let root: String
    let head: Head
    let branches: [String]
    let remotes: [Remote]
    var name: String { URL(fileURLWithPath: root).lastPathComponent }
    var orderedBranches: [String] {
        guard let current = head.branch, branches.contains(current) else { return branches }
        return [current] + branches.filter { $0 != current }
    }
}

struct Module: Decodable, Sendable {
    let path: String
    let languages: [String]
    let files: Int
    var name: String { path.isEmpty ? "Repository root" : path }
}

struct Hotspot: Decodable, Sendable {
    let path: String
    let changes: Int
}

struct Merge: Decodable, Sendable {
    let commit: Commit
    let branch: String?
    let count: Int
}

struct Onboarding: Decodable, Sendable {
    struct Guide: Decodable {
        let path, kind: String
        var title: String {
            switch kind {
            case "Contributing": "How to contribute"
            case "Readme": "What the project does"
            case "License": "License"
            case "CodeOfConduct": "Code of conduct"
            case "PullRequestTemplate": "Pull request template"
            default: path
            }
        }
    }

    struct Starter: Decodable {
        let path: String
        let lines, changes: Int
    }

    let guides: [Guide]
    let starters: [Starter]
}

struct Commit: Decodable, Identifiable, Hashable, Sendable {
    let id, shortID, title, author: String
    let timestamp: TimeInterval
}

struct SmallChange: Decodable, Identifiable, Hashable, Sendable {
    let commit: Commit
    let paths, tests: [String]
    let added, removed: Int
    var id: String { commit.id }
}

struct Document: Decodable, Sendable {
    let text: String
    let spans: [[Int]]
}

private struct Response<T: Decodable>: Decodable {
    let value: T?
    let error: String?
}

struct ReadError: LocalizedError {
    let message: String
    var errorDescription: String? { message }
}

#if !FIRST_MERGE_PREVIEWS
func query<T: Decodable>(_ operation: String, _ root: String, _ file: String = "") throws -> T {
    guard let pointer = fm_query(operation, root, file) else {
        throw ReadError(message: "No response from Rust.")
    }
    defer { fm_free(pointer) }
    let data = Data(bytes: pointer, count: strlen(pointer))
    let response = try JSONDecoder().decode(Response<T>.self, from: data)
    guard let value = response.value else {
        throw ReadError(message: response.error ?? "No matching file.")
    }
    return value
}
#endif

func linkedFile(from file: String, url: URL) -> String? {
    guard url.scheme == nil, url.host == nil,
          let path = URLComponents(url: url, resolvingAgainstBaseURL: false)?.path,
          !path.isEmpty, !path.contains("\0"), !path.contains(":") else { return nil }
    return try? query("resolve", file, path)
}

struct CommitDetail: Decodable, Sendable {
    let message: String
    let parent: String?
    let files: [ChangedFile]

    func change(for path: String) throws -> ChangedFile {
        // Git distinguishes filenames even when Unicode normalization differs.
        guard let change = files.first(where: { $0.path.utf8.elementsEqual(path.utf8) }) else {
            throw ReadError(message: "This commit has no change for the selected file.")
        }
        return change
    }
}

struct ChangedFile: Decodable, Sendable {
    let path: String
    let before, after: String?
    let submodule: Bool
    var pair: String { (before ?? "") + ":" + (after ?? "") }
    var status: String { before == nil ? "Added" : after == nil ? "Deleted" : "Modified" }
}

struct Patch: Decodable, Sendable {
    let text, reason: String?
    let added, removed: Int?
}
