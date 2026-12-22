# Quickstart: Validate Shell Service Rust Migration

## Prerequisites

- Firefox source tree with `mach` bootstrap completed
- Rust toolchain (via `./mach bootstrap` or `rustup`)
- Target platform: Windows 10/11, macOS 11+, or Linux (GNOME 40+)
- Build configuration with `MOZ_RUST_SHELL_SERVICE=1` (default)

## Build the Rust Shell Service

```bash
# Configure with Rust shell service enabled (default)
./mach configure

# Build just the shell service component
./mach build browser/components/shell/rust/shell_service

# Or build full browser
./mach build
```

## Run Tests

### Rust Unit Tests
```bash
# Run Rust unit tests for shell service
cd browser/components/shell/rust/shell_service
cargo test

# Run with output
cargo test -- --nocapture
```

### C++ gtests (Exercise Rust Implementation)
```bash
# Run all shell service gtests
./mach gtest ShellService

# Run specific test suites
./mach gtest WindowsDefaultBrowserTests
./mach gtest ShellLinkTests
./mach gtest LimitedAccessFeatureTests
./mach gtest WindowsUIElementTests
```

### Browser Chrome Tests (Mochitest)
```bash
# Run shell service related mochitests
./mach mochitest browser/components/shell/test/

# Run default browser tests
./mach mochitest browser/components/shell/test/browser_default_browser.js
```

## Manual Verification

### Windows: Default Browser
1. Ensure Firefox is NOT default browser
2. Open Firefox → Settings → General → "Make Default"
3. Verify Windows Settings → Apps → Default Apps shows Firefox for HTTP/HTTPS
4. Click a link in another app (e.g., Outlook, Teams) → verify opens in Firefox

### Windows: Jump List
1. Pin Firefox to taskbar
2. Right-click taskbar icon
3. Verify Jump List shows: "New Window", "New Private Window", "Preferences"
4. Click items → verify correct window opens

### macOS: Default Browser
1. Ensure Firefox is NOT default browser
2. Open Firefox → Settings → General → "Make Default"
3. Verify System Settings → Desktop & Dock → Default web browser shows Firefox
4. Click a link in Mail/Notes → verify opens in Firefox

### macOS: Dock Menu
1. Right-click Firefox in Dock
2. Verify menu shows: "New Window", "New Private Window", "Preferences", "Quit"
3. Click items → verify correct action

### Linux/GNOME: Default Browser
1. Ensure Firefox is NOT default browser
2. Open Firefox → Settings → General → "Make Default"
3. Verify `xdg-settings get default-web-browser` returns `firefox.desktop`
4. Click a link in another app → verify opens in Firefox

### Linux/GNOME: Desktop Actions
1. Open Activities overview (Super key)
2. Right-click Firefox icon
3. Verify actions: "New Window", "New Private Window"
4. Click items → verify correct window opens

### Default Browser Unregistration (All Platforms)
1. Set Firefox as default browser (follow steps above)
2. In another browser (Chrome, Edge, Safari), set it as default
3. Verify Firefox is no longer reported as default:
   - Windows: Settings → Apps → Default Apps shows other browser
   - macOS: System Settings → Desktop & Dock shows other browser
   - Linux: `xdg-settings get default-web-browser` returns other browser
4. Verify Firefox handles this gracefully (no crashes, errors logged)

### OS Security Prompt Verification (All Platforms)
1. Attempt to set Firefox as default browser
2. Verify OS security prompt appears:
   - Windows: User Choice dialog (Windows 10 1809+/11)
   - macOS: NSWorkspace confirmation dialog (macOS 12+)
   - Linux: xdg-settings prompt (if applicable)
3. Click "Cancel" or "No" on the prompt
4. Verify Firefox returns NS_ERROR_FILE_ACCESS_DENIED gracefully
5. Click "Yes" or "Allow" on the prompt
6. Verify Firefox becomes default successfully

### Enterprise Policy Verification
1. Set enterprise policy `DisableSetDesktopBackground` or equivalent
2. Attempt to set Firefox as default browser
3. Verify Firefox returns NS_ERROR_FILE_ACCESS_DENIED
4. Verify telemetry records policy block

### Protocol Handler (All Platforms)
```bash
# Test HTTP/HTTPS
xdg-open https://example.com     # Linux
open https://example.com         # macOS
start https://example.com        # Windows

# Test custom protocol (if registered)
xdg-open firefoxurl://new-tab    # Linux
open firefoxurl://new-tab        # macOS
start firefoxurl://new-tab       # Windows
```
Expected: Firefox opens (or activates) and navigates to the URL.

