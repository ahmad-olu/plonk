# Plonk

> **Your Recovery Companion** - An open-source, cross-platform content blocker designed to support addiction recovery through accountability, habit building, and system-level protection.

<!--[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Built with Tauri](https://img.shields.io/badge/Built%20with-Tauri-ffc131?logo=tauri)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![React](https://img.shields.io/badge/React-61DAFB?logo=react&logoColor=black)](https://reactjs.org/)-->

---

## What is Plonk?

Plonk is a **system-level content blocker** that goes beyond simple website blocking. It's designed specifically for people in recovery from pornography, gambling, gaming, or social media addiction. Unlike browser extensions that are easy to bypass, Plonk operates at the system level to provide robust protection while supporting your recovery journey with:

- **System-level blocking** (hosts file, DNS, VPN on mobile)
- **Streak tracking** to visualize your progress
- **Accountability partners** who receive alerts when you need support
- **Urge logging** to understand your triggers and patterns
- **Habit replacement** to build positive behaviors
- **Cross-platform** support (Windows, macOS, Linux, Android, iOS) Note: support Linux for now 

**Why Plonk exists:** Addiction thrives in secrecy. Plonk brings accountability, friction, and support to your recovery journey—because you deserve freedom.

---

## Features

### **Robust Blocking**
- **Desktop**: Hosts file + DNS server blocking (harder to bypass than browser extensions)
- **Android**: VPN-based filtering (system-wide protection)
- **iOS**: Network Extension content filtering
- **Category blocking**: Pre-configured blocklists for adult content, gambling, gaming, social media
- **Custom domains**: Add any site you want to block

### **Progress Tracking**
- **Streak counter**: See your clean days pile up
- **Calendar heatmap**: Visual representation of your progress
- **90-day milestones**: Track meaningful recovery goals
- **Statistics dashboard**: Understand your patterns

### **Accountability System**
- **Partner notifications**: Trusted friends receive alerts when you try to access blocked content
- **30-second delay**: Require confirmation before disabling blocks (with partner notification)
- **Attempt logging**: Full history of blocked attempts for transparency

###  **Urge Management**
- **Quick urge logging**: Record intensity, triggers, and coping actions
- **Pattern recognition**: See what triggers you most
- **Coping strategies**: Track what works for you
- **Real-time support**: One-tap access to accountability partners

###  **Habit Building**
- **Replacement habits**: Build positive behaviors to replace old patterns
- **Habit streaks**: Track consistency in new behaviors
- **Suggested activities**: When urges hit, see alternatives

###  **Tamper Protection**
- **File monitoring**: Detects manual edits to hosts file
- **Auto-restart**: Service survives reboots
- **Partner-gated disable**: Can't turn off without accountability partner notification

<!-----

##  Screenshots

### Desktop
![Dashboard](docs/screenshots/dashboard-desktop.png)
*Track your progress with visual streak counters and weekly heatmaps*

![Blocking Settings](docs/screenshots/blocking-desktop.png)
*Simple interface to add sites and manage blocklists*

### Mobile
![Mobile Dashboard](docs/screenshots/dashboard-mobile.png)
*Touch-optimized interface with bottom navigation*

![Urge Logging](docs/screenshots/urge-log-mobile.png)
*Quick access to log urges when they strike*-->

---

## Quick Start

### Desktop Installation

<!--#### Windows
```bash
# Download the installer
# plonk-installer-windows.exe

# Run as Administrator (required for system-level blocking)
```

#### macOS
```bash
# Download the .dmg
# plonk-installer-macos.dmg

# Install and grant admin permissions when prompted
```-->

#### Linux
```bash
# Debian/Ubuntu
sudo dpkg -i plonk-installer-linux.deb

# Or use AppImage
chmod +x plonk-linux.AppImage
./plonk-linux.AppImage
```

<!--### Mobile Installation

#### Android
```bash
# Install from APK (not yet on Play Store)
adb install plonk-android.apk

# Grant VPN permission when prompted
```

#### iOS
```bash
# TestFlight link (App Store review pending)
# https://testflight.apple.com/...

# Enable Network Extension in Settings after install
Settings → General → VPN & Network → Plonk → Enable
```-->

---

##  Building from Source

### Prerequisites
- **Node.js** 18+ and npm/pnpm
- **Rust** 1.75+ (install via [rustup](https://rustup.rs/))
- **Tauri CLI**: `cargo install tauri-cli`

### Desktop Build

```bash
# Clone the repository
git clone https://github.com/yourusername/plonk.git
cd plonk

# Install frontend dependencies
npm install

# Development mode
npm run tauri dev

# Production build
npm run tauri build
```

Built apps will be in `src-tauri/target/release/bundle/`
<!--
### Android Build

```bash
# Install Android Studio and Android SDK
# Set ANDROID_HOME and JAVA_HOME environment variables

# Initialize Android project
cd src-tauri
cargo tauri android init

# Development build
cargo tauri android dev

# Production build
cargo tauri android build --release
```

APK will be in `src-tauri/gen/android/app/build/outputs/apk/release/`

### iOS Build (requires macOS)

```bash
# Install Xcode from App Store

# Initialize iOS project
cd src-tauri
cargo tauri ios init

# Development build
cargo tauri ios dev

# For production, open in Xcode for signing
cargo tauri ios build
open src-tauri/gen/apple/plonk.xcodeproj
```-->

---

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│              Frontend (Solid+ TypeScript)               │
│           • Dashboard  • Settings  • Urge Log            │
└─────────────────────────────────────────────────────────┘
                          │ Tauri IPC
┌─────────────────────────────────────────────────────────┐
│                 Rust Backend (Core Logic)                │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │   Database   │  │   Blocking   │  │Accountability│  │
│  │   (SQLite)   │  │    Engine    │  │    System    │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
└─────────────────────────────────────────────────────────┘
         │                                        │
    ┌────┴────────┐                      ┌───────┴────────┐
    │   Desktop   │                      │     Mobile     │
    │ Hosts/DNS   │                      │  VPN/Network   │
    │  Blocking   │                      │   Extension    │
    └─────────────┘                      └────────────────┘
```

**Key Technologies:**
- **Tauri 2.0**: Cross-platform framework (Rust + Web)
- **React + TypeScript**: Frontend UI
- **Rust**: System integration and core logic
- **SQLite**: Local database for all user data
- **Kotlin** (Android): VPN service for network filtering
- **Swift** (iOS): Network Extension for content filtering

---

## Documentation

---

##  Contributing

We welcome contributions! Plonk is built to help people, and your code can make a real difference.

### How to Contribute

1. **Fork the repository**
2. **Create a feature branch**: `git checkout -b feature/amazing-feature`
3. **Make your changes**
4. **Write tests** if applicable
5. **Commit**: `git commit -m 'Add amazing feature'`
6. **Push**: `git push origin feature/amazing-feature`
7. **Open a Pull Request**

### Areas We Need Help

<!---  **Bug fixes** - especially platform-specific issues
-  **Translations** - help make Plonk accessible worldwide
-  **Mobile testing** - we need testers on various Android/iOS devices
-  **UI/UX improvements** - make the app more intuitive
-  **Documentation** - help others understand and use Plonk
-  **Testing** - write unit and integration tests-->

### Code of Conduct

This project exists to help people in recovery. Please be respectful, empathetic, and supportive in all interactions. See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

---

##  Bug Reports & Feature Requests

Found a bug? Have an idea? We want to hear from you!

**Before opening an issue:**
- Check if it's already reported
- Include your OS and Plonk version
- Provide steps to reproduce

**[Open an Issue →](https://github.com/yourusername/plonk/issues/new)**

---

##  Privacy & Security

Plonk takes your privacy seriously:

- ✅ **100% local** - all data stored on your device
- ✅ **No telemetry** - we don't track usage or collect analytics
- ✅ **No accounts required** - no cloud, no servers, no sign-ups
- ✅ **Open source** - audit the code yourself
- ✅ **Encrypted database** - your data is protected

**Accountability partner notifications** are opt-in and use:
- Email (via your SMTP server or service like SendGrid)
- SMS (via Twilio or similar - you configure your own API)
- Push notifications (via Firebase/APNs - self-hosted option available)

**We will never:**
- ❌ Sell your data
- ❌ Show ads
- ❌ Require paid subscriptions for core features
- ❌ Track your browsing beyond blocked attempts

---

##  Roadmap

### Version 1.0 (Current)
- [] Desktop blocking (hosts file)
- [] Basic streak tracking
- [] Accountability partners
- [] Urge logging
- [ ] Android VPN service (in progress)
- [ ] iOS Network Extension (in progress)

### Version 1.1 (Next)
- [ ] DNS server blocking (more robust than hosts file)
- [ ] Scheduled blocking (block only during vulnerable times)
- [ ] Custom block pages with motivational messages
- [ ] Habit replacement suggestions
- [ ] Export data (CSV, JSON)

### Version 1.2
- [ ] Multi-device sync (optional, self-hosted)
- [ ] Browser integration for attempt context
- [ ] Advanced analytics dashboard
- [ ] Community-curated blocklists
- [ ] Professional resources directory

### Future Ideas
- [ ] Machine learning trigger prediction
- [ ] Integration with therapy apps
- [ ] Group accountability circles
- [ ] Offline mode for all features

**[View Full Roadmap →](docs/ROADMAP.md)**

---

## Community & Support

### Get Help
<!--- **Discord**: [Join our community](https://discord.gg/plonk) (coming soon)
- **Discussions**: [GitHub Discussions](https://github.com/yourusername/plonk/discussions)
- **Email**: support@plonkapp.org-->

### Stay Updated
<!--- **Twitter**: [@PlonkApp](https://twitter.com/plonkapp)
- **Blog**: [plonkapp.org/blog](https://plonkapp.org/blog)
- **Newsletter**: [Subscribe for updates](https://plonkapp.org/newsletter)-->

---

##  License

Plonk is free and open-source software licensed under the **GNU General Public License v3.0 or later**.

This means:
- ✅ You can use, modify, and distribute Plonk
- ✅ You must share your modifications if you distribute Plonk
- ✅ You cannot make closed-source versions
- ✅ No warranty is provided (use at your own risk)

See [LICENSE](LICENSE) for the full license text.

**Why GPL?** We chose GPL-3.0 to ensure Plonk remains free and accessible to everyone who needs it. No one can take this tool and sell a proprietary version to vulnerable people. All improvements must benefit the community.

---

##  Acknowledgments

Plonk is built with love by people who believe in second chances. Special thanks to:

<!--- **Contributors** - everyone who has improved Plonk ([see all contributors](https://github.com/yourusername/plonk/graphs/contributors))
- **Recovery community** - for testing, feedback, and inspiration-->
- **Open source community** - Tauri, Rust, React, and countless libraries that make this possible
- **You** - for choosing to fight for your freedom

---

##  Important Disclaimers

**Plonk is a tool, not a cure.** Addiction recovery requires comprehensive support including:
- Professional therapy/counseling
- Support groups (AA, SA, SMART Recovery, etc.)
- Healthy relationships and community
- Addressing underlying trauma and mental health

**Plonk helps by:**
- Adding friction to impulsive behavior
- Providing accountability
- Tracking progress
- Supporting positive habits

**Plonk cannot:**
- Force you to stay clean
- Replace professional help
- Prevent determined bypass attempts
- Guarantee recovery

**Please seek professional help** if you're struggling with addiction. Plonk is a supplement to, not a replacement for, comprehensive treatment.

### Crisis Resources
<!--- **National Suicide Prevention Lifeline**: 988 (US)
- **Substance Abuse Helpline**: 1-800-662-4357 (US)
- **Crisis Text Line**: Text HOME to 741741 (US)
- **International Resources**: [findahelpline.com](https://findahelpline.com)-->

---

##  Translations

Help make Plonk accessible to more people by contributing translations!

**Currently Available:**
- 🇺🇸 English (complete)
<!--
**In Progress:**
- 🇪🇸 Spanish (60%)
- 🇫🇷 French (40%)
- 🇩🇪 German (30%)

**Want to help translate?** See [TRANSLATION_GUIDE.md](docs/TRANSLATION_GUIDE.md)-->

---

##  Project Stats

<!--![GitHub stars](https://img.shields.io/github/stars/yourusername/plonk?style=social)
![GitHub forks](https://img.shields.io/github/forks/yourusername/plonk?style=social)
![GitHub issues](https://img.shields.io/github/issues/yourusername/plonk)
![GitHub pull requests](https://img.shields.io/github/issues-pr/yourusername/plonk)
![GitHub last commit](https://img.shields.io/github/last-commit/yourusername/plonk)-->

---

## Support the Project

Plonk is and always will be **100% free**. If you'd like to support development:

-  **Star this repository** - helps others discover Plonk
-  **Report bugs** - makes Plonk better for everyone
-  **Contribute code** - your skills can help people
-  **Spread the word** - tell others who might need this
-  **Buy us a coffee** - [ko-fi.com/plonk](https://ko-fi.com/plonk) (coming soon)

**Note:** We will never paywall core blocking features. Any donations go toward:
- Server costs (documentation hosting, etc.)
- Development tools and devices for testing
- Supporting contributors

---

## 📞 Contact

<!--- **Email**: hello@plonkapp.org
- **Security Issues**: security@plonkapp.org (PGP key available)
- **Twitter**: [@PlonkApp](https://twitter.com/plonkapp)
- **GitHub**: [@yourusername](https://github.com/yourusername)-->

---

<div align="center">

**Built with ❤️ by people who believe in freedom**
<!--
[Website](https://plonkapp.org) · [Documentation](docs/) · [Report Bug](https://github.com/yourusername/plonk/issues) · [Request Feature](https://github.com/yourusername/plonk/issues)-->

---

*"The greatest glory in living lies not in never falling, but in rising every time we fall."* - Nelson Mandela

</div>
