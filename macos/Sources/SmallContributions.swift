import SwiftUI

struct ContributionLink: View {
    let example: SmallChange

    var body: some View {
        NavigationLink(value: example) {
            HStack(spacing: 14) {
                TileIcon(symbol: "graduationcap", tint: .indigo)
                VStack(alignment: .leading, spacing: 5) {
                    Text(example.commit.title).font(.headline).lineLimit(2)
                    Text(example.paths.joined(separator: "  ·  "))
                        .font(.callout.monospaced()).foregroundStyle(.secondary)
                        .lineLimit(1).truncationMode(.middle)
                }
                Spacer()
                if !example.tests.isEmpty {
                    Label("Tests", systemImage: "checkmark.diamond").foregroundStyle(.teal)
                }
                Text(count(example.paths.count, "file")).foregroundStyle(.secondary)
                Text("+\(example.added)").foregroundStyle(.green)
                Text("−\(example.removed)").foregroundStyle(.red)
                Image(systemName: "chevron.right").foregroundStyle(.secondary)
            }
            .monospacedDigit()
            .contentShape(Rectangle())
        }
    }
}

struct ContributionGuide: View {
    let root: String
    let example: SmallChange
    @ViewState private var revealed = false

    var body: some View {
        Loading(read: { [root, example] () -> CommitDetail in
            try query("detail", root, example.id)
        }) { detail in
            ScrollView {
                VStack(alignment: .leading, spacing: 20) {
                    Label("1. Understand the goal", systemImage: "text.alignleft").font(.title2.bold())
                    VStack(alignment: .leading, spacing: 12) {
                        HStack {
                            Text(example.commit.author).bold()
                            Text(Date(timeIntervalSince1970: example.commit.timestamp), style: .date)
                            Spacer()
                            Text(example.commit.shortID).monospaced()
                        }.foregroundStyle(.secondary)
                        Text(verbatim: detail.message.trimmingCharacters(in: .whitespacesAndNewlines))
                            .lineSpacing(4).textSelection(.enabled)
                    }.panel()

                    Label("2. Trace the change", systemImage: "arrow.left.arrow.right").font(.title2.bold())
                    Text("This example fits in \(count(example.paths.count, "file")) with \(count(example.added + example.removed, "line")) added or removed.")
                        .foregroundStyle(.secondary)
                    if !revealed {
                        VStack(alignment: .leading, spacing: 10) {
                            ForEach(detail.files.indices, id: \.self) { index in
                                let file = detail.files[index]
                                HStack {
                                    Text(file.path).monospaced()
                                    Spacer()
                                    Text(file.status).foregroundStyle(.secondary)
                                }
                            }
                        }.panel()
                        Text("Based on the message, what would you expect to change in these files?")
                        Button("Reveal diff", systemImage: "eye") { revealed = true }
                            .buttonStyle(PrimaryActionStyle())
                    } else {
                        Text("Lines starting with − were removed. Lines starting with + were added. The lines around them show where the change happened.")
                        ForEach(detail.files.indices, id: \.self) { index in
                            FileDiff(root: root, file: detail.files[index])
                        }
                        Label("3. Check your understanding", systemImage: "checkmark.diamond").font(.title2.bold())
                        VStack(alignment: .leading, spacing: 10) {
                            if example.tests.isEmpty {
                                Text("No separate test file was detected in this change.").foregroundStyle(.secondary)
                                Text("What would you compare before and after this change? Think about the result, the time it takes, or what a reader learns. What should stay the same?")
                            } else {
                                Text("Look for a check in these likely test files.").foregroundStyle(.secondary)
                                ForEach(example.tests, id: \.self) { path in
                                    Text(path).monospaced()
                                }
                                Text("What result does the test expect? Would the previous version have produced it?")
                            }
                        }.panel()
                        Button("Hide diff", systemImage: "eye.slash") { revealed = false }
                            .buttonStyle(InteractiveStyle(labelPadding: 8))
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading).padding(28)
            }
        }
        .background(Color(nsColor: .windowBackgroundColor))
        .navigationTitle("Small contributions")
        .navigationSubtitle(example.commit.title)
    }
}

#if FIRST_MERGE_PREVIEWS
#Preview("Small contributions") {
    Workspace(repo: Sample.repo, page: .examples)
        .frame(width: 1120, height: 720)
}
#endif
