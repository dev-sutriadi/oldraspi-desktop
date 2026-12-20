# Hardware testing protocol

## Record the environment
Run on the target device:

~~~sh
date -Is
uname -a
cat /etc/alpine-release
cat /proc/cpuinfo
free -h
df -h
echo "DISPLAY=$DISPLAY"
xdpyinfo | grep -E 'dimensions:|depth of root window:|vendor string:'
~~~

Also record exact Pi model/RAM, power supply/storage if relevant, resolution/color depth, input devices, X server and window manager versions, and whether testing was performed as root. Remove credentials and tokens from shared logs.

## Test categories
1. Build test: intended target compiles.
2. Artifact inspection: ELF architecture, ABI, interpreter, dependencies.
3. Startup: executable starts on Raspberry Pi.
4. Functional: expected actions work.
5. Stability: repeated use does not crash, hang, or grow memory without bound.
6. Integration: application works with the desktop shell/session.

## GUI checklist
Test terminal launch and desktop-entry launch, window appearance, keyboard/mouse input, redraw/expose, move/focus/minimize/close, file operations, repeated launch/exit, and error handling.

## Performance
Use /usr/bin/time -v where available. For a running process:

~~~sh
ps -o pid,comm,rss,vsz,%cpu -p PID
~~~

Record idle and representative peak RSS. RSS is an observation, not a complete measure of system memory pressure.

## Result template
~~~text
Application/release:
Git tag and commit:
Test date:
Raspberry Pi model/RAM:
Alpine release:
Kernel:
X server/display mode:
Window manager:
Build status:
Startup status:
Functional result:
Stability duration/repetitions:
Idle RSS:
Peak observed RSS:
Known issues:
Tester notes:
~~~

Use “not tested” when no real-device test has occurred. A test on another Pi model is not a Raspberry Pi 1 test.