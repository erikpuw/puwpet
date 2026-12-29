# Security policy

## Supported versions

Fixes go into the [latest release](https://github.com/erikpuw/puwpet/releases/latest). Older versions are not patched, so please check that the problem still happens there.

## Reporting a vulnerability

Please do not open a public issue, discussion or pull request.

[Report it privately on GitHub](https://github.com/erikpuw/puwpet/security/advisories/new), or open the repository's Security tab and choose "Report a vulnerability". Only you and the maintainer can see the report.

Please include:

- the puwpet version and your Windows version
- the steps to reproduce the problem
- what an attacker could do with it

Remove any personal data from screenshots before you attach them.

## Areas of interest

- Global mouse input listener: puwpet listens to mouse buttons and scroll events and checks `GetLastInputInfo` without reading or storing typed keys or personal data
- System cursor replacement: swapping the normal arrow cursor with the dot cursor and restoring the user's original cursor on exit, fullscreen or crash
- The installer, the uninstaller and the Start with Windows registry entry

The missing code signature and the Windows SmartScreen warning are already known.
