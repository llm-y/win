# Code signing policy

**Status:** Winy releases are **not code-signed**, so Windows SmartScreen may warn about them. Updates are checked against a manifest signed with this repository's own key (`update-key.pub`).

## Privacy

Winy has no telemetry, analytics or accounts. It connects to the network only as follows:

| When | Where | What for |
|---|---|---|
| The installer window opens, or you check for updates | GitHub (this repository's releases) | to see whether a newer version exists |
| Every hour, once a component is installed | GitHub (this repository's releases) | automatic updates. Turn off with `Winy.exe autoupdate off` |
| Windows reports that there is no internet, while the Winy bar runs | TCP connection to `1.1.1.1` or `8.8.8.8`, port 443, no data sent | to check the network icon against reality |
| You open the mod store or install a mod | GitHub (`raw.githubusercontent.com`) | the mod list and mod files |
| You use the app store | GitHub for the app list and block list; the download address given in the app's manifest | to show and install community apps |
| A mod that you installed asks for data | only the hosts named in the mod's `net:` permission | whatever the mod does |
| You set an upload address for screenshots | that address only | to upload your screenshot. Nothing is sent without it |
| The Winy Drop window is open | devices on your local network only (multicast `224.0.0.167` and port 53317) | they see this PC's name and can offer files. Files travel encrypted, straight between the two devices, after you accept. Nothing listens once the window is closed |
| You turn on the weekly `winget upgrade` | the sources configured in winget | to update your apps |

As with any web request, the servers above see your IP address. Their own privacy policies apply, for example [GitHub's](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

Community `.txt` mods run arbitrary commands and can use the network in any way. Read a mod before you install it.

## System changes and removal

What each component changes in Windows is listed in the [DEV.md](DEV.md#components). Components can be removed in the installer or with `Winy.exe uninstall <name>`. The exception is **purge**, which removes bundled Windows apps and cannot be undone.
