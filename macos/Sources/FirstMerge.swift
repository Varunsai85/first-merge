import SwiftUI
// Explicitly use the property wrapper on Command Line Tools without SwiftUIMacros.
typealias ViewState<Value> = SwiftUI.State<Value>

#if !FIRST_MERGE_PREVIEWS
@main
struct FirstMerge: App {
    @ViewState private var folder = CommandLine.arguments.dropFirst().first { !$0.hasPrefix("-") }
    @ViewState private var revision = UUID()

    var body: some Scene {
        Window("First Merge", id: "workspace") {
            Group {
                if let folder {
                    Loading(read: { () -> Repository in try query("open", folder) }) { repo in
                        Workspace(repo: repo)
                    }
                    .id(revision)
                } else {
                    Welcome(choose: choose)
                }
            }
            .frame(minWidth: 900, minHeight: 560)
            .themeControls()
            .toolbar {
                Button("Refresh", systemImage: "arrow.clockwise") { revision = UUID() }
                    .disabled(folder == nil).keyboardShortcut("r")
                Button("Open Repository…", systemImage: "folder", action: choose)
                    .help("Open Repository (⌘O)")
            }
            .onAppear { NSApp.activate(ignoringOtherApps: true) }
        }
        .defaultSize(width: 1160, height: 790)
        .commands {
            CommandGroup(replacing: .newItem) {
                Button("Open Repository…", action: choose).keyboardShortcut("o")
            }
        }
    }

    private func choose() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = false
        panel.canChooseDirectories = true
        panel.prompt = "Open Repository"
        if panel.runModal() == .OK, let url = panel.url {
            folder = url.path
            revision = UUID()
        }
    }
}
#endif

struct Welcome: View {
    let choose: () -> Void

    var body: some View {
        VStack(spacing: 18) {
            ProjectMark(size: 86)
            Text("First Merge").font(.system(size: 36, weight: .bold, design: .default))
            Text("Explore a local Git repository and find your first contribution.")
                .foregroundStyle(.secondary).font(.title3)
            Button("Open Repository…", systemImage: "folder", action: choose)
                .buttonStyle(PrimaryActionStyle()).padding(.top, 8)
            Label("Read only  ·  Works offline", systemImage: "lock")
                .font(.callout).foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(RadialGradient(colors: [.indigo.opacity(0.13), .clear],
                                   center: .center, startRadius: 10, endRadius: 410))
    }
}

// Each request belongs to its view. Discard stale results after navigation.
struct Loading<Value: Sendable, Content: View>: View {
    let read: @Sendable () throws -> Value
    @ViewBuilder let content: (Value) -> Content
    @ViewState private var value: Value?
    @ViewState private var error: String?

    var body: some View {
        Group {
            if let value {
                content(value)
            } else if let error {
                ContentUnavailableView("Unable to load", systemImage: "exclamationmark.triangle",
                                       description: Text(error))
            } else {
                ProgressView()
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .task {
            guard value == nil else { return }
            do {
                let result = try await Task.detached(priority: .userInitiated, operation: read).value
                if !Task.isCancelled { value = result }
            } catch {
                if !Task.isCancelled { self.error = error.localizedDescription }
            }
        }
    }
}

#if FIRST_MERGE_PREVIEWS
#Preview("Welcome") {
    SampleWelcome()
        .frame(width: 1120, height: 720)
}
#endif
