# 2026-12-12 · YouTube's player on macOS and Linux

## Context

On the Mac test day of 6 December ([#377](https://github.com/fmadore/Kalamu/issues/377)) the
review's player refused "Me at the zoo", a video that allows embedding, with the card meant for
an owner who forbids it or a computer offline. Neither was true. The fix of 7 December
(`embedsFrom`, `refusal`) already shows a truthful card at once on a page not served over http
and for errors 152 and 153; this entry records why, which ways of making the player play were
weighed, and what is left to try on a Mac.

What is true today, from the sources read on 12 December:

- YouTube's *Required Minimum Functionality* asks an embedding client to identify itself in the
  `Referer` header; a WebView sends none by default, and a desktop app is told to add the
  header to the request natively. `noreferrer` is not allowed. The IFrame API's reference lists
  error 153: "The request does not include the HTTP Referer header or equivalent API Client
  identification"; 101 and 150 mean the owner forbids embedding, 100 a video not found, 5 an
  HTML5 player error, 2 an invalid parameter. (152 is not in the reference; reports treat it as
  153's neighbour, and Kalamu reads both alike.)
- Tauri 2 serves the interface from `http://tauri.localhost` on Windows and Android
  (`https://` with `useHttpsScheme`, which applies there only) and from `tauri://localhost` on
  macOS and Linux. WebKit sends no `Referer` from a custom scheme, so the frame's
  `referrerpolicy="strict-origin-when-cross-origin"`, which already serves Windows, cannot give
  YouTube one there, and the embed's `origin=` names a scheme it does not accept.
- Error 153 inside WKWebView and Safari is widely reported (WordPress, Discourse, Obsidian),
  and fixed in web pages by a referrer policy that keeps the origin; none of those pages is
  served from a custom scheme.

## Options weighed

- **Serve the app over http on macOS and Linux** (Tauri's localhost plugin). It would give
  YouTube a referrer, but the plugin's own documentation warns of "considerable security
  risks" (any program on the computer can reach the port), and it changes the page's origin:
  WebKit keeps `localStorage` by origin, and the interface keeps there its remembered choices
  (`stored.ts`: the sidebar, New job's last choices, each project's views, the text size,
  research and review settings), which would be lost on the first launch. Not to be done
  without trying it on a Mac.
- **A page of Kalamu's own on the web that frames the player** (for example on the project's
  GitHub Pages site), relaying the player's messages. YouTube would see an https referrer. But
  a third party (the site's host) would learn the video and the researcher's address at each
  play, the content security policy would gain a second frame source, and the privacy policy a
  new recipient, for a convenience the browser already gives. Not chosen; possible later if
  researchers ask for it.
- **Native injection of the `Referer` header** (WKWebView's navigation delegate, WebKitGTK's
  request signal) for requests to `youtube-nocookie.com`. This is what YouTube documents for
  desktop apps, but WKWebView offers no supported way to rewrite a subframe's request headers,
  and the request would claim an address the app does not serve. Not chosen.
- **Say so, and open YouTube** (chosen, already in place). Where the page's address is not
  http or https, the player is never loaded: the card says *YouTube’s player does not play
  videos inside Kalamu on this computer. Open the video on YouTube instead.* with **Open on
  YouTube**, and a click on a line opens the video there at its moment. Errors 152 and 153 on
  any system get the same card; 101, 150 and 100, and a player that never answers, keep
  *This video cannot be played here: its owner may not allow it, or this computer is offline.*

## Decision

- The page's address is read in one place, `platform.ts` (`origin`), with what each system
  serves it from; `VideoPane` asks it rather than `location`, as components ask `platform.ts`
  for everything that differs between systems.
- The behaviour of 7 December stays, and now covers Linux in the privacy policy as it already
  did in the app and the guide. A test checks, in English and French, that the words for
  `tauri://localhost` and for 152 and 153 name neither the owner nor the network.

## Consequences

- Nothing new is sent: on macOS and Linux the review contacts YouTube only through the browser
  the researcher opens.
- To try on a Mac: that the poster is replaced at once by the card, that **Open on YouTube** and
  a line open the video at its moment, and, with the Web Inspector, that `location.origin` is
  `tauri://localhost`. Should a later WebKit or Tauri serve the page over http, `embedsFrom`
  lets the player load again with no change.
- Sources: YouTube's [Required Minimum
  Functionality](https://developers.google.com/youtube/terms/required-minimum-functionality),
  the [IFrame Player API
  reference](https://developers.google.com/youtube/iframe_api_reference#onError), Tauri's
  [configuration reference](https://v2.tauri.app/reference/config/) (`useHttpsScheme`) and
  [localhost plugin](https://v2.tauri.app/plugin/localhost/), and Simon Willison's note on
  [fixing error 153](https://til.simonwillison.net/youtube/fixing-153-embed).
