# Window management

## Responsibility boundary
The X server handles display/input protocol resources. The window manager handles top-level window placement, focus, stacking, and state. The desktop shell provides launcher and task-oriented UI.

## Initial strategy
Use the window manager currently installed and verified on the Raspberry Pi. Record its name, version, configuration path, and startup method in test notes.

IceWM is a candidate, not an assumed dependency. Evaluate memory, startup behavior, usability, and compatibility before selecting it.

## Required behavior
Reliable focus/stacking, move/resize/minimize/maximize/close, keyboard shortcuts, usable behavior at target resolution, and low idle resource use.

## Custom window manager
Out of scope for the first preview. Reconsider only if an existing manager has a documented limitation and a prototype demonstrates a measurable benefit.