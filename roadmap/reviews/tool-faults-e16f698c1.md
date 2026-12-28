7103d2563^..e16f698c1 — the four acceptance conditions hold by inspection, subject to the existing reload-grace exception below.

- Findings: none.
- Cases accepted: the launcher explicitly accepts closing a reloaded window whose new script does not start within two seconds, with relaunching as recovery. Consequently, failed `ask.js` on reload can close the browser before the five-second fallback appears; the new browser test uses `--no-window`.
- Execution, gate status, test results and hosted CI behavior: not verified, as requested; review was limited to committed source, tests, configuration and affected callers.
- Nitpicks: none.
- Prompt improvement: clarify whether the script-load acceptance retains the existing reload-grace exception.
