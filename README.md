[![Discord](https://img.shields.io/badge/Discord-Join-7289da?logo=Discord&style=flat)](https://discord.gg/fFmB6MpkQh)
[![GitHub tag (latest SemVer pre-release)](https://img.shields.io/github/v/tag/AboveConstraints/above-go-xlr?label=Latest)](https://github.com/AboveConstraints/above-go-xlr/releases/latest)
![GitHub Workflow Status (with event)](https://img.shields.io/github/actions/workflow/status/goxlr-on-linux/goxlr-utility/build.yml)

## Above GoXLR

An unofficial tool to configure and control a TC-Helicon GoXLR or GoXLR Mini, built on the
[GoXLR Utility](https://github.com/GoXLR-on-Linux/goxlr-utility) with a redesigned UI and new features, and
**fully AI-native through MCP**: tell your AI assistant what you want your mic or your lights to do, and it does it.

## AI-native through MCP

Above GoXLR ships its own [Model Context Protocol](https://modelcontextprotocol.io) server, `goxlr-mcp`. Connect it
to Claude (Desktop or Code) or any other MCP client and your assistant can see and change your GoXLR live:

* **Mic tuning** in plain words: *"I sound thin, warm my voice up"*, *"the gate cuts my first word"*,
  *"my keyboard is too loud on stream"*. It reads your gate, compressor, EQ, de-esser and gain, and adjusts them.
* **Presets**: Podcast, Broadcast and Noisy Room, applied in one step.
* **Lighting**: *"make everything match my overlay, #7C3AED"*, global, accent or per fader.
* **Volumes, fader mutes and profiles**: load, switch, apply colours from another profile, save.

Setup takes one line, see [AI assistants (MCP)](#ai-assistants-mcp) below.

## What's new in Above GoXLR

* **Quick mic view**: five plain-language sliders (background noise, warmth, clarity, evenness, "S" sounds) on top
  of the full controls, plus a *Custom* card that keeps your own tuning
* **Mic profiles out of the box**: *Default* (natural podcast tuning) and *Shure MV7*
* **Autosave**: changes are saved a couple of seconds after you make them, with a save status chip
* **Soundboard**: 15 built-in sounds, drag-and-drop your own, and per-pad name, icon, colour, volume, order and hide
* **Button actions**: second fader layer, soundboard mode and custom actions for the device's buttons
* **Lighting Studio**: click the device to pick parts, global and per-part colours, reactive lighting
* **Mixer**: channel strips with fader badges and a mute on every input, in an order that doesn't jump when you
  switch fader layers
* **Quick shortcuts**: switch mic profile or apply the colours of another profile from any tab
* **A new look**: the accent colour follows your device's lighting, themed controls throughout, English and Italian
* **Starts with Windows** by default, so your GoXLR is set up as soon as you log in (turn it off in Settings)

## Features

* Full control over the GoXLR and GoXLR Mini (Similar to the official App)
* Compatibility with profiles created by the official application
* An accessible UI designed to work well with Assistive Technologies
* Remote Access. Control your GoXLR from another computer on your network
* A Sample 'Pre-Buffer'. Record audio from before you press the button
* Exit Actions, including saving profiles and loading other profiles / lighting
* Multiple Device Support. Run more than one GoXLR on one PC
* A CLI and API for basic or advanced scripting and automation
* Streamdeck Integration (
  through [The StreamDeck Repository](https://github.com/FrostyCoolSlug/goxlr-utility-streamdeck))

## Downloads

Downloads are available on the [Releases Page](https://github.com/AboveConstraints/above-go-xlr/releases/latest) under
the
'Assets' header, we currently provide the following files:

* `goxlr-utility-<version>.exe`, the Windows installer (x64)<sup>1</sup>
* `goxlr-utility-<version>-arm64.exe`, the Windows installer for ARM devices<sup>1</sup>

Above GoXLR is built and released for Windows only. The app checks this repository's releases for updates.

<sup>1</sup> Windows requires the official device drivers provided by TC-Helicon. If you have the official app
installed you don't need to do anything, otherwise download the latest drivers from 
[here](https://utility.frostycoolslug.com/update-site/drivers/TC-Helicon_GoXLR_Driver_5.57.zip).


## Integrations

* [twitchat](https://twitchat.fr/) - Activate and change GoXLR settings based on twitch bits / donations (Thanks Durss!)
* [MacroGraph](https://www.macrograph.app/) - A visual programmer for Streamers. (Thanks JDUDE!)
* [OBS Fader Sync](https://github.com/parzival-space/obs-goxlr-fader-sync-plugin) - An OBS plugin to sync pre-mix
  volumes to fader volumes (Thanks parzival!)
* [Home Assistant](https://github.com/timmo001/homeassistant-integration-goxlr-utility) - A plugin that lets you tie the
  GoXLR into your home automation (Thanks timmmo!)

### AI assistants (MCP)

Above GoXLR ships `goxlr-mcp`, a [Model Context Protocol](https://modelcontextprotocol.io) server, so an AI assistant
(Claude Desktop, Claude Code or any other MCP client) can read your GoXLR and tweak it for you: mic tuning (gate,
compressor, EQ, de-esser, gain), presets, colours, volumes, fader mutes and profiles. Ask things like *"my voice
sounds thin, warm it up a bit"* or *"make the faders match my overlay, #7C3AED"*.

It talks to the running daemon, so the daemon must be running. Add it to your client's MCP config:

```json
{
  "mcpServers": {
    "goxlr": {
      "command": "C:\\Program Files\\GoXLR Utility\\goxlr-mcp.exe"
    }
  }
}
```

On Linux and macOS use `goxlr-mcp` (or the full path to it). With Claude Code:
`claude mcp add goxlr -- goxlr-mcp`. Options: `--device <serial>` to pick a GoXLR when several are connected, and
`--http <url>` to reach a daemon over HTTP instead of the local socket.

## Getting Started

Once installed, you can launch the Utility using the `GoXLR Utility` item in your Applications Menu, this will launch
the utility and configuration UI. The UI will then be accessible via the system tray icon, or (if you don't have a tray)
by re-running the `GoXLR Utility` menu item.

If you're running on Linux, a first configuration step should be to enable `Autostart on Login` via System -> Settings.
Windows users will get the choice during installation. If you change your mind, you can change the setting.

If you want to import your profiles from the official app, simply click on the folder icon in the top right of the
relevant profiles pane (either Main or Mic) which will open the directory in your file browser. Copy the profile across
from the Official App's directory (normally `Documents/GoXLR`) and they'll appear in the util ready to load, simply
double click them.

If you're setting up from scratch, the best place to start is configuring your microphone. Head over to the `Mic` tab
and hit `Mic Setup` to configure your microphone type and gain. It may be easier to configure if you first set your
Gate Amount to 0, then reconfigure it once your mic is working. Once done, go explore the UI!

## The UI

The Utility's UI is web based and served directly from the utility to your web browser of choice (if configured, it
can also be served to a web browser on another computer). The Utility also provides an 'Application' which wraps the
web UI into a dedicated app. If you're using the Utility on Windows this option is presented to you during install.
The UI design was modelled around the official application in an attempt to provide a familiar interface for those
moving from Windows to other platforms, rather than forcing people to learn a new configuration paradigm.

![image](https://github.com/GoXLR-on-Linux/goxlr-utility/assets/574943/8f14bd2c-e67a-42e5-bd9f-b3cb367e171d)

If you're running on Linux, the 'Application' isn't provided as part of the base utility installation. If you'd
prefer to use it, check out the [GoXLR UI Repository](https://github.com/frostyCoolSlug/goxlr-utility-ui/), which
provides various builds for distributions. Once installed, you should be able to go to System -> Utility Settings
and change the UI Handler there.

## Building

Build instructions and other useful information can be found on the
project's [wiki](https://github.com/GoXLR-on-Linux/goxlr-utility/wiki/Compilation-Guide).
While it's a little sparse at the moment, over time it should grow, and requests / feedback are always welcome!

## Disclaimer

This project is also not supported by, or affiliated in any way with, TC-Helicon. For the official GoXLR software,
please refer to their website.

In addition, this project accepts no responsibility or liability for use of this software, or any problems which may
occur from its use. Please read the [LICENSE](https://github.com/GoXLR-on-Linux/goxlr-utility/blob/main/LICENSE) for
more information.
