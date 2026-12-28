---
type: index
tags: ["twindesk", "features", "inventory", "parity"]
---

# Feature Inventory

Complete inventory of the **46 canonical page registrations** found in the Windows renderer. Static extraction also captured **3319 unique UI strings**, **4503 English translation keys**, and **18 languages**.

> [!important] Scope of the inventory
> Pages are only the visible surface. Each page note lists every label, setting, button and IPC call found in its module; the feature notes cover behaviour that spans several modules (protocol, crypto, Android/iOS bridges, plugins, etc.).

## Page inventory and native status

| # | Page | ID | Group | What it does | UI strings | Native v0.1 |
|---:|---|---|---|---|---:|---|
| 1 | [[02 UI/Pages/connection - Connection\|Connection]] | `connection` | Start | Connection page (was Overview): this PC's address and Connect by address, pairing a phone with a | 86 | `partial` |
| 2 | [[02 UI/Pages/explore - Explore\|Explore]] | `explore` | Start | Explore (Mac, Windows, Linux; one-to-one and Multi-device): what TwinDesk does with each kind of device, | 10 | `working` |
| 3 | [[02 UI/Pages/home - Home\|Home]] | `home` | Start | Pick a device nearby, or pair a new one. | 64 | `partial` |
| 4 | [[02 UI/Pages/mount - Mount\|Mount]] | `mount` | Devices | The phone’s storage as a drive in Explorer, through ADB: the cable (USB debugging) or wireless debugging. | 16 | `planned` |
| 5 | [[02 UI/Pages/phone - Phone\|Phone]] | `phone` | Devices | Phone page (opened from the phone tile above Overview): the connected phone, its screen in a | 89 | `partial` |
| 6 | [[02 UI/Pages/ancs-home - Home\|Home]] | `ancs-home` | Devices | The iPhone's Home while only its Bluetooth is used (ANCS mode, Windows and Linux): its battery, how it's | 25 | `planned` |
| 7 | [[02 UI/Pages/ios-papps - Apps\|Apps]] | `ios-papps` | Devices | Open this computer’s apps on the iPhone or iPad. | 22 | `planned` |
| 8 | [[02 UI/Pages/calls - Calls\|Calls]] | `calls` | Devices | Answer and make your phone’s calls here. | 162 | `planned` |
| 9 | [[02 UI/Pages/ios-calls - Calls\|Calls]] | `ios-calls` | Devices | Answer and make your iPhone’s calls here, over Bluetooth. | 162 | `planned` |
| 10 | [[02 UI/Pages/deck - Deck\|Deck]] | `deck` | Devices | Tiles on your phone that run shortcuts, media, sound, windows and more on this computer. | 233 | `planned` |
| 11 | [[02 UI/Pages/android-overview - Overview\|Overview]] | `android-overview` | Devices | Overview of an Android phone (Mac, PC and Linux), in Overview's place while one is connected; its | 48 | `planned` |
| 12 | [[02 UI/Pages/ios-overview - Overview\|Overview]] | `ios-overview` | Devices | Overview of an iPhone or iPad (Mac, PC and Linux), in Overview's place while one is connected; | 20 | `planned` |
| 13 | [[02 UI/Pages/overview - Overview\|Overview]] | `overview` | Devices | Overview of another computer (Mac, PC and Linux), shown once one is connected; its tile at the | 26 | `planned` |
| 14 | [[02 UI/Pages/tv-overview - Overview\|Overview]] | `tv-overview` | Devices | Overview of a TwinDesk TV (android-tv/), Mac, PC and Linux, in Overview's place while one is connected. | 12 | `planned` |
| 15 | [[02 UI/Pages/drop - Drop\|Drop]] | `drop` | Devices | One conversation with all your devices: messages, links, pictures and files. | 33 | `partial` |
| 16 | [[02 UI/Pages/ios-mirror - Mirroring\|Mirroring]] | `ios-mirror` | Devices | Its screen in a window here, shared from the iPhone or iPad itself. | 21 | `planned` |
| 17 | [[02 UI/Pages/media - Photos\|Photos]] | `media` | Devices | See your phone’s photos and videos and copy them here. | 61 | `planned` |
| 18 | [[02 UI/Pages/messages - Messages\|Messages]] | `messages` | Devices | Read and send your phone’s texts here. | 73 | `planned` |
| 19 | [[02 UI/Pages/ios-messages - Messages\|Messages]] | `ios-messages` | Devices | Read the messages your iPhone gets here, and answer texts, over Bluetooth. | 73 | `planned` |
| 20 | [[02 UI/Pages/mirror - Mirroring\|Mirroring]] | `mirror` | Devices | The phone’s screen in a window, with touch, mouse and keyboard. | 93 | `planned` |
| 21 | [[02 UI/Pages/papps - Apps\|Apps]] | `papps` | Devices | Open any phone app in its own window. | 93 | `planned` |
| 22 | [[02 UI/Pages/pfiles - Phone Files\|Phone Files]] | `pfiles` | Devices | Browse the phone’s storage and copy files both ways. No wireless debugging needed. | 51 | `planned` |
| 23 | [[02 UI/Pages/remote - Remote\|Remote]] | `remote` | Devices | Use the phone as this computer’s touchpad, keyboard or gamepad. | 24 | `planned` |
| 24 | [[02 UI/Pages/rezume - ReZume\|ReZume]] | `rezume` | Devices | Pick up where you left off on your other device. | 75 | `partial` |
| 25 | [[02 UI/Pages/apps - Apps\|Apps]] | `apps` | Screen & Input | Use apps from the other computer in their own windows. | 42 | `planned` |
| 26 | [[02 UI/Pages/cursor - Mouse\|Mouse]] | `cursor` | Screen & Input | Move the pointer off the edge of the screen to go to the other computer. | 59 | `planned` |
| 27 | [[02 UI/Pages/keyboard - Keyboard\|Keyboard]] | `keyboard` | Screen & Input | Type on whichever computer the pointer is on. | 19 | `planned` |
| 28 | [[02 UI/Pages/mac-pc - Receive screen\|Receive screen]] | `mac-pc` | Screen & Input | See the other computer’s screen in a window here. | 32 | `partial` |
| 29 | [[02 UI/Pages/pc-mac - Share screen\|Share screen]] | `pc-mac` | Screen & Input | See {me} in a window on the other computer. | 64 | `partial` |
| 30 | [[02 UI/Pages/camera - Camera & Controller\|Camera & Controller]] | `camera` | Screen & Input | The other device’s camera here, and as a camera other apps can pick. A controller shared between computers. | 81 | `planned` |
| 31 | [[02 UI/Pages/audio - Audio\|Audio]] | `audio` | Share | Hear one computer on the other. | 11 | `planned` |
| 32 | [[02 UI/Pages/clipboard - Clipboard\|Clipboard]] | `clipboard` | Share | Copy on one computer, paste on the other. | 51 | `partial` |
| 33 | [[02 UI/Pages/files - File Sharing\|File Sharing]] | `files` | Share | Send files and folders between your devices, or share a folder. | 75 | `partial` |
| 34 | [[02 UI/Pages/notifications - Notifications\|Notifications]] | `notifications` | Share | See one computer’s notifications on the other. | 29 | `partial` |
| 35 | [[02 UI/Pages/terminal - Terminal\|Terminal]] | `terminal` | Share | Open a terminal on the other computer. | 26 | `partial` |
| 36 | [[02 UI/Pages/activity - Activity\|Activity]] | `activity` | Share | Clipboard, notifications, files and calls, newest first. | 15 | `planned` |
| 37 | [[02 UI/Pages/multi - Multi-device\|Multi-device]] | `multi` | Multi-device | Several computers and phones connected at once | 9 | `partial` |
| 38 | [[02 UI/Pages/meshmgr - Mesh manager\|Mesh manager]] | `meshmgr` | Multi-device | The computers that accepted this one as their manager | 78 | `planned` |
| 39 | [[02 UI/Pages/web - TwinDesk Web\|TwinDesk Web]] | `web` | Multi-device | Use an iPhone, iPad or any device with a web browser with this computer: no app to install. Pair it once with the QR code. | 271 | `partial` |
| 40 | [[02 UI/Pages/airplay - AirPlay & SMB\|AirPlay & SMB]] | `airplay` | Multi-device | This computer’s shared folder in the Files app on an iPhone or iPad, and AirPlay. | 271 | `planned` |
| 41 | [[02 UI/Pages/about - About\|About]] | `about` | System | About tab (same cards on all three apps): the app icon and version, update checks, the | 51 | `working` |
| 42 | [[02 UI/Pages/general - General\|General]] | `general` | System | General tab, in sections: Startup (start with Windows, received files), Appearance (the switching | 141 | `partial` |
| 43 | [[02 UI/Pages/debug - Debug\|Debug]] | `debug` | System | Status, logs, screenshots and diagnostics of any device | 74 | `partial` |
| 44 | [[02 UI/Pages/fullkvm - Login & UAC\|Login & UAC]] | `fullkvm` | System | The mouse and keyboard on the lock screen, admin prompts and the login screen. | 94 | `planned` |
| 45 | [[02 UI/Pages/biounlock - Phone unlock\|Phone unlock]] | `biounlock` | System | Unlock and sign in to this computer with the phone’s fingerprint or Face ID. | 94 | `planned` |
| 46 | [[02 UI/Pages/iossign - TwinDesk iPhone\|TwinDesk iPhone]] | `iossign` | System | Install TwinDesk on an iPhone or iPad from {computer} and keep it from expiring, signed with your own Apple ID. | 160 | `planned` |

## Native coverage at a glance

- **Working native equivalents:** 2 / 46
- **Partial native equivalents:** 15 / 46
- **Planned (catalogued, not yet ported):** 29 / 46

> [!warning] Honest parity statement
> The native app is a working low-RAM core, **not a complete 1:1 replacement** for TwinDesk 3.6.3. Everything is catalogued, but phone bridges, remote screen/input transport, audio, camera, Mesh, plugins and OS integrations still need to be ported. See [[04 Migration/Parity Matrix]].
