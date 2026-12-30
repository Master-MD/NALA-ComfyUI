import Cocoa
import WebKit

class AppDelegate: NSObject, NSApplicationDelegate, WKUIDelegate, WKNavigationDelegate {
    var window: NSWindow!
    var webView: WKWebView!
    var engineProcess: Process?
    var port: Int = 18188
    var isQuitting: Bool = false
    var restartAttempts: Int = 0
    let maxRestarts: Int = 5

    var appSupportDir: URL {
        FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Application Support/NALA-ComfyUI-RS")
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        setupMenus()
        startEngine()

        let rect = NSRect(x: 0, y: 0, width: 1460, height: 920)
        window = NSWindow(
            contentRect: rect,
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered,
            defer: false
        )
        window.title = "NALA-ComfyUI-RS v1.3.0 — ComfyUI v0.50.0 Parity Pure Safe Rust Desktop"
        window.center()

        let cfg = WKWebViewConfiguration()
        cfg.preferences.setValue(true, forKey: "developerExtrasEnabled")
        webView = WKWebView(frame: rect, configuration: cfg)
        webView.uiDelegate = self
        webView.navigationDelegate = self
        window.contentView = webView
        window.makeKeyAndOrderFront(nil)

        waitForEngineReadyAndLoad(attempt: 0)
    }

    func setupMenus() {
        let mainMenu = NSMenu()
        let appItem = NSMenuItem()
        let appMenu = NSMenu()
        appMenu.addItem(withTitle: "Engine neu starten", action: #selector(restartEngineAction), keyEquivalent: "e")
        appMenu.addItem(NSMenuItem.separator())
        appMenu.addItem(withTitle: "Beenden", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        appItem.submenu = appMenu
        mainMenu.addItem(appItem)

        let editItem = NSMenuItem()
        let editMenu = NSMenu(title: "Bearbeiten")
        editMenu.addItem(withTitle: "Rückgängig", action: Selector(("undo:")), keyEquivalent: "z")
        editMenu.addItem(withTitle: "Ausschneiden", action: #selector(NSText.cut(_:)), keyEquivalent: "x")
        editMenu.addItem(withTitle: "Kopieren", action: #selector(NSText.copy(_:)), keyEquivalent: "c")
        editMenu.addItem(withTitle: "Einfügen", action: #selector(NSText.paste(_:)), keyEquivalent: "v")
        editMenu.addItem(withTitle: "Alles auswählen", action: #selector(NSText.selectAll(_:)), keyEquivalent: "a")
        editItem.submenu = editMenu
        mainMenu.addItem(editItem)

        let studioItem = NSMenuItem()
        let studioMenu = NSMenu(title: "Studio")
        studioMenu.addItem(withTitle: "Studio neu laden", action: #selector(reloadStudioAction), keyEquivalent: "r")
        studioMenu.addItem(withTitle: "Models & LoRAs Ordner öffnen", action: #selector(openModelsFolder), keyEquivalent: "m")
        studioMenu.addItem(withTitle: "Output Ordner öffnen", action: #selector(openOutputFolder), keyEquivalent: "o")
        studioItem.submenu = studioMenu
        mainMenu.addItem(studioItem)

        NSApplication.shared.mainMenu = mainMenu
    }

    @objc func reloadStudioAction() {
        webView.reload()
    }

    @objc func restartEngineAction() {
        restartAttempts = 0
        engineProcess?.terminate()
    }

    @objc func openModelsFolder() {
        let url = appSupportDir.appendingPathComponent("models/loras")
        try? FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        NSWorkspace.shared.open(url)
    }

    @objc func openOutputFolder() {
        let url = appSupportDir.appendingPathComponent("output")
        try? FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        NSWorkspace.shared.open(url)
    }

    func waitForEngineReadyAndLoad(attempt: Int) {
        guard attempt < 40 else {
            if let url = URL(string: "http://127.0.0.1:\(port)/") {
                webView.load(URLRequest(url: url))
            }
            return
        }
        guard let healthUrl = URL(string: "http://127.0.0.1:\(port)/health") else { return }
        var req = URLRequest(url: healthUrl)
        req.timeoutInterval = 0.25
        URLSession.shared.dataTask(with: req) { [weak self] data, _, _ in
            guard let self = self else { return }
            if let d = data, let s = String(data: d, encoding: .utf8), s.contains("nala-comfyui-rs") {
                DispatchQueue.main.async {
                    if let url = URL(string: "http://127.0.0.1:\(self.port)/") {
                        self.webView.load(URLRequest(url: url))
                    }
                }
            } else {
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.12) {
                    self.waitForEngineReadyAndLoad(attempt: attempt + 1)
                }
            }
        }.resume()
    }

    func startEngine() {
        let execDir = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS")
        let enginePath = execDir.appendingPathComponent("nala-comfyui-engine").path
        guard FileManager.default.isExecutableFile(atPath: enginePath) else { return }

        try? FileManager.default.createDirectory(at: appSupportDir, withIntermediateDirectories: true)
        let p = Process()
        p.executableURL = URL(fileURLWithPath: enginePath)
        p.arguments = ["--serve", "--port", "\(port)", "--data-dir", appSupportDir.path]
        p.terminationHandler = { [weak self] finished in
            guard let self = self, !self.isQuitting, self.restartAttempts < self.maxRestarts else { return }
            self.restartAttempts += 1
            if finished.processIdentifier == self.engineProcess?.processIdentifier {
                self.engineProcess = nil
            }
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.2) {
                self.startEngine()
                self.waitForEngineReadyAndLoad(attempt: 0)
            }
        }
        try? p.run()
        engineProcess = p
    }

    func applicationWillTerminate(_ notification: Notification) {
        isQuitting = true
        engineProcess?.terminate()
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }

    func webView(_ webView: WKWebView, runJavaScriptAlertPanelWithMessage message: String, initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping () -> Void) {
        let alert = NSAlert()
        alert.messageText = "NALA-ComfyUI-RS"
        alert.informativeText = message
        alert.runModal()
        completionHandler()
    }

    func webView(_ webView: WKWebView, runJavaScriptConfirmPanelWithMessage message: String, initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping (Bool) -> Void) {
        let alert = NSAlert()
        alert.messageText = "NALA-ComfyUI-RS — Sicherheitsabfrage"
        alert.informativeText = message
        alert.addButton(withTitle: "AUSFÜHREN")
        alert.addButton(withTitle: "Abbrechen")
        completionHandler(alert.runModal() == .alertFirstButtonReturn)
    }
}

let app = NSApplication.shared
let delegate = AppDelegate()
app.delegate = delegate
app.setActivationPolicy(.regular)
app.activate(ignoringOtherApps: true)
app.run()