## Verify Rust Implementation Is Active

### Check Telemetry
1. Open `about:telemetry` in Firefox
2. Search for `browser.shell_service.implementation`
3. Verify value is `"rust"`

### Check Build Configuration
```bash
# Verify Rust component is linked
./mach build browser/components/shell/rust/shell_service 2>&1 | grep -i "shell_service"

# Check component registration
strings objdir/dist/bin/components/shell_service.so | grep -i rust
```

### Code Coverage Verification
```bash
# Build with coverage
./mach build --enable-coverage

# Run tests
./mach gtest ShellService

# Generate coverage report
./mach coverage summary browser/components/shell/rust/shell_service
```

## Rollback Verification

### Disable Rust Implementation
```bash
# Configure with C++ fallback
./mach configure --disable-rust-shell-service
./mach build

# Verify telemetry shows "cpp"
# Run tests to ensure C++ implementation works
./mach gtest ShellService
```

### Emergency Rollback
If Rust implementation has critical issues:
1. Set `MOZ_RUST_SHELL_SERVICE=0` in `mozconfig`
2. Rebuild: `./mach build`
3. Deploy updated build

## Performance Validation

### Benchmark Default Browser Check
```bash
# Run performance test (requires custom script)
./mach python -c "
import time
from xpcom import components

svc = components.classes['@mozilla.org/shell/service;1'].getService()
svc.QueryInterface(components.interfaces.nsIShellService)

# Warm up
svc.isDefaultBrowser('http', False)

# Benchmark
start = time.perf_counter()
for _ in range(100):
    svc.isDefaultBrowser('http', False)
end = time.perf_counter()
print(f'Average: {(end-start)/100*1000:.2f}ms')
"
# Target: ≤ 50ms (cached)
```

### Benchmark Protocol Launch
```bash
# Measure launch overhead
time firefox -url "https://example.com"  # Cold start
time firefox -url "https://example.com"  # Warm start
# Target: ≤ 50ms overhead vs C++
```

## Troubleshooting

### Build Failures
| Error | Solution |
|-------|----------|
| `crate xpcom not found` | Run `./mach build` first to generate Cargo workspace |
| `windows crate version conflict` | Update `Cargo.toml` to match `shell_windows` version |
| `objc2 feature not found` | Ensure `objc2` version ≥ 0.6 with `foundation`, `app_kit` features |
| `zbus blocking feature missing` | Add `blocking` feature to `zbus` dependency |

### Test Failures
| Symptom | Investigation |
|---------|---------------|
| gtests fail on Rust build | Check component registration in `moz.build`, verify CID matches |
| Default browser not detected | Verify platform APIs accessible (COM/ObjC/DBus), check permissions |
| Jump List/Dock not updating | Verify main-thread dispatch via `moz_task`, check AppUserModelID |
| Protocol handler not working | Check registry/.desktop/Info.plist registration, verify command template |

### Debug Logging
```bash
# Enable shell service debug logging
MOZ_LOG=ShellService:5 ./mach run

# Or set in about:config
# MOZ_LOG = "ShellService:5"
```

## Expected Outcomes Checklist

- [ ] `./mach build browser/components/shell/rust/shell_service` succeeds
- [ ] `cargo test` in shell_service passes
- [ ] `./mach gtest ShellService` passes (100%)
- [ ] `./mach mochitest browser/components/shell/test/` passes
- [ ] Manual default browser check/registration works on target platform
- [ ] Jump List (Win) / Dock Menu (macOS) / Desktop Actions (Linux) functional
- [ ] Protocol handlers (http, https, firefoxurl) launch Firefox correctly
- [ ] Telemetry `browser.shell_service.implementation` = "rust"
- [ ] No performance regression > 10% on benchmarks
- [ ] Rollback via `--disable-rust-shell-service` works
- [ ] Zero critical/high security findings in code review

## Next Steps After Validation

1. **Security Review**: Submit for Mozilla security review
2. **Performance Testing**: Run on try server with `mach try perf`
3. **Cross-Platform CI**: Verify on Windows, macOS, Linux CI
4. **Documentation**: Update migration pattern docs for next component
5. **Cleanup**: Remove C++ implementation after verification period