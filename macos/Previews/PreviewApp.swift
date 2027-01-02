import SwiftUI

// Only the Xcode preview target compiles this folder. No Git checkout is required.
@main
struct PreviewApp: App {
    var body: some Scene {
        Window("First Merge • Sample repository", id: "sample") {
            Workspace(repo: Sample.repo)
                .frame(minWidth: 900, minHeight: 560)
                .themeControls()
        }.defaultSize(width: 1160, height: 790)
    }
}

struct SampleWelcome: View {
    @ViewState private var opened = false

    var body: some View {
        if opened {
            Workspace(repo: Sample.repo)
        } else {
            Welcome { opened = true }
        }
    }
}

struct SampleReader: View {
    let file: String
    @ViewState private var path: [String] = []

    var body: some View {
        NavigationStack(path: $path) {
            Reader(root: Sample.repo.root, file: file) { path.append($0) }
                .navigationDestination(for: String.self) { target in
                    Reader(root: Sample.repo.root, file: target) { path.append($0) }
                }
        }
    }
}
