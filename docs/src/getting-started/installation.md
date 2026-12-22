# Installation

JereIDE is available to macOS and Windows. Linux is not planned in the near future.

## macOS

**Requirements: macOS 12+, Intel or Apple Silicon**

To install on macOS, go to the [download page](https://jereide.github.io/releases). Scroll to the version you prefer(I recommend the latest, because JereIDE is highly unstable and can have fatal bugs in older versions) and select in the dropdown either macOS Apple Silicon or Intel.

> [!IMPORTANT]
> I did not pay for an Apple Developer subscription and the app is not notarized, meaning that macOS will block JereIDE if you try to open it. I am working on an installation script but for now, follow the steps below.  
> **macOS 12-macOS 14:**  
> Right click the downloaded app and select "Open". DO NOT DOUBLE CLICK. In the warning dialog, select a button like "Open Anyway" and you're done!  
> **macOS 15+:**  
> Sorry, but after the Gatekeeper trick got patched, you have to go through much more complicated steps. Double click the downloaded binary, click "OK" when it's blocked, and go to System Settings > Privacy & Security. Scroll down to see a message saying "JereIDE was blocked" and click "Open Anyway". In the dialog, click "Open".

> [!NOTE]
> Note that even though macOS 27 drops support for Intel entirely, JereIDE will continue to support Intel devices and older macOS versions for quite a while because I am using an old laptop.

## Windows

**Requirements: Windows 10+, AMD64 chip**

Just go to the [download page](https://jereide.github.io/releases). Scroll to the version you prefer and select in the dropdown "Windows Intel" or similar options in older versions.

> [!TIP]
> Windows 8 is technically supported but JereIDE would be near to unusable there. I don't want to put in time and effort trying to maintain compatibility with a completely obsolete operating system that I am not using.
