import SwiftUI

/// Keep hit areas stable while highlighting links, buttons and sidebar items.
struct InteractiveStyle: ButtonStyle {
    var tint: Color = .accentColor
    var selected = false
    var focusOpacity = 0.09
    var inset: CGFloat = 0
    var labelPadding: CGFloat = 0

    func makeBody(configuration: Configuration) -> some View {
        Surface(configuration: configuration, style: self)
    }

    private struct Surface: View {
        let configuration: Configuration
        let style: InteractiveStyle
        @Environment(\.isFocused) private var focused
        @ViewState private var hovering = false
        @Environment(\.accessibilityReduceMotion) private var reduceMotion

        var body: some View {
            configuration.label
                .padding(style.labelPadding)
                .contentShape(Rectangle())
                .background {
                    let opacity = focused || style.selected ? style.focusOpacity : (hovering ? 0.09 : 0)
                    Rectangle()
                        .fill(style.tint.opacity(configuration.isPressed ? 0.19 : opacity))
                        .padding(-style.inset)
                }
                .onHover { hovering = $0 }
                .animation(reduceMotion ? nil : .easeOut(duration: 0.13), value: hovering)
        }
    }
}

struct TileIcon: View {
    let symbol: String
    let tint: Color
    var size: CGFloat = 32

    var body: some View {
        Image(systemName: symbol)
            .font(.system(size: size * 0.46, weight: .semibold))
            .foregroundStyle(tint)
            .frame(width: size, height: size)
            .background(tint.opacity(0.12), in: Rectangle())
    }
}

struct ProjectMark: View {
    let size: CGFloat

    var body: some View {
        Image(systemName: "arrow.triangle.branch")
            .font(.system(size: size * 0.48, weight: .semibold))
            .foregroundStyle(.white)
            .frame(width: size, height: size)
            .background(LinearGradient(colors: [.cyan, .indigo], startPoint: .topLeading, endPoint: .bottomTrailing),
                        in: Rectangle())
            .shadow(color: .indigo.opacity(0.2), radius: 8, y: 4)
            .accessibilityHidden(true)
    }
}

struct CopyButton: View {
    let value: String
    let label: String
    @ViewState private var copied = false

    var body: some View {
        Button {
            NSPasteboard.general.clearContents()
            copied = NSPasteboard.general.setString(value, forType: .string)
        } label: {
            Image(systemName: copied ? "checkmark" : "doc.on.doc")
                .foregroundStyle(copied ? Color.green : Color.secondary)
                .frame(width: 26, height: 26)
        }
        .buttonStyle(InteractiveStyle())
        .accessibilityLabel(copied ? "Copied" : label)
        .help(copied ? "Copied" : label)
        .task(id: copied) {
            guard copied else { return }
            try? await Task.sleep(for: .seconds(1.5))
            if !Task.isCancelled { copied = false }
        }
    }
}

struct PrimaryActionStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(.headline)
            .foregroundStyle(.white)
            .padding(.horizontal, 18).padding(.vertical, 11)
            .background(LinearGradient(colors: [.indigo, Color(red: 0.25, green: 0.32, blue: 0.81)],
                                       startPoint: .leading, endPoint: .trailing), in: Rectangle())
            .shadow(color: .indigo.opacity(0.22), radius: 6, y: 3)
            .brightness(configuration.isPressed ? -0.12 : 0)
    }
}

extension View {
    func panel() -> some View {
        padding(18).frame(maxWidth: .infinity, alignment: .leading)
            .background(Color(nsColor: .controlBackgroundColor), in: Rectangle())
            .overlay(Rectangle().strokeBorder(.primary.opacity(0.08)))
            .shadow(color: .black.opacity(0.035), radius: 6, y: 3)
    }
}
