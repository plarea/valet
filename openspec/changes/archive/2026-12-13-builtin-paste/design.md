# Design

## Context

Actions run in the driver while the launcher is still the key window, so a ⌘V
sent from the action would land in Valet's own search field.

## Decisions

### D1: Paste is an effect after Close

`ActionOutcome` gains `paste: bool`. When set, the session emits
`Effect::Close` followed by `Effect::Paste`. The app hides the panel (which
re-activates the previous app), waits 150 ms for the activation, then posts
⌘V. The CLI never produces the effect (D3).

### D2: Accessibility

`valet-platform::accessibility::trusted(prompt)` wraps
`AXIsProcessTrustedWithOptions` with `kAXTrustedCheckOptionPrompt`. The app
checks before posting; if not trusted it calls it with `prompt = true`, which
shows macOS's own dialog with an "Open System Settings" button. The text is
already on the clipboard.

### D3: Launcher only

`Provider::with_paste()` marks a provider as able to paste; the app uses it,
the CLI does not. Without it, paste actions fail before touching the
clipboard: "builtin:paste works only in the launcher".

### D4: Keystroke

`CGEventCreateKeyboardEvent` for virtual key 9 (`kVK_ANSI_V`) down and up,
flags `kCGEventFlagMaskCommand`, posted to `kCGHIDEventTap`.
