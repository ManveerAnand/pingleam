# PinGleam Launch & Marketing Research

*Researched: 2026-12-19 · Product baseline: PinGleam v0.1 (`CLAUDE.md`, `README.md`, `brand/positioning.md`, `brand/seo.md`, `docs/research/features.md`, `site/index.html`, `site/privacy.html`, `HANDOFF.md`).*

*Scope: Research and strategy only. No accounts, submissions, posts, emails, or comments were created. Where automated checks hit bot blocks (HTTP 403) or gated surfaces (Reddit's late-2025 removal of public subscriber counts, Discord auth-walled channels), those verification gaps are explicitly flagged.*

---

## Executive Summary: Top 5 Moves in Order

PinGleam is a free, MIT-licensed, ~4 MB Rust + Tauri 2 Windows 11 tray app for keeping notes or references on top with opacity, click-through, Peek (`Ctrl+Alt+Shift+Space`), Remember per app, and Off-record capture exclusion (`SetWindowDisplayAffinity` + DWM thumbnail mirror, zero DLL injection). Marketing must stay strictly on the **teleprompter / notes-on-top for recording, presenting, streaming, studying, and coding** angle—never "cheat in interviews", never "invisible/undetectable", and never anti-proctoring (`CLAUDE.md`).

For a solo developer with a $0 budget, the highest-leverage launch sequence is:

1. **Ship the signed Microsoft Store listing (`9PF1BBPR810R`) and WinGet multi-file PR *before* big community launches.** The GitHub NSIS installer is unsigned and triggers Windows SmartScreen ("Windows protected your PC"). Leading with a Microsoft-signed Store install + `winget install ManveerAnand.PinGleam` alongside GitHub Releases removes the #1 conversion killer on Show HN and Reddit.
2. **Publish a technical deep-dive blog post + Show HN launch** built around the Rust + Win32 engineering story: *"How to exclude another app's window from Windows screen shares without DLL injection (DWM thumbnails + `SetWindowDisplayAffinity` + crash-safe ex-style journaling in a ~4 MB Tauri 2 app)."* Show HN and `r/rust` reward honest systems engineering over product pitches, and an HN front-page run triggers downstream pickups (TLDR, Changelog News, Windows tech blogs).
3. **Run targeted, rule-compliant Reddit posts across 3–4 receptive communities** (`r/windowsapps`, `r/rust`, `r/tauri`, `r/software` on Self-Promotion Wednesday, `r/foss`, and `r/Windows11` *only after Modmail approval*), pairing each with a 12-second looping clip (`media/hero.mp4` or `media/off-record-meeting.mp4`).
4. **Seed permanent discovery catalogs & Windows freeware press** (AlternativeTo mapped against WindowTop/OnTopReplica/PowerToys/DeskPins, MajorGeeks, Softpedia, Neowin/Ghacks/Windows Latest/Deskmodder news tips, Tauri Discussions Show & Tell, `tauri-apps/awesome-tauri`, and `0PandaDEV/awesome-windows` once >50 stars). These compound passively for months after launch week.
5. **Launch on Product Hunt (weekend or mid-week at 12:01 AM PT) + short vertical demo clips** (30-second 9:16 cut for YouTube Shorts, TikTok, X, Bluesky, and LinkedIn) once the Store badge, README GIFs, and initial user feedback are settled.

---

## 1. Audiences Ranked by Fit & Reachability

Ranked by **(a) pain intensity** (needs opacity + click-through + Off-record together), **(b) Windows 11 concentration**, and **(c) zero-budget reachability**.

| Rank | Audience | Why PinGleam Fits | Reachability ($0) | Primary Hangouts (Checked 2026-12-19) |
|---|---|---|---|---|
| **1** | **PowerToys / WindowTop / OnTopReplica users** | Already search for "always on top", opacity, click-through, and auto-pin. PowerToys v0.98 (Mar 2026) added opacity but still lacks click-through ([#47800](https://github.com/microsoft/PowerToys/issues/47800)), Off-record ([#46333](https://github.com/microsoft/PowerToys/issues/46333)), and auto-pin ([#17834](https://github.com/microsoft/PowerToys/issues/17834)); WindowTop paywalls Pro at $20/seat; OnTopReplica is unmaintained since Jul 2023. | **Very High** | `r/windowsapps`, `r/software`, `r/Windows11`, `r/foss`, AlternativeTo ([WindowTop](https://alternativeto.net/software/windowtop/), [OnTopReplica](https://alternativeto.net/software/ontopreplica/), [DeskPins](https://alternativeto.net/software/deskpins/)), MajorGeeks, Ghacks, Neowin, Deskmodder, Microsoft Store search. |
| **2** | **Developers & indie builders (Windows 11 / Rust / Tauri)** | Use floating docs/tutorials/terminals over IDEs; appreciate MIT license, ~4 MB footprint, zero telemetry, Rust `windows` crate, crash-safe `restore.json`, and no DLL injection. Also amplify via GitHub stars, HN upvotes, and blog shares. | **Very High** | Hacker News (`Show HN`), `r/rust`, `r/tauri`, `r/SideProject`, `r/foss`, Lobste.rs, dev.to, Hashnode, This Week in Rust, Changelog News, Console.dev, Tauri Discord `#showcase`, X/Bluesky `#rustlang` / `#tauri`. |
| **3** | **YouTubers, tutorial makers & OBS streamers** | Exact hero workflow (`brand/positioning.md`): read script notes below webcam, click through to OBS Record/scene buttons, keep notes out of screen recordings via Off-record, no AI/subscription bloat. | **Medium–High** | YouTube Shorts / TikTok (search & discovery for "free Windows teleprompter" / "notes while recording"), OBS Forums/Discord (contextual only), `r/obs` (strict rules), `r/NewTubers` (strict—organic workflow answers only), `r/Twitch`, creator Discords, X/Bluesky creator circles. |
| **4** | **Presenters, trainers, teachers & sales/demo engineers** | Present slides on single-monitor laptops or shared desktops; need speaker cues on top + click-through to advance slides + Off-record so full-screen shares omit cues. | **Medium** | LinkedIn (demo/presenting tips), Microsoft Store search ("teleprompter", "floating notes", "speaker notes"), Google Search long-tail (`brand/seo.md`), `r/presentations`, `r/Teachers`, `r/edtech`, Product Hunt. |
| **5** | **Remote workers & knowledge workers** | Keep agendas, checklists, or reference docs floating during Zoom/Teams/Meet calls without alt-tabbing. Large pool, but lower urgency to hunt GitHub tools—best reached via Microsoft Store, AlternativeTo, and LinkedIn. | **Medium–Low** | Microsoft Store, LinkedIn, `r/productivity` (strict), Product Hunt, tech press roundups (Ghacks, Neowin, Windows Latest). |
| **6** | **Students & self-learners** | Watch a lecture/tutorial or read a PDF formula sheet over notes/IDE/drawing canvas on a single laptop screen. High Windows share, zero budget; reached mainly via Shorts/TikTok, Store search, and organic SEO. | **Low–Medium** | YouTube Shorts, TikTok, Microsoft Store, `r/studying`, `r/GetStudying`, `r/Surface` / `r/Windows11`. |

### Where NOT to Market (Hard Positioning Guardrails)

Per `CLAUDE.md` and `brand/positioning.md`, PinGleam must **never** be pitched as an interview-cheating tool, an "invisible/undetectable overlay", or an anti-proctoring bypass.

**Communities where that crowd gathers — DO NOT post, link, or engage there** (checked 2026-12-19):
- **`r/Cluely`**, **`r/csMajors`** (AI interview-copilot / HackerRank / CoderPad bypass threads), **`r/jobsearchhacks`** (screen-share-invisible copilot threads), **`r/overemployed`**, and interview-cheat / LeetCode-bypass Discord servers or TikTok hashtags (`#interviewcheat`, `#cluely`, `#undetectable`, `#codinginterviewhack`).
- **Copy words to ban everywhere:** *"invisible"*, *"undetectable"*, *"stealth"*, *"bypass"*, *"proctoring"*, *"interview helper"*, *"cheat"*, *"hide from employers/interviewers"*.
- **How to respond if a commenter brings it up on HN/Reddit:** Answer plainly and once, matching `README.md` and `site/index.html`: *"Off-record uses Windows' standard `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` on PinGleam's own mirror window so speaker notes stay out of screen recordings and full-screen presentations. PinGleam does not hide its process, does not inject DLLs, is visible to cameras/phones/non-OS capture, and is not built for proctored tests or interviews."*

---

## 2. Channels Breakdown (Rules, Formats, Timing, Effort, Payoff)

*All links and rules checked 2026-12-19 unless marked as requiring a browser check before submission.*

### 2.1 Show HN (Hacker News)
- **Official rules:** [Show HN Guidelines](https://news.ycombinator.com/showhn.html) (fetched verbatim 2026-12-19).
  - Quote: *"Show HN is for something you've made that other people can play with... On topic: things people can run on their computers or hold in their hands... Off topic: blog posts, sign-up pages, newsletters, lists, and other reading material... The project should be non-trivial. Don't post quickly-generated one-offs; anybody can do that now. Share something that is deeply personal and interesting to you. Explain how and why... Please make it easy for users to try your thing out, ideally without barriers such as signups or emails... Please don't ask friends to upvote or comment. That's not ok on HN."*
- **Best format:** Link directly to the GitHub repo (`https://github.com/ManveerAnand/pingleam`) OR `https://pingleam.manveer.live/` (which has the interactive browser "Try it" slide/click-through demo right on the page — huge win for Mac/Linux HN readers who cannot run a Windows `.exe`!). Follow immediately with a substantive, factual first comment covering *why*, the Win32/DWM architecture (no DLL injection, crash-safe `restore.json`, why foreign `SetWindowDisplayAffinity` returns `ERROR_ACCESS_DENIED`), and explicit limitations (Windows 11 only, unsigned NSIS vs. signed Store, Touch visibility caveat).
- **Best day/time (evidence):** Historical HN API analyses ([HN timing discussions](https://news.ycombinator.com/item?id=27150648), [Show HN timing analysis](https://thegrowthlist.co/blog/best-time-to-post-on-hacker-news)) show two strong windows: **Tuesday–Thursday 8:00–11:00 AM ET** (13:00–16:00 UTC) for maximum weekday traffic, OR **Saturday/Sunday morning ET** when submission competition drops sharply and high-craft indie tools stay on the front page longer. Stay online for 4–6 hours to answer every technical question.
- **Effort:** Medium (1–2 hours prep + 4–6 hours active Q&A).
- **Expected payoff:** **High** (ceiling: 50–300+ points, 100–500+ GitHub stars, plus secondary pickup by newsletters/blogs).

### 2.2 Product Hunt
- **Official rules:** [Build Your Product Page](https://help.producthunt.com/en/articles/17834537-4-build-your-product-page) (HTTP 200 verified 2026-12-19) and Product Hunt Launch Guide.
  - Field limits: **Name** ≤40 chars (name only, no emojis/taglines); **Tagline** ≤60 chars (plain utility, skip hype like "best" or "#1"); **Description** ≤500 chars; **Logo/Thumbnail** 240×240 px (PNG/JPG/GIF ≤2 MB; GIF only plays on hover); **Gallery images** 1270×760 px recommended (3–5+ real product screenshots/clips strongly improve homepage featuring odds; Product Hunt manually curates which launches are "Featured" on the homepage leaderboard based on originality, utility, and craft).
  - Never buy upvotes or ask brand-new accounts to upvote (PH's fraud filters strip votes).
- **Best format:** 1270×760 px gallery (5 slides: hero teleprompter workflow, picker outline, opacity+click-through, side-by-side Off-record comparison, tray board + hotkeys) + embedded demo video (YouTube/Loom) + honest Maker's first comment.
- **Best day/time (evidence):** Leaderboard resets strictly at **12:01 AM PT** (schedule for 12:01 AM PT to get the full 24-hour window). **Weekdays (Tue–Thu)** bring the highest raw traffic (~30+ major launches/day, fierce competition); **Weekends (Sat–Sun)** drop to ~10–11 launches/day with lower traffic but a much higher chance for a solo maker with zero audience to place Top 3 / earn a badge ([Product Hunt timing data](https://www.producthunt.com/stories/when-is-the-best-time-to-launch-on-product-hunt)). For a zero-budget solo dev, **Sunday 12:01 AM PT** is a smart low-competition shot unless you already built a warm waitlist.
- **Effort:** Medium–High (custom 1270×760 gallery + 240×240 thumbnail + full day responding to comments).
- **Expected payoff:** **Low–Medium** for a Windows-only utility (PH skews macOS/SaaS/AI), best treated as a social-proof & SEO listing rather than primary traffic engine.

### 2.3 Reddit (Specific Subreddits)
- **Sitewide baseline:** Follow Reddit's self-promotion principles (~90/10 community participation vs. self-promo), always disclose you are the developer, never drop bare links without context, and avoid cross-posting identical spam across 10 subs in one hour.
- **Note on subreddit sizes:** In late 2025, Reddit removed public subscriber counts sitewide in favor of weekly visitor/contribution metrics ([Dexerto report](https://www.dexerto.com/entertainment/reddit-removes-public-member-counts-from-subreddits-in-major-update-3252855/)). Direct automated reads of `reddit.com/r/*/about.json` returned HTTP 403 on 2026-12-19, so legacy subscriber figures below are approximate where reported in search indices, and **sidebar rules must be re-read in a browser immediately before posting**.

| Subreddit | Approx. Scale (Legacy / Status) | Self-Promo Rules (Checked 2026-12-19) | Best Format & Timing | Effort | Expected Payoff |
|---|---|---|---|---|---|
| **`r/windowsapps`** | Dedicated Windows apps community (exact live metric hidden by Reddit) | Allows sharing Windows apps/utilities from safe, legal sources (GitHub, Microsoft Store, official site). Disclose affiliation; explain problem solved; no repeat update spam. ([r/windowsapps](https://www.reddit.com/r/windowsapps/)) | Native video/GIF upload (`hero.mp4` or `off-record-meeting.mp4`) + concise breakdown + GitHub/Store links. Tue–Thu or Sun morning US ET. | Low | **High** (exact target users; e.g., WinScreen & other WindowTop alternatives post here). |
| **`r/rust`** | Large Rust dev community | Permissive with strict cap: **at most 1 self-promotional post per week**, must clearly relate to Rust, descriptive title required, commercial promos scrutinized. ([r/rust](https://www.reddit.com/r/rust/)) | Technical write-up or link to blog post + repo focusing on `windows` crate 0.62, `DwmRegisterThumbnail`, `WDA_EXCLUDEFROMCAPTURE`, crash-safe Win32 ex-style restore, hidden-desktop testing. | Medium | **High** (stars, code feedback, contributors, TWiR visibility). |
| **`r/tauri`** | Tauri framework community | Welcomes genuine Tauri app showcases with technical context (architecture, bundle size, Win32 integration); no low-effort landing-page drops. ([r/tauri](https://www.reddit.com/r/tauri/)) | Short showcase with screenshots + how Tauri 2 + WebView2 + native DWM Acrylic + Rust core kept installer ~4 MB. | Low | **Medium** (niche but very supportive; leads to Tauri Discord/showcase). |
| **`r/software`** | ~387k legacy members | Strictly regulated: **Self-Promotion Wednesdays** (dedicated rule/day/flair; cold promo links on other days are removed). Organic helpful replies in recommendation threads allowed with disclosure. ([r/software](https://www.reddit.com/r/software/)) | Wait for **Wednesday**, use Self-Promo flair, lead with honest comparison vs. PowerToys/WindowTop/OnTopReplica. | Low | **Medium–High** (huge audience asking for Windows utilities). |
| **`r/foss`** | ~53k legacy members | Explicit rule: **promoted software must be genuinely FOSS** (MIT qualifies cleanly) + be civil. Welcoming to solo OSS Windows releases. ([r/foss](https://www.reddit.com/r/foss/)) | Text post + GIF showing MIT license, zero telemetry, zero AI, local-only Windows 11 utility. | Low | **Medium** (strong FOSS goodwill). |
| **`r/Windows11`** | Very large Win11 community | **Prohibits advertising third-party software without prior moderator permission**; no tech support; no blogspam/affiliate links. ([r/Windows11](https://www.reddit.com/r/Windows11/)) | **Send Modmail first** asking permission to share a free MIT Windows 11 native Acrylic utility (cite Store listing + GitHub). If approved, post native video (`hero.mp4`). | Medium | **Very High if approved** (see `FluentFlyout`: 270–400+ upvotes). Do NOT cold-post without approval. |
| **`r/SideProject`** | Indie builder community | Welcomes showcases; demands builder story/context (no bare URL drops). ([r/SideProject](https://www.reddit.com/r/SideProject/)) | Build story + interactive web demo + short clip. | Low | **Low–Medium** (mostly makers, fewer end users; watch out for AI-interview-tool comments here). |
| **`r/windows`** | General Windows OS sub | Unsolicited third-party app promo restricted; requires Modmail approval; memes restricted to Mondays. ([r/windows](https://www.reddit.com/r/windows/)) | Modmail first; lower priority than `r/Windows11` since PinGleam is Windows 11 only. | Low | **Medium (if approved)**. |
| **`r/opensource`** | ~390k legacy members | **Skip at launch.** Enforces strict eligibility filters (reportedly requiring mature projects: 1+ year old, 3+ contributors, established account history; strict anti-AI policy). ([r/opensource](https://www.reddit.com/r/opensource/)) | Revisit only after 1 year + external contributors, or check live sidebar before posting. | — | **Avoid at v0.1** (high removal risk). |
| **`r/PowerToys`** | Official PowerToys sub | **Do NOT post PinGleam promos here.** Strictly scoped to Microsoft PowerToys; third-party utility promos are removed as off-topic spam. ([r/PowerToys](https://www.reddit.com/r/PowerToys/)) | — | — | **Avoid** (off-topic). |
| **`r/obs`**, **`r/NewTubers`**, **`r/Twitch`**, **`r/productivity`** | Creator & productivity hubs (`r/productivity` ~4.2M legacy) | All four **strictly prohibit unsolicited self-promotion / standalone app ads**. `r/obs` only tolerates narrowly relevant OBS tools framed as technical help; `r/NewTubers` ("NewTubers is not your audience") bans self-promo outright. | **Never cold-post a launch ad.** Only mention PinGleam organically with full disclosure when someone explicitly asks *"how do I keep a script over OBS without it showing in the recording?"* | Low (ongoing) | **Low–Medium** (long-tail organic answers only). |

### 2.4 AlternativeTo
- **Official rules & process:** [AlternativeTo](https://alternativeto.net/) (`https://alternativeto.net/faq/` returned HTTP 403 to automated HEAD check on 2026-12-19; verify in browser). Create a free account, verify email, search for duplicates, then **Suggest new application**.
  - Factual, objective feature description (no sales hype, no UTM parameters).
  - Platforms: **Windows** (Windows 11). License: **Open Source** (MIT) / **Free**. Official site + GitHub URL + square icon + clean UI screenshots.
  - **Crucial step:** Link PinGleam as an alternative to **[WindowTop](https://alternativeto.net/software/windowtop/)**, **[OnTopReplica](https://alternativeto.net/software/ontopreplica/)**, **[DeskPins](https://alternativeto.net/software/deskpins/)**, **[Microsoft PowerToys](https://alternativeto.net/software/microsoft-powertoys/)**, and **[TurboTop](https://alternativeto.net/software/turbotop/)**.
  - **Queue note:** Free moderation queue can take weeks to months; submit on Day 1 of launch week so approval lands as soon as possible. Do not pay for priority review on a $0 budget.
- **Effort:** Low (20 min).
- **Expected payoff:** **High long-term** (evergreen high-intent search traffic from people specifically looking for free WindowTop / maintained OnTopReplica alternatives).

### 2.5 Windows Freeware Download Directories & Tech News Sites
All of these have editorial review—keep pitches factual (2–3 sentences, version number, Windows 11 x64 requirement, MIT license, GitHub + Store links, SHA-256).

| Outlet | Submission Path (Checked 2026-12-19) | Rules & Notes | Effort | Expected Payoff |
|---|---|---|---|---|
| **MajorGeeks** | [How to Submit a File to MajorGeeks](https://www.majorgeeks.com/content/page/how_to_submit_a_file_to_majorgeeks.html) (HTTP 200 verified) | No bulk submission tools; editors manually test every submission in a VM and reject most low-utility apps. Freeware/MIT ~4 MB app with zero bloat fits their sweet spot. Email their editors per the page instructions. | Low | **High** (huge trusted Windows utility audience; drives direct downloads). |
| **Softpedia** | `https://win.softpedia.com/contact_submit.shtml` / PAD file (`https://www.softpedia.com/user/pad.shtml`) *(HTTP 403 to automated check; verify in browser)* | Free editorial listing; requires active development and stable download URL; 1–4 week review. | Low | **Medium** (strong SEO & freeware catalog presence). |
| **Ghacks** | [Ghacks Contact](https://www.ghacks.net/contact/) *(HTTP 403 to automated check; verify in browser)* | Independent Windows/privacy/utility blog; loves lightweight, zero-telemetry open-source Windows tools. Include direct GitHub release link, OS requirement, and concise feature list. | Low | **High if picked up** (Ghacks articles routinely drive thousands of installs for Windows utilities). |
| **Neowin** | [Neowin Contact / Tips](https://www.neowin.net/contact/) *(HTTP 403 to automated check; verify in browser)* | Major Microsoft/Windows news site; accepts software launch tips with primary source links (GitHub release + Microsoft Store link). | Low | **High if picked up**. |
| **Windows Latest** | Email `contact@windowslatest.com` ([windowslatest.com](https://www.windowslatest.com/)) | Covers Windows 11 utilities and PowerToys alternatives; pitch the Windows 11 Acrylic + Off-record angle. | Low | **Medium–High if picked up**. |
| **Deskmodder.de** | Contact / Tip form at [deskmodder.de](https://www.deskmodder.de/) | Huge German/international Windows customization & utility news community; regularly covers GitHub Windows 11 tools (e.g., PowerToys, FluentFlyout, Windhawk). | Low | **Medium–High** (surprisingly high GitHub star driver for Windows utilities). |

*(Skip shady ad-wrapped mirror/repacker sites and never pay for directory placements.)*

### 2.6 WinGet (`microsoft/winget-pkgs`)
- **Official rules:** [`microsoft/winget-pkgs` CONTRIBUTING.md](https://github.com/microsoft/winget-pkgs/blob/master/CONTRIBUTING.md) (HTTP 200 verified 2026-12-19) and Microsoft Learn WinGet manifest docs.
  - **Critical finding vs. existing repo draft:** `brand/seo/winget.yaml` is currently a `ManifestType: singleton` file with `License: Freeware`. **`winget-pkgs` prohibits singleton manifests for community submissions**—you must submit a **multi-file manifest set** (3 YAML files: `<Id>.yaml` version file, `<Id>.locale.en-US.yaml`, and `<Id>.installer.yaml`) generated with `wingetcreate new` or `YAMLCreate.ps1`, validated via `winget validate --manifest <dir>`, and tested silently (`winget install --manifest <dir>`). Also update `License: MIT` and `LicenseUrl: https://github.com/ManveerAnand/pingleam/blob/main/LICENSE`!
  - **Unsigned NSIS installers are allowed** provided: (a) silent unattended install works (`/S`), (b) stable official versioned URL (GitHub Releases), and (c) exact `InstallerSha256`.
  - **Bonus automation:** Once accepted, add `winget-releaser` (GitHub Action) to `.github/workflows/` so future tags auto-PR `winget-pkgs`.
- **Effort:** Low–Medium (30–60 min first PR; automated thereafter).
- **Expected payoff:** **Very High** (gives developers and power users a trusted one-line `winget install ManveerAnand.PinGleam` install command in the README, Show HN, and Reddit posts).

### 2.7 Microsoft Store Optimization (ASO)
- **Official rules:** [Add additional information / keywords](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/add-additional-information) (HTTP 200 verified 2026-12-19) and [Screenshots & images](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/screenshots-and-images).
  - **Keyword limits:** Maximum **7 search terms**, each **≤40 characters**, with **≤21 unique words total** across all search terms. Never put competitor names ("PowerToys", "WindowTop") or generic claims ("best", "free") in search terms (policy violation).
  - **Current draft check (`brand/seo/microsoft-store.md`):** Currently has 7 keywords (`always on top`, `pin window`, `floating notes`, `transparent window`, `click through`, `teleprompter`, `window opacity` = 13 unique words — valid!). Consider updating `brand/seo/microsoft-store.md` long description & feature bullets to add **Peek** and **Remember per app**, which shipped after that draft was written.
  - **Visuals:** 5 PNG screenshots already exist in `packaging/msix/listing/01..05.png` at 1440×794 (exceeds 1366×768 minimum; Microsoft recommends 4–10 screenshots). Add a 6th screenshot showing **Off-record side-by-side** (from `media/off-record-meeting.mp4`), since that is PinGleam's strongest visual differentiator.
  - **Trust & conversion:** Microsoft signs certified MSIX packages, **eliminating the SmartScreen warning**. Add the official Microsoft Store badge to `README.md` and `site/index.html` as soon as `9PF1BBPR810R` is live. Use Partner Center **Campaign IDs** (`?cid=...`) on site/README/social Store links to attribute Store installs.
- **Effort:** Medium (already ~90% built in `packaging/msix/`; needs WACK test, IARC rating, live privacy URL, and submission).
- **Expected payoff:** **Very High** (solves SmartScreen + captures built-in Windows 11 search intent for "always on top" and "teleprompter").

### 2.8 GitHub Visibility (Awesome Lists, Tauri Showcase, Topics)
- **Repository optimization:** Set GitHub About + Website (`https://pingleam.manveer.live`) + 10–15 clean topics (`windows-11`, `windows`, `always-on-top`, `window-management`, `rust`, `tauri`, `win32`, `teleprompter`, `system-tray`, `click-through`, `opacity`, `open-source`, `utility`) + enable GitHub Discussions & Releases + verify `.github/FUNDING.yml` Sponsor button.
- **Tauri official showcase channels:**
  - **[Tauri GitHub Discussions — Show and Tell](https://github.com/tauri-apps/tauri/discussions/categories/show-and-tell)** (HTTP 200 verified 2026-12-19): Post a concise showcase with `media/hero.gif` and technical highlights (Tauri 2 + `windows` crate 0.62, ~4 MB).
  - **[`tauri-apps/awesome-tauri`](https://github.com/tauri-apps/awesome-tauri)** (8,228★, pushed 2026-11-26, HTTP 200 verified 2026-12-19): Note that `awesome-tauri`'s README focuses on Guides, Articles, Templates, Plugins, and Integrations (verify whether an Apps section or a technical article link fits best—your **DWM thumbnail + Tauri 2 technical blog post** fits the *Articles* section cleanly!).
- **Windows awesome lists:**
  - **[`0PandaDEV/awesome-windows`](https://github.com/0PandaDEV/awesome-windows/blob/main/CONTRIBUTING.md)** (3,293★, pushed 2026-12-15, HTTP 200 verified 2026-12-19): Verbatim requirements: *"The project must have at least **50 GitHub stars** and either be at least a month old (30+ days since the first commit) or have had a commit within the last 30 days."* Also warns: *"Vibecoded slop and tools that don't fall in the category of 'awesome' are not welcomed."* **Action:** Submit a clean alphabetical PR (or `Add Application` issue template) right after PinGleam crosses 50 stars!
  - **[`thechampagne/awesome-windows`](https://github.com/thechampagne/awesome-windows)** (320★, pushed 2026-11-20): Smaller active Windows list; check its PR rules and submit after launch.
- **Effort:** Low.
- **Expected payoff:** **Medium–High** (compounding discovery + credibility).

### 2.9 Technical Blog Posts (dev.to, Hashnode, Lobste.rs, Personal Site)
- **Best story angles (strongest non-hype engineering hooks):**
  1. **"How to exclude *another* app's window from Windows screen shares without DLL injection"** — Explain why `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` returns `ERROR_ACCESS_DENIED` (error 5) on foreign HWNDs, how PinGleam solves it with a borderless owned host + `DwmRegisterThumbnail` + off-screen parked source + `WM_NCHITTEST` DPI-aware resizing + minimize/restore sync + atomic `restore.json` crash recovery.
  2. **"Shipping a ~4 MB Windows 11 tray app in Rust + Tauri 2 (vs. ~150 MB Electron)"** — Cover native DWM Desktop Acrylic (`DWMSBT_TRANSIENTWINDOW`), `SPI_GETHIGHCONTRAST` fallback, `SetWinEventHook(WINEVENT_OUTOFCONTEXT)` auto-pinning without injection, and automated hidden-desktop (`CreateDesktopW`) Win32 smoke tests in Rust.
- **Platform rules (checked 2026-12-19):**
  - **dev.to:** Single-project promos belong under `#showdev` (not `#opensource`, which is reserved for roundups/guides, and not `#beginners`). Use `#showdev`, `#rust`, `#windows`, `#tauri`.
  - **Hashnode:** Public global tags feed discovery; set canonical URL if cross-posting from a personal blog/dev.to; avoid pure self-promo without technical value ([Hashnode Code of Conduct](https://hashnode.com/code-of-conduct)).
  - **Lobste.rs ([`lobste.rs/about`](https://lobste.rs/about), HTTP 200 verified 2026-12-19):** Invite-only, fiercely anti-marketing. Only submit the deep technical engineering post (never a product landing page), disclose authorship, and only if you already participate genuinely in Lobste.rs discussions.
- **Effort:** Medium (3–5 hours to write a sharp, diagrammed post with real Win32 snippets).
- **Expected payoff:** **High** (feeds `This Week in Rust`, `r/rust`, HN regular stories, and long-tail SEO).

### 2.10 Social Media (X, Bluesky, LinkedIn)
- **X (Twitter) & Bluesky:** Best for **20–45 second native video** (crop of `hero.mp4` or `off-record-meeting.mp4`) + crisp specs ("~4 MB Rust + Tauri 2, MIT, zero telemetry, no DLL injection"). On Bluesky, use `#rustlang`, `#tauri`, `#opensource`, `#windows11`. On X, reply/thread with technical details and put links in the reply or clean card (using `site/og.png`).
- **LinkedIn:** Best for the **presenter / remote-worker / demo-engineer** angle (30–60 sec video + short problem-first story: *"Every time I recorded a product demo on one screen, clicking Record buried my notes..."*). LinkedIn strongly reaches presenters, trainers, and tech leads who never browse GitHub or HN.
- **Effort:** Low (30 min per platform).
- **Expected payoff:** **Low–Medium** with a small following (spikes only if a demo clip gets reshared by a Rust/Windows/creator account).

### 2.11 Short-Form Video (YouTube Shorts & TikTok)
- **Format & rules (checked 2026-12-19):** **15–30 seconds**, **9:16 vertical (1080×1920)**, bold captions for muted autoplay, zero logo intro, show the "magic moment" (notes fading + clicking through to advance a slide + Off-record disappearing in a screen recording) in the first **2 seconds**. Never shrink a 16:9 desktop into tiny black bars—zoom tightly onto the notes + slide + PinGleam panel, or split top/bottom (top: "Your screen", bottom: "What the recording sees").
- **Positioning guard:** Tag with `#windows11`, `#teleprompter`, `#obs`, `#productivity`, `#opensource`, `#screenrecording`. Never use interview-cheating tags.
- **Effort:** Medium (1–2 hours to record/cut a vertical 9:16 clip; existing `media/*.mp4` are 16:9 widescreen so a tight vertical re-cut is needed).
- **Expected payoff:** **Medium–High wildcard** (short Windows utility tips regularly go viral on Shorts/TikTok with 0 existing followers).

### 2.12 Discord Communities
- **Rules & fit (checked 2026-12-19; auth-walled `#rules` channels must be verified in Discord upon joining):**
  - **Tauri Official Discord (`#showcase`):** High fit; explicitly built for sharing Tauri apps with screenshots and stack details.
  - **Rust Community Discord (~74k+ members):** Strict against generic promo; only share in designated project-showcase channels with Rust/Win32 focus.
  - **OBS Official Discord:** Strict no-promo in support/general channels; do not drop launch announcements—only mention if relevant in appropriate community channels per pinned rules.
  - **Windows / PowerToys / Indie Dev Discords:** Check `#self-promo` or `#showcase` channels; never spam general chat.
- **Effort:** Low.
- **Expected payoff:** **Low–Medium** (early testers, bug reports, a handful of GitHub stars).

### 2.13 Newsletters Featuring Windows & Open-Source Tools
- **[This Week in Rust](https://github.com/rust-lang/this-week-in-rust)** (2,683★, HTTP 200 verified 2026-12-19): Open PR against the upcoming issue markdown file to submit your Rust + Win32 blog post under *Observations/Thoughts* or *Rust Walkthroughs* (must be free, non-paywalled, substantially about Rust). **Highest-ROI newsletter for PinGleam.**
- **[Changelog News](https://changelog.com/news/submit)** (HTTP 200 verified 2026-12-19): Free open-source news submission form; pitch PinGleam v0.1 + the DWM mirror blog post.
- **[Console.dev](https://console.dev/)** (`hello@console.dev`; `/submit/` timed out on 2026-12-19, check in browser): Reviews free/OSS developer tools & beta releases; short factual email with GitHub link.
- **TLDR (`tldr.tech`) & Recomendo (`recomendo.com`):** Editorial curation only (no free open-submission form; paid sponsorships only). Earned indirectly by trending on HN / Reddit / GitHub.
- **AskWoody (`askwoody.com`):** Community forums cover Windows utilities; participate honestly rather than dropping an ad.
- **It's FOSS (`news@itsfoss.com`):** Primarily Linux-focused; **skip** unless PinGleam ever adds Linux.

### 2.14 PowerToys & WindowTop GitHub Issue Threads (Strict Etiquette Boundary)
- **Policy & etiquette (checked 2026-12-19):** GitHub issue trackers on `microsoft/PowerToys` (142,527★) and `WindowTop/WindowTop-App` (1,570★) are engineering trackers governed by Microsoft's Open Source Code of Conduct, **not marketing channels**. Unsolicited *"Check out my alternative app!"* comments on feature requests are treated as spam, hidden/deleted as off-topic, and can damage the developer's reputation.
- **Narrow allowable boundary:**
  - **Do NOT** spam PowerToys `#47800` (click-through), `#46333` (privacy overlay), or `#17834` (auto-pin) with promotional comments.
  - **Only** comment if you are contributing genuine **technical engineering value** to the thread (for example, on `#46333`, sharing the concrete Win32 finding that `SetWindowDisplayAffinity` rejects foreign HWNDs with `ERROR_ACCESS_DENIED` and requires a `DwmRegisterThumbnail` mirror host—and referencing PinGleam's MIT implementation strictly as working reference code, disclosed neutrally, without a sales CTA).
  - **Never** advertise inside `WindowTop/WindowTop-App` issues (it is a fellow indie developer's commercial tracker; poaching users on another indie dev's issue tracker backfires badly on Reddit/HN).

---

## 3. Comparable Recent Open-Source Windows Utility Launches (2025–2026)

*GitHub star/fork/date counts verified via GitHub REST API on 2026-12-19; Hacker News points/comments verified via HN Algolia API on 2026-12-19.*

| Project | Stack & Category | Launch / Public Traction (Verified 2026-12-19) | What Worked (Lessons for PinGleam) |
|---|---|---|---|
| **[FluentFlyout](https://github.com/unchihugo/FluentFlyout)** (`unchihugo/FluentFlyout`) | C# · Windows 11 Fluent 2 media/taskbar flyout | **5,095★** (created Oct 2024, major 2025–2026 growth); multiple `r/Windows11` feature posts pulling **~270–400+ upvotes** each. | **1.** Native Windows 11 aesthetic (Acrylic/Fluent 2) looks unmistakably "first-party" in screenshots/videos. **2.** Shipped on **Microsoft Store + winget + GitHub** so mainstream Win11 users could install without SmartScreen friction. **3.** Clean single-purpose landing site (`fluentflyout.com`) + iterative update posts on Reddit. |
| **[Muelle](https://github.com/crafter-station/Muelle)** (`crafter-station/Muelle`) | **Rust + Tauri** · Windows 11 glass dock | **1,417★, 128 forks** in ~5 weeks (created 2026-11-14); hit **GitHub Trending** and desktop-customization Reddit communities. | **1.** Exact same stack as PinGleam (Rust + Tauri + Windows 11 glass UI). **2.** Visual "show, don't tell" clips (glass magnification + smooth motion) spread organically on social & Reddit. **3.** Dedicated clean landing page (`muelle.crafter.run`) + instant visual hook. |
| **[NetSpeedTray](https://github.com/erez-c137/NetSpeedTray)** (`erez-c137/NetSpeedTray`) | Python · Windows 11 taskbar speed monitor | **913★, 66 forks** (created 2025-02-20); Microsoft Store listing (`XP9MHWQZJPLQM8`) as homepage. | **1.** Put **"Free, open source, signed, no telemetry"** right in the repo description—directly neutralizes Windows utility skepticism. **2.** Pointing GitHub homepage directly to the **Microsoft Store** listing solved SmartScreen trust for non-technical users. **3.** Organic traction in Windows setup communities (`r/desktops`, `r/windowsapps`). |
| **[jwno](https://github.com/agent-kilo/jwno)** (`agent-kilo/jwno`) | Janet / Win32 · Windows tiling window manager | **478★**; **[Show HN (2025-05-20)](https://news.ycombinator.com/item?id=44042490): 297 points, 103 comments**. | **1.** Deep, honest Win32 engineering angle ("why I built it this way" + real Win32 edge cases) propelled a Windows-only utility to nearly 300 HN points despite HN's macOS/Linux skew. **2.** Thorough docs (`agent-kilo.github.io/jwno`) and responsive author Q&A. |
| **[DidMySettingsChange](https://github.com/nolesapex/DidMySettingsChange)** & **[Sklad](https://github.com/Rench321/sklad)** *(paired Show HN comps)* | Windows settings checker / **Rust + Tauri v2** offline snippet tray app | `DidMySettingsChange`: **117★**, [Show HN (2025-10-05)](https://news.ycombinator.com/item?id=45485986): **51 pts, 14 c**. `Sklad`: **175★**, [Show HN (2026-02-02)](https://news.ycombinator.com/item?id=46854028): **22 pts, 9 c**. | Realistic baseline for a modest Show HN run: even 20–50 HN points yields 100–200 high-signal GitHub stars and real bug reports. Contrast with **[WinScreen](https://github.com/DarkLian/WinScreen)** (**32★**, created 2026-11-07, posted to `r/windowsapps` as a FOSS WindowTop alternative): posting to one subreddit without a Store listing, winget, demo site, or technical write-up stalls around ~30 stars. |

---

## 4. Two-Week Launch Plan & Asset Audit

### Asset Inventory: What Exists vs. What Is Missing or Stale

| Asset | Current Status in Repo (Checked 2026-12-19) | Action Needed Before Launch |
|---|---|---|
| **Demo GIFs & MP4s** (`media/hero.{gif,mp4}`, `pick`, `opacity`, `click-through`, `unpin-all`, `off-record-recording`, `off-record-meeting`) | **Ready** (18 verified assets in `media/`, 16:9, 30 fps MP4 + 15 fps GIF). | Reuse for GitHub README, Reddit, X, LinkedIn, PH video. |
| **Static PNG stills** (`media/app-dark.png`, `app-light.png`, `flyout.png`, `picker.png`) | **Ready**. | Use in GitHub, AlternativeTo, dev.to, MajorGeeks. |
| **Website** (`site/index.html`, `privacy.html`, `404.html`, `og.png`, `site/media/*.mp4`, `robots.txt`, `sitemap.xml`) | **Preview live** at `preview.pingleam.pages.dev` (v4 polish committed, mobile stacked Off-record view included). | Deploy to production (`--branch main`), attach custom domain `pingleam.manveer.live`, verify `/privacy` & `og.png` 200, submit sitemap to Google Search Console. |
| **Microsoft Store MSIX & listing** (`packaging/msix/`, `packaging/msix/listing/01..05.png`, `brand/seo/microsoft-store.md`) | **Built locally**, product ID `9PF1BBPR810R` reserved. **Stale copy:** `microsoft-store.md` omits **Peek** and **Remember per app** and has no Off-record comparison screenshot. | Update `brand/seo/microsoft-store.md` with Peek + Remember; export a 6th 1440×794 PNG from `off-record-meeting.mp4`; run WACK + IARC; submit MSIX once `/privacy` is live. |
| **WinGet manifest** (`brand/seo/winget.yaml`) | **Stale / invalid format:** uses `ManifestType: singleton` (prohibited by `winget-pkgs`) and `License: Freeware` (should be `MIT`) + placeholder SHA-256. | Regenerate as a **3-file manifest set** with `wingetcreate` after GitHub v0.1.0 release is public; test `winget validate` and silent install `/S`. |
| **GitHub Repo & v0.1.0 Release** (`README.md`, `CHANGELOG.md`, `SECURITY.md`, `CONTRIBUTING.md`, `LICENSE`, `docs/release-notes/v0.1.0.md`) | Repo currently **private**; `README.md` has `winget: coming soon` / `Store: coming soon`; release notes SHA-256 placeholder. | Make repo public, enable Private Vulnerability Reporting + Discussions, tag & publish `v0.1.0` with real SHA-256, update `README.md` + `site/index.html` links when Store/WinGet go live. |
| **Product Hunt assets** (240×240 logo + 5× 1270×760 gallery cards) | **Missing** (only `brand/final/` icon exports and 1440×794 Store PNGs exist; `brand/seo/launch.md` copy predates Off-record, Peek, Remember). | Export 240×240 PNG icon + crop/frame 5× 1270×760 PNG gallery slides (can reuse Store frames resized/padded neatly). |
| **Technical blog post** (Rust + DWM thumbnail mirror without DLL injection) | **Missing**. | Write 1,200–1,800 word post with architecture diagram + Win32 spike table from `HANDOFF.md` (`ERROR_ACCESS_DENIED` -> `DwmRegisterThumbnail`). |
| **9:16 vertical short video** (30s for YouTube Shorts / TikTok) | **Missing** (current clips are 16:9 widescreen; `HANDOFF.md` already noted Off-record is small on 360 px mobile). | Cut a 30s 1080×1920 vertical demo with zoomed notes/slide + top/bottom Off-record split + captions. |
| **Real remote-viewer call verification** (`HANDOFF.md`) | **Pending owner check** (local Chrome receiver passed; real Google Meet / Zoom remote participant still flagged pending). | Run a 5-minute test call with a second device before claiming live meeting verification publicly. |

### Week 1 — Prep, Trust Infrastructure & Silent Seeding

- **Day 1 (Repo & Live Site):**
  - Run final owner live-desktop check (real Google Meet/Zoom share + Buy Me a Coffee URL live check).
  - Deploy `site/` to Cloudflare Pages production (`--branch main`) and bind `pingleam.manveer.live`. Verify `/`, `/privacy`, `/og.png`, `/sitemap.xml`, `404.html`, and zero `x-robots-tag: noindex`. Submit `sitemap.xml` to Google Search Console and Bing Webmaster Tools.
  - Flip `github.com/ManveerAnand/pingleam` to public, set GitHub About + Topics, enable Private Vulnerability Reporting, and publish Release `v0.1.0` with verified SHA-256.
- **Day 2 (Microsoft Store Submission):**
  - Update `brand/seo/microsoft-store.md` (add Peek & Remember per app) + add 6th screenshot (`06-off-record.png` at 1440×794).
  - Run Windows App Certification Kit (WACK), complete IARC age rating, verify `https://pingleam.manveer.live/privacy` is live, and submit the signed-by-Microsoft `.msixupload` for `9PF1BBPR810R` (typically takes 1–3 business days for certification).
- **Day 3 (WinGet PR + AlternativeTo + Softpedia/MajorGeeks Prep):**
  - Generate the 3-file WinGet manifest (`ManveerAnand.PinGleam`) via `wingetcreate`, test `winget validate` and silent `/S` install locally, and open the PR to `microsoft/winget-pkgs`.
  - Submit PinGleam to **AlternativeTo** (linked as alternative to WindowTop, OnTopReplica, DeskPins, PowerToys, TurboTop) so it enters the free review queue immediately.
- **Day 4 (Technical Blog Post Draft & Assets):**
  - Write the technical blog post (*"Excluding another app's window from Windows screen shares in Rust without DLL injection"*) for dev.to / Hashnode.
  - Prepare Product Hunt 240×240 logo + 5× 1270×760 gallery slides.
- **Day 5 (Vertical Video & Modmail):**
  - Cut the 30-second 9:16 demo video (script in §5) with burned-in captions.
  - Send polite Modmail to `r/Windows11` requesting permission to post a free MIT Windows 11 utility once the Store listing clears certification.
- **Day 6–7 (Store & WinGet Go-Live Verification):**
  - Once Microsoft Store (`9PF1BBPR810R`) and WinGet PR merge, update `README.md` and `site/index.html` to replace "coming soon" with the official Microsoft Store badge/link (with Partner Center `?cid=` campaign tags) and `winget install ManveerAnand.PinGleam`.
  - Smoke-test installing both the Store version and `winget` version on a clean user profile. *(If Store review takes longer than Day 7, hold Show HN / `r/Windows11` 2–3 days until Store is live—eliminating SmartScreen friction on launch day is worth the wait.)*

### Week 2 — Launch Wave & Follow-Up

- **Day 8 — Monday (Developer / Ecosystem Warm-up):**
  - Post in **Tauri GitHub Discussions (Show & Tell)** and **Tauri Discord `#showcase`**.
  - Submit to **MajorGeeks** (per their submission page) and **Softpedia**.
  - Publish the technical blog post on **dev.to** (`#showdev`, `#rust`, `#windows`, `#tauri`) and **Hashnode**; open a PR to **`rust-lang/this-week-in-rust`** linking the blog post.
- **Day 9 — Tuesday (Primary Launch Day: Show HN + X/Bluesky + `r/rust`):**
  - **8:30–10:00 AM ET:** Post **Show HN** linking `https://pingleam.manveer.live/` (interactive web demo + download + GitHub) or the GitHub repo, and post the maker's first comment immediately. Stay active in comments all day.
  - Post the short demo clip on **X** and **Bluesky** (do NOT ask followers to upvote HN!).
  - Post the Rust/Win32 technical write-up to **`r/rust`** (respecting the 1/week limit) and **`r/tauri`**.
- **Day 10 — Wednesday (Reddit User Wave + Press Tips):**
  - Post to **`r/software`** (Self-Promotion Wednesday, proper flair), **`r/windowsapps`**, and **`r/foss`** (stagger by several hours; customize each post—never paste identical copy).
  - If `r/Windows11` Modmail approved, post native video (`media/hero.mp4`) there.
  - Send concise, primary-source news tips to **Ghacks**, **Neowin**, **Windows Latest**, and **Deskmodder.de**, plus submit to **Changelog News** and **Console.dev**.
- **Day 11 — Thursday (Creator / Presenter Push):**
  - Publish the 30-second 9:16 vertical demo on **YouTube Shorts** and **TikTok** (teleprompter / notes-while-recording angle, zero interview-cheat tags).
  - Publish the **LinkedIn** post + native video aimed at presenters, demo engineers, and remote trainers.
- **Day 12 — Friday (Bug-Fix & Release Polish):**
  - Triage every GitHub issue, SmartScreen/DPI/multi-monitor edge case, and UX paper-cut reported during Days 8–11. If needed, ship a fast `v0.1.1` patch via `release.ps1` (shows active maintenance to early evaluators).
- **Day 13 — Saturday or Day 14 — Sunday (Product Hunt + Awesome Lists):**
  - **Sunday 12:01 AM PT:** Launch on **Product Hunt** (low-competition weekend slot for a solo dev) and stay responsive all day.
  - Once GitHub crosses **50+ stars**, open the alphabetical PR to **`0PandaDEV/awesome-windows`** (strictly following their `CONTRIBUTING.md`) and submit the technical article PR to **`tauri-apps/awesome-tauri`**.
  - Snapshot Week 1–2 metrics (GitHub traffic before the 14-day window rolls off, Release downloads, Store acquisitions).

---

## 5. Ready-to-Use Launch Drafts

*All drafts follow `CLAUDE.md` and `brand/positioning.md`: plain, factual, zero hype words, exact Off-record framing ("Windows leaves it out of screen shares and recordings; cameras and phones still see it"), no mention of interviews/proctoring/invisibility.*

### 5.1 Show HN

**Title (77 chars):**
`Show HN: PinGleam – Pin any Windows 11 window on top, click through, Off-record`

*(Alternative technical angle if linking GitHub directly: `Show HN: PinGleam – 4 MB Rust/Tauri Windows 11 window pinner with DWM mirror`)*

**URL:** `https://pingleam.manveer.live/` *(note: includes an interactive browser "Try it" demo so macOS/Linux readers can test the opacity + click-through concept without installing Windows).*

**First comment (post immediately after submitting):**
> Hi HN — I built PinGleam, a free MIT-licensed Windows 11 tray app (~4 MB, Rust + Tauri 2 + WebView2) for keeping notes, scripts, or reference docs floating above whatever you're recording, presenting, or coding.
>
> **Why I built it:** When recording a walkthrough or presenting on one monitor, clicking Record or advancing a slide buries Notepad. PowerToys Always On Top added window opacity in v0.98, which is great, but it still doesn't do click-through, per-app auto-pin, or keeping a pinned note out of screen recordings. WindowTop covers most of that, though its Pro tier is $20/seat and it doesn't do capture exclusion; OnTopReplica hasn't been updated since 2023. I wanted a small local utility with no AI, no account, and no cloud.
>
> **How the interesting parts work in Win32 (no DLL injection):**
> - **Pin, opacity, click-through:** Standard `HWND_TOPMOST`, `WS_EX_LAYERED` + `SetLayeredWindowAttributes`, and `WS_EX_TRANSPARENT`. Before modifying any foreign window, PinGleam atomically journals `{hwnd, pid, class, originalExStyle, wasTopmost, placement}` to `restore.json`. Unpinning, quitting, or relaunching after a crash puts every window back as it was.
> - **Off-record (leaving a window out of screen shares/recordings):** Windows rejects `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)` on another process's HWND with `ERROR_ACCESS_DENIED`, and I refused to inject DLLs into other apps. Instead, PinGleam parks the real window off-screen (restored, not minimized, so DWM keeps painting it) and renders a live `DwmRegisterThumbnail` inside PinGleam's own `WDA_EXCLUDEFROMCAPTURE` host window, forwarding opacity, click-through, and DPI-aware drag/resize. Clicking **Touch** brings the real window back for editing (visible to shares while you edit). Important limit: this is a standard OS capture flag, not invisibility—cameras, phones, and non-OS capture still see it.
> - **Peek & Remember per app:** Holding `Ctrl+Alt+Shift+Space` temporarily fades all pins to 10% and makes them click-through (using `WM_HOTKEY` + bounded `GetAsyncKeyState` polling while held—no `WH_KEYBOARD_LL` hook). Bookmarking a pin uses an out-of-context `SetWinEventHook(EVENT_OBJECT_SHOW, WINEVENT_OUTOFCONTEXT)` watcher to auto-pin that app when it opens.
>
> **Limits / known trade-offs:** Windows 11 x64 only; can't pin elevated (admin) windows due to UIPI; won't sit above exclusive full-screen games (borderless windowed works); the GitHub installer is unsigned (triggers SmartScreen; Microsoft Store listing is signed by Microsoft).
>
> Source is MIT on GitHub: https://github.com/ManveerAnand/pingleam — if you're on Mac/Linux, there's a small interactive opacity + click-through widget on the site to see the feel. Happy to answer questions on the Win32/DWM quirks or hear where it breaks on multi-DPI setups.

---

### 5.2 Product Hunt

- **Name (8 chars / 40 max):** `PinGleam`
- **Tagline (59 chars / 60 max):** `Pin any Windows 11 window on top, fade it, click through it`
  *(Alternative, 56 chars: `Keep notes on top of slides & recordings on Windows 11`)*
- **Description (458 chars / 500 max):**
  > PinGleam is a free, open-source (~4 MB) Windows 11 tray app for keeping your script, speaker notes, or reference PDF on top while you record, present, or code. Pick any open window, adjust its opacity, turn on click-through to press Record or advance slides underneath, hold Space to Peek behind all pins, or bookmark apps to auto-pin. Turn on Off-record and Windows leaves that pinned window out of screen shares and recordings. Local-only, MIT, no AI or account.

- **Maker's First Comment:**
  > Hey Product Hunt! I'm Manveer, solo dev behind PinGleam.
  >
  > Every time I recorded a demo or presented slides on one monitor, my notes sat in Notepad right where I needed to click Record or Next Slide. I didn't want a separate teleprompter app that forces me to copy-paste scripts or pay for AI voice-tracking—I just wanted the window I already had open to float near the webcam, fade out slightly, let clicks pass through, and stay out of my screen recording.
  >
  > What PinGleam does (free, MIT open source, ~4 MB, Windows 11):
  > - **Pick any window** with a glowing hover outline (`Ctrl+Alt+Shift+W`) or pin the active window (`P`).
  > - **Opacity + Click-through** so you can read your next line and click buttons behind it.
  > - **Off-record:** Shows a live DWM copy inside PinGleam's own capture-excluded window, so Windows leaves your notes out of screen shares and recordings (note: cameras and phones still see it, and editing with Touch brings the real window back briefly).
  > - **Peek (`Ctrl+Alt+Shift+Space`):** Hold to temporarily see and click behind every pin.
  > - **Remember per app:** One-click bookmark to auto-pin an app with its saved settings next time it opens.
  > - **Crash-safe restore:** Saves original window styles to disk so quitting or recovering from a crash restores every window cleanly.
  >
  > No telemetry, no account, no cloud, no AI. Available free via Microsoft Store, `winget`, and GitHub Releases. Would love honest feedback—especially from people presenting on multi-monitor / mixed-DPI setups!

---

### 5.3 Reddit Post Drafts (3 Tailored Versions)

#### Draft A: `r/windowsapps` (Workflow + Native Video Upload)
- **Title:** `I built PinGleam – a free, MIT (~4 MB) Windows 11 tray app to pin any window on top, fade it, click through it, and leave it out of screen shares`
- **Media:** Upload `media/hero.mp4` natively (12 s continuous demo).
- **Body:**
  > I built a small open-source Windows 11 utility because I kept running into the same annoyance while recording tutorials and presenting slides on one screen: clicking Record or Next Slide buries my Notepad script.
  >
  > PowerToys Always On Top recently added opacity (nice!), but still doesn't have click-through, auto-pin per app, or capture exclusion. WindowTop does a lot of this, though Pro is $20/seat, and OnTopReplica hasn't been updated since 2023.
  >
  > **What PinGleam does:**
  > - **Click-to-pick** any open window (`Ctrl+Alt+Shift+W`) or pin the foreground window (`P`)
  > - **Live opacity (15%–100%)** + **click-through** (`T`) so clicks land on slides or OBS behind your notes
  > - **Off-record:** Uses a live Windows DWM thumbnail inside PinGleam's own window with `SetWindowDisplayAffinity` (zero DLL injection) so Windows leaves the pinned window out of screen shares and recordings. *(Honest caveat: cameras/phones still see it, and clicking Touch to edit brings the real window back until you turn Off-record back on.)*
  > - **Peek** (`Ctrl+Alt+Shift+Space` held): temporarily fades all pins to 10% + click-through
  > - **Remember per app:** Bookmark an app to auto-pin it with your saved opacity/click-through when it opens
  > - **Crash-safe restore:** Writes original window styles to disk before changing anything; `Ctrl+Alt+Shift+Backspace` always unpins everything
  >
  > Built in Rust + Tauri 2 (~4 MB installer), MIT licensed, local-only, zero telemetry, no AI.
  >
  > - Website (has an interactive browser demo): https://pingleam.manveer.live
  > - GitHub (MIT): https://github.com/ManveerAnand/pingleam
  > - Microsoft Store (signed by Microsoft): https://apps.microsoft.com/detail/9PF1BBPR810R *(note: the GitHub `.exe` isn't code-signed yet so SmartScreen will warn; the Store build is signed by Microsoft)*
  >
  > Honest limits: Windows 11 x64 only, can't pin apps running as administrator, and won't overlay exclusive full-screen games (borderless windowed works). Feedback and bug reports welcome!

#### Draft B: `r/rust` (Technical Deep-Dive — Post Alongside Blog Article)
- **Title:** `PinGleam: A ~4 MB Windows 11 tray utility in Rust + Tauri 2 using Win32, DWM thumbnails, and out-of-context WinEvent hooks (no DLL injection)`
- **Body:**
  > I just open-sourced **PinGleam** (MIT), a small Windows 11 window-pinning tray app built with Rust 1.95, Tauri 2, and the `windows` crate (`0.62`), designed for floating speaker notes or reference windows while recording or presenting.
  >
  > A few Win32 + Rust architecture notes that might be useful to anyone building Windows desktop utilities in Rust:
  >
  > 1. **Excluding a foreign window from screen capture without DLL injection:** `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)` returns `ERROR_ACCESS_DENIED` (5) on windows owned by another process. Instead of injecting a DLL, PinGleam parks the real window off the virtual desktop (kept restored so DWM keeps compositing it) and creates its own native borderless Win32 host window (`PinGleamOffRecordHost`) marked `WDA_EXCLUDEFROMCAPTURE`, drawing a live `DwmRegisterThumbnail` inside it with DPI-aware `WM_NCHITTEST` edge resizing, 1:1 source reflow, and minimize/restore sync.
  > 2. **Crash-safe Win32 style journaling:** Before mutating `GWL_EXSTYLE` (`WS_EX_LAYERED | WS_EX_TRANSPARENT`) or `HWND_TOPMOST`, a `Board<W, J>` state machine behind testable `Windows`/`Journal` traits writes `{hwnd, pid, class, originalExStyle, placement}` atomically (`.tmp` + `sync_all` + retry-on-sharing-violation rename). On relaunch after a crash, it validates PID + class name (guarding against HWND reuse) and restores every window's exact original styles.
  > 3. **Zero global keyboard/mouse hooks:** Peek (`Ctrl+Alt+Shift+Space` held) uses `RegisterHotKey` + bounded `GetAsyncKeyState` polling only while held (plus a 30 s hard timeout). Per-app auto-pin uses `SetWinEventHook(EVENT_OBJECT_SHOW, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS)` on a dedicated pump thread.
  > 4. **Testing Win32 without hijacking the developer's desktop:** Unit tests run against mock traits; integration/smoke tests spawn fixtures on an isolated private Win32 desktop (`CreateDesktopW`, without `DESKTOP_SWITCHDESKTOP`) so real `SetWindowPos`, `DwmRegisterThumbnail`, and `SetWinEventHook` behavior runs in CI/locally without disturbing open windows.
  >
  > Repo: https://github.com/ManveerAnand/pingleam
  > Technical write-up: `<link to dev.to / blog post>`
  >
  > Would love code review from Rust/Win32 folks—especially around `src-tauri/src/mirror.rs` and `src-tauri/src/remember.rs`.

#### Draft C: `r/software` (Self-Promotion Wednesday Only)
- **Title:** `[Self-Promo] PinGleam – Free, open-source Windows 11 alternative to WindowTop/OnTopReplica for floating notes & click-through overlays`
- **Flair:** Self-Promotion / Developer (use the sub's exact Wednesday promo flair)
- **Body:**
  > Hi r/software — sharing a free, MIT-licensed Windows 11 tray app I built called **PinGleam**.
  >
  > It's meant for a specific job: keeping your own notes, script, or PDF floating above slides, OBS, or an IDE—without paying $20/seat for WindowTop Pro or relying on abandoned tools like OnTopReplica (last updated 2023) or DeskPins (2015).
  >
  > **What it covers:**
  > - Always-on-top pinning (click-to-pick outline or hotkey)
  > - Opacity slider (15%–100%) + click-through mode
  > - **Off-record:** Windows leaves the pinned window out of screen shares and recordings via a live DWM copy (cameras/phones still see it; editing with Touch shows the real window until you switch Off-record back on)
  > - **Peek** (hold `Ctrl+Alt+Shift+Space` to see through all pins) and **Remember per app** (auto-pin when an app opens)
  > - ~4 MB installer, zero telemetry, zero AI, restores all windows cleanly on exit or after a crash
  >
  > **What it doesn't do:** No region cropping yet (OnTopReplica and PowerToys Crop & Lock still win there), Windows 11 only, no elevated admin windows, no exclusive full-screen games.
  >
  > Links: [Website](https://pingleam.manveer.live) · [GitHub (MIT)](https://github.com/ManveerAnand/pingleam) · [Microsoft Store](https://apps.microsoft.com/detail/9PF1BBPR810R) · `winget install ManveerAnand.PinGleam`

---

### 5.4 30-Second Vertical Demo Video Script (YouTube Shorts / TikTok / Reels — 9:16, 1080×1920)

*Pacing: Zero logo intro. Bold readable captions for muted viewers. Soft click/keyboard audio or clean voiceover.*

| Time | Visual (9:16 tight crop) | Voiceover | On-Screen Caption |
|---|---|---|---|
| **0:00–0:03** | Tight shot of Notepad script sitting over slides/OBS. Mouse clicks Record/Next Slide—Notepad vanishes behind the slide. | "Every time I record a video, clicking Record buries my script." | **Clicking Record buries your script.** |
| **0:03–0:08** | Press `Ctrl+Alt+Shift+W`; orchid picker outline glows around Notepad; click to pin it above the slide. | "So I built a free 4-megabyte Windows 11 tray app called PinGleam. Point at any open window—Notepad, a PDF, Obsidian—and pin it on top." | **Pin any window you already have open.** |
| **0:08–0:14** | Drag opacity slider down to ~60% on the acrylic board, toggle Click-through on, click right through the notes to advance two slides. | "Fade it until you can see underneath, turn on click-through, and click straight through your notes to advance slides or hit Record." | **Fade it. Click right through.** |
| **0:14–0:23** | Split frame (top: **"Your screen"** with notes visible; bottom: **"What the recording sees"** with notes completely gone while slides advance). | "Flip on Off-record, and Windows leaves that pinned window out of your screen recording or full-screen share. Cameras still see it, so it's just clean OS capture exclusion." | **Off-record: out of screen shares & recordings.** *(small sub-caption: "Windows capture only · cameras still see it")* |
| **0:23–0:27** | Hold `Ctrl+Alt+Shift+Space` (Peek briefly clears notes to 10%), release, then tap Unpin All. | "Hold Space to peek behind your pins, or unpin everything with one shortcut." | **Hold to Peek · One-key Unpin All** |
| **0:27–0:30** | Clean end card: Orchid icon + `pingleam.manveer.live` + `Free · MIT · Windows 11 · Microsoft Store & GitHub`. | "It's free, open source, local-only, and on the Microsoft Store and GitHub." | **PinGleam · Free & Open Source (Windows 11)** |

---

### 5.5 Short X / Bluesky & LinkedIn Posts

**X / Bluesky (≤280 chars — attach `media/hero.mp4` or `media/off-record-meeting.mp4`):**
> Built PinGleam: a free, MIT (~4 MB) Windows 11 tray app in Rust + Tauri 2.
>
> Pin any notes window on top, fade it, click through to slides/OBS, hold Space to Peek, and turn on Off-record so Windows leaves it out of screen shares (zero DLL injection).
>
> https://pingleam.manveer.live

**LinkedIn (attach `media/off-record-meeting.mp4` or `media/hero.mp4`):**
> If you record demos, teach online, or present slides on a single laptop screen, you probably know the awkward dance: put your speaker notes in Notepad, click to advance a slide, and your notes disappear behind the deck.
>
> I didn't want another subscription teleprompter or AI overlay that forces me to copy-paste scripts out of my own editor. So I built **PinGleam**—a free, open-source (~4 MB) Windows 11 tray utility.
>
> What it does:
> - Pin any window you already have open (Notepad, Obsidian, a PDF, a browser tab) right below your webcam
> - Adjust opacity so you can see both your cues and your slides
> - Turn on click-through so mouse clicks land on the slide or Record button underneath
> - Hold a shortcut to Peek behind all pins, or bookmark apps to auto-pin
> - Toggle **Off-record** so Windows leaves the pinned window out of screen shares and recordings *(standard Windows capture exclusion—cameras and phones still see it, and editing with Touch shows the window again while you type)*
>
> Built locally in Rust + Tauri 2, MIT-licensed, zero telemetry, no account, and no AI.
>
> Try the interactive browser demo or download it free on the Microsoft Store / GitHub: https://pingleam.manveer.live
>
> #Windows11 #OpenSource #Presentations #ScreenRecording #Rust

---

## 6. What to Measure (Privacy-First)

PinGleam's [privacy policy](../../site/privacy.html) currently states: *"PinGleam runs on your Windows PC. You don't need an account. The app has no telemetry, analytics or AI."* **Keep the desktop app 100% telemetry-free—never add analytics to the binary.**

All measurement should rely exclusively on distribution-platform metrics plus an optional privacy-preserving website layer:

### 6.1 Built-In Zero-Code Distribution Metrics (No Privacy Policy Change Needed)
1. **GitHub Releases `download_count` (cumulative, never expires):** Query `GET https://api.github.com/repos/ManveerAnand/pingleam/releases` (`assets[].download_count`) per version to track `.exe` installer downloads and updater fetches cleanly ([GitHub REST API](https://docs.github.com/en/rest/releases/releases)).
2. **GitHub Stars, Forks & Traffic Insights (14-day retention trap!):** GitHub's `traffic/views`, `traffic/clones`, `traffic/popular/referrers`, and `traffic/popular/paths` **expire after 14 days** ([GitHub Docs](https://docs.github.com/en/repositories/viewing-activity-and-data-for-your-repository/viewing-traffic-to-a-repository)). Set up a tiny scheduled GitHub Action (weekly JSON commit to a private metrics repo or manual Sunday export) during launch month so launch-week referrer data isn't lost on Day 15.
3. **Microsoft Partner Center Acquisitions Report:** Tracks Store product page views, installs/acquisitions, conversion rate, ratings/reviews, and custom `?cid=` **Campaign IDs** ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/publish/analytics))—use distinct `?cid=` tags on `site`, `readme`, `reddit`, `hn`, and `youtube` Store links to see which channel actually drives signed installs.
4. **Buy Me a Coffee:** Track occasional supporter conversions passively (not a primary KPI for a free MIT utility).

### 6.2 Website Analytics (`pingleam.manveer.live`) — Privacy & CSP Trade-Offs

Because `site/privacy.html` currently covers only the desktop app (zero mention of website analytics) and `site/_headers` enforces a strict CSP (`script-src 'self' 'sha256-...'; connect-src 'self'`), **any website analytics choice requires updating `site/privacy.html` with a short "Website" paragraph** so the policy stays completely truthful.

| Option | Cookies / Banner? | Cost | `site/_headers` CSP Change? | `site/privacy.html` Update? | Recommendation |
|---|---|---|---|---|---|
| **Cloudflare Zone / Edge HTTP Analytics** *(already on `manveer.live`)* | 0 cookies · no banner | **$0** | **None** (100% server-side at Cloudflare edge; unaffected by ad-blockers) | Add 2 lines noting Cloudflare serves the site and logs aggregate edge request counts without cookies. | **Recommended default at launch.** Zero JS weight, keeps Lighthouse 100, zero CSP changes. |
| **Cloudflare Web Analytics** ([docs](https://developers.cloudflare.com/web-analytics/)) | 0 cookies · no banner (GDPR/PECR compliant) | **$0** | **Yes:** add `https://static.cloudflareinsights.com` to `script-src` and `https://cloudflareinsights.com` to `connect-src`. | Add a "Website" section disclosing cookieless Cloudflare Web Analytics (pageviews, referrers, Core Web Vitals). | **Best free upgrade** if you want referrer breakdowns & Core Web Vitals (note: sampled at high volume, 6-month retention, blocked by some ad-blockers). |
| **GoatCounter** ([goatcounter.com](https://www.goatcounter.com/)) | 0 cookies · no banner | **$0** (free for non-commercial OSS) or self-hosted Go binary | **Yes:** whitelist `gc.zgo.at` (or self-hosted domain) in `script-src` & `connect-src`. | Disclose cookieless GoatCounter pageview counting in `site/privacy.html`. | **Best independent OSS choice** if you prefer open-source web analytics over Cloudflare's JS beacon. |
| **Umami** ([umami.is](https://umami.is/)) | 0 cookies · no banner | Free cloud tier / MIT self-hosted | **Yes:** whitelist Umami script + API endpoint. | Disclose cookieless Umami analytics in `site/privacy.html`. | Good if you later want download-button click events without Google Analytics. |
| **Plausible** ([plausible.io](https://plausible.io/)) | 0 cookies · no banner | Paid SaaS (~$9+/mo) | **Yes:** whitelist Plausible domain. | Disclose cookieless Plausible analytics in `site/privacy.html`. | Skip on $0 budget; overkill for a 2-page static site. |

### 6.3 Suggested Launch Scorecard (Track Weekly for 4 Weeks)
- **Primary North Star:** **Total installs** (Microsoft Store Acquisitions + GitHub Release `.exe` `download_count` + WinGet-driven Release asset hits).
- **Discovery & Trust:** GitHub stars, Store page-view-to-install conversion %, and Store star rating.
- **Channel Attribution:** GitHub top referrers (saved before 14-day rollover) + Partner Center `?cid=` campaign installs + Cloudflare edge/referrer top sources.
- **Quality Signal:** Number of actionable bug/DPI/app-compatibility issues opened (high engagement with low crash rate validates real daily usage).

---

## Verification Gaps & Items to Check in a Browser Before Launching

1. **Reddit live metrics & verbatim sidebars:** Reddit removed public subscriber counts in late 2025 and returned HTTP 403 to automated JSON requests on 2026-12-19. Check the live sidebar rules widget on `r/windowsapps`, `r/software`, `r/foss`, `r/rust`, `r/tauri`, `r/SideProject`, and `r/Windows11` in a browser immediately before posting.
2. **Bot-protected submission forms:** `alternativeto.net/faq/`, `win.softpedia.com/contact_submit.shtml`, `neowin.net/contact/`, and `ghacks.net/contact/` returned HTTP 403 to automated HEAD checks, and `console.dev/submit/` timed out on 2026-12-19. Open each in a regular browser when ready to submit.
3. **Discord server rules:** Tauri, Rust, and OBS Discord `#rules` / `#showcase` channel pins are behind Discord login; read pinned rules after joining before posting.
4. **Live remote-viewer Off-record check (`HANDOFF.md`):** Confirm Off-record in a real Google Meet / Zoom call with a remote viewer before publishing launch posts that reference meetings.
