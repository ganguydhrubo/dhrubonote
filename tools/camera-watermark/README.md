# DhruboNote Camera

A camera named **DhruboNote Camera** that shows the person's usual camera, with an
"{dhrubonote} is taking notes" badge while DhruboNote records a meeting, so others in the call see that
DhruboNote is taking notes. It is opt-in, off by default, macOS only, and exists only in direct
distribution builds packaged with it. The App Store build never includes it. Ported from Char's
camera watermark; see [PROVENANCE.md](PROVENANCE.md).

Every identity is DhruboNote's own, so it installs and runs beside Char Camera: helper
`com.dhrubo.dhrubonote.camera`, extension `com.dhrubo.dhrubonote.camera.extension`, App Group `<TEAM>.com.dhrubo.dhrubonote.camera`,
login agent `com.dhrubo.dhrubonote.camera.agent`, state folder
`~/Library/Application Support/com.dhrubo.dhrubonote.camera`, and its own device and stream UUIDs. The helper
never wraps a virtual camera, so the two watermark cameras can't feed each other.

## How it works

- `WatermarkExtension`: a CoreMediaIO Camera Extension that macOS runs as its own user. It publishes
  one device with a **source** stream that meeting apps read and a **sink** stream the helper writes.
  Each sink frame goes out as it arrives; while none has arrived for 0.5 s, it sends an idle frame
  (dark, the DhruboNote wordmark, "Open DhruboNote to use this camera") at 30 fps. Only
  `DhruboNote Camera.app`, signed by the same team as the extension, may write, one process at a time
  (`SinkGate`). An extension without a team signature (an ad-hoc dev build) admits nobody. It
  publishes the signing IDs of the apps streaming from it as the custom property
  `4cc_cnsm_glob_0000`, read from the kernel with `csops` (`SignedClient`).
- `WatermarkHelper` (`dhrubonote-camera`, inside `DhruboNote Camera.app`):
  - `agent`: the login agent (`Contents/Library/LaunchAgents/com.dhrubo.dhrubonote.camera.agent.plist`, KeepAlive)
    that `serve` registers with `SMAppService`. Twice a second it reads `state.json` (camera on,
    recording plus DhruboNote's pid, style, background, `background_id`, `camera_request`) and who uses
    the camera. Whenever an app does and the camera is on, it opens the real camera (the one macOS
    prefers, else the built-in one; never a virtual camera), scales to 1280x720, puts the background
    behind the person, draws the badge while DhruboNote records and is alive, and enqueues to the sink.
    When the last app leaves, it lets the camera go. It writes `status.json` on change and at least
    every 2 s.
  - `serve`: DhruboNote runs it briefly and talks JSON lines on stdin/stdout (`activate`,
    `deactivate`, `enable_agent`, `disable_agent`, `check`; events `ready`, `extension`, `agent`,
    `camera`, `error`). It never opens the camera. It exits when stdin closes.
  - `render`: one frame through the live compositor without the extension, over `--input` or a grey
    frame. `render --camera` reads the real camera for timing; it is a developer tool only.
- `WatermarkKit`: the badge styles (`WatermarkStyle`, `WatermarkLayout`, `Watermark`), the idle frame,
  the compositor, backgrounds, the DhruboNote wordmark, `FeedState`, the protocol and the agent files.

## Output receipts

An app's own blur or background cuts out everything but the person, the badge included, so DhruboNote
Camera can hide the room itself. DhruboNote turns a meeting app's effect off only on a receipt that
frames hiding the room for the exact current request went out (`ProtectedOutput`):

1. Each `setBackground` gets a new `background_id` in `state.json`.
2. Each frame the helper enqueues gets a sequence number (`kCMIOSampleBufferAttachmentKey_SequenceNumber`)
   and the `background_id` it was drawn for.
3. The extension reports a frame's number only after sending it to meeting apps
   (`notifyScheduledOutputChanged`), and advertises that with `4cc_orcp_glob_0000 = "sent"`.
4. The agent writes `protected_background_id` only while the latest frame out, within 1 s, hid the
   room for the current request.
5. DhruboNote accepts that only from a status written after it began waiting, for the request it last
   wrote, then re-checks intent before touching the meeting app.

Frames a meeting app already buffered are beyond what DhruboNote can see.

## Backgrounds

`background` is one JSON value, `{"kind","image","custom"}`: `none` (default), `blur`, or `image`
with `studio`, `dusk` or `daylight` (drawn from code in `BackgroundScene`, nothing licensed) or
`custom` (a JPEG/PNG data URL). A bad value draws Studio, never the room the person asked to hide.
`PersonSegmenter` uses Vision's person segmentation at `balanced` every other frame, smoothed between
frames. Char measured this at 7.5-13.7 ms a frame (p95 14-22 ms) and 16-17% of one core at 1280x720
on an M5 Max. DhruboNote has not re-measured it.

## Build and check

```sh
swift test --package-path tools/camera-watermark
node tools/camera-watermark/scripts/bundle.mjs            # ad-hoc dev bundle in bundle.noindex/
tools/camera-watermark/.build/release/dhrubonote-camera render --output /tmp/frame.png \
  [--input photo.jpg] [--background '{"kind":"blur"}'] [--tile 640x360] [--time 1.2] [--idle]
```

## Signing and activation requirements

macOS activates the extension only when all of these hold. None of them are in this repository:

1. The helper has `com.apple.developer.system-extension.install`, granted only by a provisioning
   profile for App ID `com.dhrubo.dhrubonote.camera` (System Extension capability). Pass `--app-profile`.
   Without it, activation fails with `missing_entitlement`.
2. The extension's profile for `com.dhrubo.dhrubonote.camera.extension` covers App Group
   `<TEAM>.com.dhrubo.dhrubonote.camera`. Pass `--extension-profile` and `--team-id`.
3. Both profiles name the Developer ID Application certificate passed as `--identity`.
4. The containing app sits under `/Applications`, at any depth:
   `DhruboNote.app/Contents/Helpers/DhruboNote Camera.app`. Elsewhere sysextd answers `not_in_applications`.
5. The extension is notarized. Notarizing DhruboNote.app covers the nested copy.
6. Packaging passes DhruboNote's version as `--version short/build`, because sysextd replaces a
   registered extension only when the version changes.

The person then allows it in System Settings → General → Login Items & Extensions → Camera
Extensions, and grants DhruboNote Camera camera access. Visible remote video still needs live
acceptance in each meeting app.
