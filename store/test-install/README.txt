Pipnotch - TEST copy of the Microsoft Store package
=================================================
This is the same package that goes to the Store, signed with a test certificate made by
GitHub Actions (only for trying it on your own PC before the Store has it).

Install
1. Uninstall the normal Pipnotch or Notchy first (Settings > Apps > Installed apps), so the two
   don't fight over the same ports.
2. Unzip this folder. Double-click Install.cmd. Click "Yes" when Windows asks for admin.
3. Open "Pipnotch - Dynamic Notch" from the Start menu.

Remove
- Settings > Apps > "Pipnotch - Dynamic Notch" > Uninstall.
- Before uninstalling, Pipnotch Settings > Agents: turn the AI agent switches off
  (the Store has no uninstall step that cleans the agents' config files; leftovers are
  harmless, see HANDOFF "MSIX").
- Optional: remove the test certificate: run certlm.msc > Trusted People > Certificates >
  the one issued to CN=EE4006E5-... > Delete.
