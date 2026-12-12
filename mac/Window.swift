// File Sutra's own window on the Mac: starts the engine beside it and shows its page.
// Closing the window quits this; the engine stops by itself once idle, never halfway through a move.
import Cocoa
import WebKit

final class App: NSObject, NSApplicationDelegate, WKUIDelegate, WKNavigationDelegate {
    var window: NSWindow!
    var web: WKWebView!
    // the engine tells us, and only us, where its page is
    var page: URLRequest?

    func applicationDidFinishLaunching(_ note: Notification) {
        let engine = Process()
        engine.executableURL = Bundle.main.executableURL!.deletingLastPathComponent().appendingPathComponent("filesutra")
        engine.arguments = ["--app", "--no-open"] + CommandLine.arguments.dropFirst().filter { $0 == "--demo" }
        let output = Pipe()
        engine.standardOutput = output
        output.fileHandleForReading.readabilityHandler = { [weak self] handle in
            let said = String(data: handle.availableData, encoding: .utf8) ?? ""
            guard let line = said.split(separator: "\n").first(where: { $0.hasPrefix("http://127.0.0.1:") }),
                  let url = URL(string: String(line)) else { return }
            handle.readabilityHandler = nil
            DispatchQueue.main.async {
                self?.page = URLRequest(url: url)
                self?.web.load(URLRequest(url: url))
            }
        }
        try? engine.run()

        web = WKWebView(frame: .zero)
        web.uiDelegate = self
        web.navigationDelegate = self
        window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1100, height: 860),
                          styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        window.title = "File Sutra"
        window.contentView = web
        window.center()
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    // the engine may still be starting
    func webView(_ view: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { if let page = self.page { self.web.load(page) } }
    }

    // a web view shows no confirm() dialog unless the app draws it
    func webView(_ view: WKWebView, runJavaScriptConfirmPanelWithMessage message: String,
                 initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping (Bool) -> Void) {
        let alert = NSAlert()
        alert.messageText = message
        alert.addButton(withTitle: "OK")
        alert.addButton(withTitle: "Cancel")
        alert.beginSheetModal(for: window) { completionHandler($0 == .alertFirstButtonReturn) }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}

let app = NSApplication.shared
let delegate = App()
app.delegate = delegate
app.setActivationPolicy(.regular)
let bar = NSMenu()
let item = NSMenuItem()
bar.addItem(item)
let menu = NSMenu()
menu.addItem(withTitle: "Quit File Sutra", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
item.submenu = menu
app.mainMenu = bar
app.run()
