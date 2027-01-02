# gbmfx

> *Game boy multi-effects*

gbmfx is a multi-effects pedal with the form factor of a gameboy micro (with a few modifications).

![pcb](hardware/pcb.jpg)

It has the following features:
- STM32H745XI microcontroller (480MHz M7 for DSP stuff, 240MHz M4 for UI stuff)
- TAC5111 Audio codec supporting Mono input and Stereo output
- 320x240 LCD screen
- 3DS circle pad, A/B/X/Y/Start/Select, L/R triggers
- USB-C for battery charging, firmware updates, and USB audio interface
- IMU for tilt effects