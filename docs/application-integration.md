# Application integration contract

## Desktop entry
Graphical applications should install a standard desktop entry under /usr/share/applications where practical.

Example:

~~~ini
[Desktop Entry]
Type=Application
Name=Example Application
Comment=Short description
Exec=example-app
Icon=example-app
Terminal=false
Categories=Utility;
~~~

Use real executable names and installed icon paths; do not copy the example blindly.

## Executable behavior
- Stable executable name.
- Support --help and --version where appropriate.
- Non-zero exit status for startup/configuration failures.
- Actionable diagnostics on stderr.
- No root requirement for normal use.
- Do not assume current working directory.
- Handle paths with spaces and non-ASCII characters.
- Pass child-process arguments as an argument vector, not a constructed shell string.

## File opening
Document argument format and ensure desktop entry passes file paths safely. Add MIME associations only after implemented and tested.

## Metadata and dependencies
Use the shared DejaVu fonts described in DESIGN.md, declare `font-dejavu` as a runtime dependency, and do not bundle fonts.

Prefer small application-specific icons. Document dynamic libraries, environment variables, fonts, and external utilities.

## Integration test
An application is integrated only after it is discovered from metadata, launched by the shell, displayed under the selected WM, and closed without destabilizing the session.