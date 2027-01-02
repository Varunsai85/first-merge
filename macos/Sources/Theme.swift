import SwiftUI

enum AppTheme: String, CaseIterable, Identifiable {
    case light, dark, system

    var id: Self { self }
    var scheme: ColorScheme? {
        switch self {
        case .light: .light
        case .dark: .dark
        case .system: nil
        }
    }
}

private struct ThemeControls: ViewModifier {
    @AppStorage("appearance") private var selection: AppTheme = .light

    func body(content: Content) -> some View {
        content
            .preferredColorScheme(selection.scheme)
            .toolbar {
                Menu {
                    Picker("Theme", selection: $selection) {
                        ForEach(AppTheme.allCases) { theme in
                            Text(theme.rawValue.capitalized).tag(theme)
                        }
                    }.pickerStyle(.inline)
                } label: {
                    Label("Theme", systemImage: "paintpalette")
                }
                .help("Theme (\(selection.rawValue.capitalized))")
            }
    }
}

extension View {
    func themeControls() -> some View { modifier(ThemeControls()) }
}
