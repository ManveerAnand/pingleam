# PinGleam · Search and launch copy

Lead with **always on top for Windows** for people who know the feature. Show **notes while recording** for people who know the problem.

## Search intent · 18 December 2026

Qualitative review of search results, product pages and feature documentation. The phrases below are editorial targets. Volume, difficulty and ranking are unverified.

| Priority | Query | What the searcher wants | Where to answer |
|---|---|---|---|
| Primary | always on top for Windows | Find a utility that keeps a window visible. | Title and README |
| Primary | pin window on top | Learn the steps to keep an existing window above another. | First demo |
| Primary | teleprompter for Windows | Read a script near the lens during a recording. | Presenter section, explain manual scrolling |
| Secondary | transparent window Windows | See through a window without closing it. | Opacity example |
| Secondary | click through overlay | Reach the app under a floating pane. | Short demo with a visible click target |
| Secondary | floating notes | Keep an existing note visible between apps. | Store description |
| Secondary | window opacity slider | Adjust the whole window independently. | Controls screenshot |
| Long-tail | how to keep notes on screen while recording yourself | See the script and recording controls together. | Recording walkthrough |
| Long-tail | how to keep speaker notes above slides | Advance slides while reading cues. | Presenter FAQ |
| Long-tail | keep a PDF on top while drawing | Compare a diagram with a canvas. | Reference screenshot |
| Long-tail | watch a tutorial while coding on one screen | Follow a browser lesson in the editor. | Tutorial example |
| Long-tail | how to click through a transparent window | Understand why opacity alone still blocks clicks. | Click-through FAQ |

Evidence for language and workflows comes from [PowerToys](https://learn.microsoft.com/en-us/windows/powertoys/always-on-top), [WindowTop](https://windowtop.info/features/opacity/), [OnTopReplica](https://github.com/LorenzCK/OnTopReplica), [Eye Level Notes](https://eyelevelnotes.com/teleprompter-for-windows/), [PixPin](https://pixpin.com/features/pin/) and [Sordum](https://www.sordum.org/9182/window-topmost-control-v1-3/). Keep competitor names out of listing keywords.

## Paste guide

Product name: **PinGleam**. Canonical origin: `https://pingleam.manveer.live` (free Windows app; repo `github.com/ManveerAnand/pingleam`). Confirm the release build supports each pictured action. Reviews, download counts and release dates are intentionally omitted.

[Get PinGleam from Microsoft Store](https://apps.microsoft.com/detail/9PF1BBPR810R) is the primary install destination, live as of 2026-12-19. GitHub Releases is the alternate installer; winget is pending [manifest PR #511494](https://github.com/microsoft/winget-pkgs/pull/511494). Use the official self-hosted badges in `media/` and `site/assets/` with their light/dark variants.

- [Website head](seo/head.html) includes title, description, canonical, Open Graph, Twitter card and free `SoftwareApplication` JSON-LD for `https://pingleam.manveer.live/`. Publish the matching Orchid OG card at `site/og.png`. [Google rich results](https://developers.google.com/search/docs/appearance/structured-data/software-app) additionally require a real review or rating when available.
- [Microsoft Store](seo/microsoft-store.md) includes ordered captions for the three [backdrops](../docs/archive/brand/chatgpt-prompts.md). Use the reserved name and enter each feature and keyword separately. See [MSIX fields](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/add-and-edit-store-listing-info), [keyword limits](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/add-additional-information) and [MSI/EXE fields](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/add-and-edit-store-listing-info).
- [WinGet](../packaging/winget/) has the three-file manifest set (version, installer, locale); see its README for the release steps.
- [GitHub and Product Hunt](seo/launch.md) includes the repository About text, topics, README header and [launch fields](https://help.producthunt.com/en/articles/17834537-4-build-your-product-page).
