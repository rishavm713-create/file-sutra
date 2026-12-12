// File Sutra's own window on the Mac: starts the engine beside it and shows its page.
// Closing the window quits this; the engine stops by itself once idle, never halfway through a move.
import Cocoa
import WebKit

final class App: NSObject, NSApplicationDelegate, WKUIDelegate, WKNavigationDelegate {
    var window: NSWindow!
    var web: WKWebView!
    // the engine writes the key; without it the page stays shut
    var page: URLRequest {
        let file = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("FileSutra/key")
        let key = (try? String(contentsOf: file, encoding: .utf8))?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        return URLRequest(url: URL(string: "http://127.0.0.1:8770/?k=\(key.filter { $0.isHexDigit })")!)
    }

    func applicationDidFinishLaunching(_ note: Notification) {
        let engine = Process()
        engine.executableURL = Bundle.main.executableURL!.deletingLastPathComponent().appendingPathComponent("filesutra")
        engine.arguments = ["--app", "--no-open"] + CommandLine.arguments.dropFirst().filter { $0 == "--demo" }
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
        web.load(page)
    }

    // the engine may still be starting
    func webView(_ view: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { self.web.load(self.page) }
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
