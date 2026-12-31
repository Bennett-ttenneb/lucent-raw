# Lucent Raw: notes for testers

Thank you for trying Lucent Raw. This is an early version (0.1). It is a RAW photo editor and organiser that runs entirely on your computer: nothing is uploaded and there is no account.

## Before you start

- **Windows 10 or 11, 64-bit**, or **Linux** (a .deb and an AppImage are on the release page; Print and display profiles do not work there). There is no Mac version yet.
- **The installer is not signed**, so Windows SmartScreen will say "Windows protected your PC". Choose **More info**, then **Run anyway**. It installs for your user only and needs no administrator rights.
- **Your photos are never changed.** Edits are kept in the catalog, a small database inside the program's data folder. Even so, test on copies of photos you care about.
- **It is free.** There is no trial and no licence key.
- **Back up the catalog before updating**: Catalogs window > Automatic backups. The program does this by itself once a day and before any catalog upgrade.

## What computer you need

| | Minimum (an estimate; not tried) | Recommended | Comfortable for big files (45 MP and up, 16-bit, AI tools) |
| --- | --- | --- | --- |
| Processor | 4 cores, from about 2015 | 6 cores, from about 2019 | 8 or more cores |
| Memory | 8 GB | 16 GB | 32 GB |
| Disk | An SSD with a few GB free | An SSD | A fast SSD (NVMe) for the catalog and previews |
| Screen | 1920 x 1080 is comfortable; smaller screens have not been checked | 1920 x 1080 | 2560 x 1440 or bigger |
| Graphics card | Not used | Not used | Not used |

**What was measured.** Everything below was measured on one old laptop: an Intel Core i7-6700HQ (2015, 4 cores, 8 threads, 2.6 GHz), 32 GB of memory, an SSD and Windows 11. Nothing weaker has been tried, so the "minimum" column is an estimate from these numbers, not a promise.

| On that laptop, with an 18 megapixel Canon RAW (5184 x 3456) | Time |
| --- | --- |
| Open a RAW at full size | 2.3 s |
| Export at full size with a simple edit, 8-bit TIFF / 16-bit TIFF | about 2.5 s / 3.3 s |
| Export with Relight and Lens blur as well, 8-bit / 16-bit | 5.1 s / 5.6 s |
| Relight (two lights, with depth), at full size | 1.4 s |
| Lens blur on the whole picture, at full size | 1.8 s |
| The depth model, the first time after the program starts | about 8 s (it now loads in the background when you open the Relight tab or Masks) |
| The subject model, the first time after the program starts | a few seconds |

- **Memory.** The program on its own, with an empty catalog, uses about 450 MB. Exporting the 18 megapixel photo above took about 0.9 GB more for the picture work. Bigger photos need roughly in proportion: about 2.2 GB for 45 megapixels and 3 GB for 61 megapixels (an estimate, not measured). AI Denoise and AI enlarging need more; I have not measured them.
- **The processor does the work.** The AI tools (subject, sky, depth, denoise, enlarge) run on the processor, so more cores help and a graphics card does not. The graphics card only draws the window.
- **Disk.** The program takes about 0.4 GB once installed. Previews and smart previews are added as you import, so they grow with your library; keep the catalog on an SSD. A 16-bit TIFF is about twice the size of the 8-bit one (107 MB against 53 MB for the photo above).
- **Windows.** Windows 10 or 11, 64-bit, with Microsoft's WebView2 (already on Windows 11 and on up-to-date Windows 10).
- **Linux.** 64-bit, with WebKitGTK 4.1 (the builds are made on Ubuntu 22.04, so use that or newer). Print and display profiles do not work on Linux.

## New in this build (Beta 30)

- **Imports are ready sooner.** Making the preview of a photo takes about 0.7 s of one processor core instead of 1.2 s (18 megapixel Canon RAW files, on the test laptop).
- **Sliders do less work at every step.** The gain is small: dragging with the whole picture in view is still not as smooth as it should be.
- **Exports can be stopped,** from the export window or from the tray. The photo being written is finished, and you are told how many were left out.
- **Show mask works while zoomed in,** so you can see exactly where a brush stroke lands.

## Before that (Beta 29)

- **Sliders follow your hand more closely while zoomed in:** only the part you can see is drawn while you drag.
- **No faint ring after removing a speck.** A healing spot grows (to six times the size you chose at most) when the speck under it reaches further than the circle. Spots already on your photos do not change.
- **The spot circle starts smaller while zoomed in** (1% instead of 4% of the picture), until you choose a size yourself.
- **Fixed: on a cropped or straightened photo** the spot tool looked for something to copy in the wrong place. It now looks at the picture as you see it.
- **100% opens sooner after going quickly from photo to photo:** the photos you left are no longer prepared to the end.

## Before that (Beta 28)

- **Zooming no longer flashes blank.** Every picture was being drawn twice, and the screen could go empty for a moment when the zoom changed. It is now drawn once, which also saves work on every slider you move.
- **Remove blemishes while zoomed in.** The Spot removal tool works from 50% to 400%: click to remove, drag or turn the wheel to move around. The [ and ] keys make the circle smaller or bigger, and it can be half the smallest size it had before.
- **Masks, red eye, faces and Relight's lights** can be placed and moved while zoomed in too. The coloured mask overlay still needs the whole picture in view.
- **100% opens sooner.** After you pause on a photo for a second, its full-size picture is made ready in the background.
- **Softer changes:** dialogs, menus, panels and modules fade in (not when your computer is set to reduce motion).

## Before that (Beta 27)

- **Relight has a Depth slider on each light.** After Measure depth, move a light from the background (0) toward what is near (100). A light low over the background lights the background and leaves the subject alone.
- **Relight is faster.** An export with lights is about 7 times quicker (a 24 megapixel photo went from 2.7 s to 0.4 s on the test laptop), and the preview while you drag a light is quicker too.
- **The 50% zoom is faster to pan** (about 3 times quicker on the test laptop): it is drawn from a half-size copy of the picture.
- **Zoom with a pinch or the wheel steps as you move**, so a big pinch goes past one level instead of stopping after one.
- **The module selector is liquid glass,** with a glossy pill that slides to the module you choose. Changing between dark and light fades the colours instead of flashing (not when your computer is set to reduce motion).
- **New icons:** Retouch is a makeup brush, Relight a studio light, Print a printer.
- **A quieter title bar:** the Lucent Raw name is gone from it (the small logo stays), the bar is a little shorter, and the donate buttons are only under Licence in Preferences.

## Before that (Beta 26)

- **A Get started page.** It opens after the first-run tour finishes, and any time from Help > Get started: five first things to do, each with a button (import, cull, develop, export, shortcuts).
- **A What's new window** opens after an update and lists what changed since the version you last saw. It is also in Help > What's new. Someone who has just installed sees the tour and Get started instead.
- **Zoom levels.** Ctrl+wheel (or a pinch on a trackpad) steps through 50%, 100%, 200% and 400% at the pointer; out of 50% goes back to Fit. Zoom in and Zoom out are in the View menu. A click or the Z key still go to 100%.
- **Fixed: 100% was drawn too large on a screen scaled to 125% or 150%** (most laptops), so the picture looked magnified and drifted when you panned. 100% is now one picture pixel to one screen pixel at any screen scale. If you reported a zoom problem, please try again.

## Before that (Beta 25)

- **Smoother zooming.** A click to zoom in now answers at once: the picture swells towards the spot while the full-size one is made. **Ctrl+wheel** (or a pinch on a trackpad) zooms in at the pointer, and zooms back out to Fit. A mouse wheel now pans the 100% view by a real distance (it used to move a few pixels at a time).
- **Before and after side by side also works for 16-bit PNG and TIFF.**
- **In the Ctrl+K palette:** "Relight: add a light" and "Relight: measure depth".

## Before that (Beta 24)

- **The Export preview shows Before and after.** With "Before and after side by side" ticked, the preview now shows the unedited photo beside the edited one, as the saved file will look.
- **More in the Ctrl+K palette:** "Mask: select the subject / background / sky / near part / far part" while editing.

## Before that (Beta 23)

- **Tools in the Ctrl+K palette.** While a photo is open for editing, Ctrl+K also finds the tools: add a linear, radial, brush, luminance or colour mask, and the Straighten, Spot removal, Red eye and Portrait tools. A tool that lives in another module takes you there first.

## Before that (Beta 22)

- **Before and after export.** In Export there is a new tick box, "Before and after side by side". Each photo is saved as one picture with the unedited photo on the left and the edited one on the right, labelled. It is not offered for DNG, original files or 16 bit, and a photo with no edits is exported as it is. The preview shows the edited photo only.
- **The Library remembers how you left it.** Thumbnail size, sort order and direction come back after you close and open the program. Filters still start clear.
- **The first-run tour** no longer shows for people who already used an earlier beta.

## Before that (Beta 21)

- **Command palette:** press **Ctrl+K**, type a few words (for example "export" or "rotate") and press Enter to run any menu command.
- **A short tour** opens the first time the program starts with nothing saved, and again from Help > Take the tour. If you are updating from an older beta you may or may not see it.
- **Undo and Redo buttons in the Library toolbar** (for ratings, flags and the Cull tidy-up). The keys Ctrl+Z and Ctrl+Shift+Z did this already.
- **Importing a Lightroom preset now lists what it left out:** settings in the file that Lucent Raw does not have (grain, vignette and so on).
- **"Updating the picture…"** shows in Develop when a redraw takes more than a moment (the first Fill, for example), so it does not look stuck.
- Checked: Find dust catches dust-like specks that sit on a plain surround, and Relight at full strength leaves hair edges clean on a busy background. Not checked: any of the new items in the installed Windows build beyond the demo data, and Relight with two lights.

## Before that (Beta 20)

- **Undo now survives a trip to another tab.** Before, if you added a spot in Retouch, switched to Develop and came back, Undo was greyed out and the edit history was gone. Going between Develop, Retouch and Relight on the same photo now keeps it.
- Checked in the real app: Clone (moving the source circle and the spot itself), and the opacity and feather sliders all behave. Not yet checked: Clone on a real camera photo.

## Before that (Beta 19)

Fixes to the Retouch tab, found by testing it on real photos:

- **Find eyes only marks eyes that are red.** It used to put circles on every eye of every face it found, including false faces, so one person got 4 circles. Now a circle goes only on an eye with a compact red pupil. A normal eye, a false face, or a red logo or cloth gets none. If it finds nothing, the message says so and points to the Red eye tool.
- **Find dust makes far fewer false hits.** It was marking small dark marks on a suit (seams, pocket corners, buttonholes). It now needs the speck to be rounder and not crowded beside others. On the test photo it went from 10 or 11 hits to 3. It can still mark a mark that is not dust, so look at what it marked. I had no photo with real sensor dust to check it still catches real specks, only test pictures with painted ones.
- **"Show spots" is now "Show dust map"**, with a hint that it turns the picture into a black and white map where small specks stand out.
- **Fill:** the hint now says it works best on a plain or evenly textured background (a wall, sky, grass). Over cloth, faces or fine detail it can leave a smooth grey patch; I could not improve that with the built-in model, so use Clone there.

## Before that (Beta 18)

- **Cull: a tick box beside every photo in the out-of-focus and badly exposed lists.** Untick a photo you want to keep (a stage shot that is meant to be dark, say). It is then left out of the Select, Reject and one-click tidy-up buttons, and the tidy-up says how many photos you unticked. Ticking it again puts it back.
- **Retouch: every detected face has a small picture of that face beside its name.** With a crowd, "Face 6 (in profile, looking left)" told you nothing. Now you can see which face is which, and spot a wrong detection (a fist or a logo marked as a face) and delete it. Pointing at a name shows its full description.

## Before that (Beta 17)

- **Cull shows pictures, not just file names.** Every photo in the out-of-focus, badly exposed and plain-looking lists has a small thumbnail. Each burst is shown as a row of pictures with the best frame outlined in green and its sharpness under every frame. Press the picture you prefer to make it the best of that burst; the "Keep the best of each group" button and the one-click tidy-up follow your choice.
- **Fixed:** the scrolling lists in the Cull results could not be reached with the keyboard. They can now.

## Before that (Beta 16)

- **New: one-click tidy-up in Cull.** After a scan, one button rejects every photo that is out of focus, badly exposed, or a weaker frame of a burst, and picks the best frame of each burst. Photos you already picked or rejected yourself are left alone. Nothing is deleted. An Undo button (or Ctrl+Z) puts every flag back in one step. It works from the same measurements as before, so look through the rejects before you delete anything; the "badly exposed" group includes very dark frames, which are sometimes deliberate.

## Before that (Beta 15)

- **Fixed: Relight still drew a pale or dark outline round the subject** (Beta 13 only half fixed it). A light, especially a darkening one, no longer leaves a halo round hair and shoulders. Checked on four real portraits against a plain wall; hair against a busy background has not been checked. The Relief slider now gives a gentler shape to faces than before.
- **Fixed: Cull could call a sharp photo soft** when you ran it right after importing. Previews still being made could be read half-finished. Previews are now written in one piece, and earlier cull results are measured again once.
- **Cull now says "too dark"** for very dark frames (a stage in the dark) instead of calling them soft.

## Before that (Beta 14)

- **Culling is more accurate.** Checked on 160 real photos of one shoot. "Too bright" no longer flags well-exposed white clothing (it now needs about a third of the picture blown out, or a very bright overall picture). "Soft" is stricter, so photos that look soft at 100% are flagged. Near-duplicate groups are limited to frames within 15 seconds of each other, so two different people at the same spot are no longer lumped together. The "best of group" pick no longer marks down white clothing.
- Checked on one shoot only, so the numbers may need adjusting for other kinds of photos. The program still cannot tell the same person from a different person against the same background; only the time window helps.

## Before that (Beta 13)

- **Right-click menus.** Right-clicking a photo (in the grid, the filmstrip, the big picture or Develop) now shows photo actions: Pick, Reject, ratings, colour labels, Quick Collection, copy and paste settings, rotate, virtual copy, Export, Open in an external editor and Remove from catalog. A text box gets Cut, Copy, Paste and Select all. The browser's own menu (Back, Refresh, Save as, Print) no longer appears anywhere.
- **Catalogs: remove and delete, several at once.** Tick catalogs (or Select all), or right-click one, to take them off the list or delete them. Delete moves the catalog's own files (database, previews, backups) to the Recycle Bin after you confirm. Your photos are never touched, and the open catalog cannot be removed.
- **Edited only** button in the Library filter bar: one click shows just the photos you have edited.
- **Fixed: Relight drew a bright or dark outline round the subject.** A sudden change in depth at the subject's edge was being lit like a steep slope; it is now treated as an edge.
- **New: + Animal** (Masks panel). It finds the most prominent thing in the picture, such as an animal, and outlines all of it. It does not know an animal from a person or an object: if the main subject is something else, it outlines that. For several animals, or one that is not the main thing, use **+ Object** and click it.
- **New: Background blur slider** in the Masks panel. Set the strength before you press **Blur the background**; afterwards the same slider moves that blur.
- **Licence notices now come with the program.** The installer puts a `licences` folder next to the program with the licence text of every library and AI model it uses, as the licences ask. Preferences > About already said it was there.
- **New: + Animal** (Masks panel). It finds the most prominent thing in the picture, such as an animal, and outlines all of it. It does not know an animal from a person or an object: if the main subject is something else, it outlines that. For several animals, or one that is not the main thing, use **+ Object** and click it. Not yet tried on many real animal photos.

## Before that (Beta 12, colour rules)

- **New: Colour rules** at the top of the Colour grading panel (Develop). Choose a rule (opposites 180° apart, split opposites, neighbours, triangle, square or one colour), a base colour and how strong, and the shadow, midtone and highlight wheels are set to match in one step. Undo takes it back. Every wheel and slider still works by hand afterwards.

## Before that (Beta 11, People mask and a draggable split)

- **New: + People** (Masks panel). It finds the faces in the picture and outlines each whole person, not just the face, as one mask. The first time on a photo it takes about 45 seconds on an older laptop; after that it is quick. For an animal or anything else, use **+ Object** and click it.
- **Before and after (Split):** drag the divider on the photo itself. The arrow keys move it too.
- **Subject and Background masks keep more detail** (the selection is stored at 320 pixels instead of 128), so edges are less blocky. Older edits still open.

## Before that (Beta 10, safety and polish)

- **Safer imports.** A catalog from someone else can no longer bring in photos whose names point outside their folder, or files that are not pictures. Those are skipped and counted.
- **Safer updates.** The downloaded installer is checked again just before it runs.
- **Open in editor** only opens picture files.
- **Tighter page rules** inside the program, and device names such as CON or NUL are refused in look and profile imports.
- **The window remembers its size and position.**
- **The coffee and card buttons use line icons** instead of emoji.
- **One damaged photo no longer locks the catalog** until you restart.
- Updated parts with known fixes (serde_json, url, cookie and the web tooling).

## Before that (Beta 9, a fix for Beta 8)

- **Fixed: 100% zoom showed a black picture on a screen set to 125% or 150% scaling.** The window asked for was not a whole number of pixels, and the renderer read it as zero. Nothing else changed.

## Before that (Beta 8)

- **My style.** Press **My style** in Develop's Basic panel (or in Quick Develop for many photos) and the program chooses the sliders the way you usually would, learned from the photos you have already edited (it needs 15). It runs on your computer. It is a starting point, not a finished edit, and it only learns from the main sliders (tone, presence, colour), not crops, masks or spots. **Please tell us whether it feels like you.**
- **Paint over it to remove it.** In Retouch, with the Spot tool on Fill, drag across what you want gone and Fill circles are laid along the stroke (one step in History).
- **Looks from .cube files.** Develop > Look > **Add a look…** takes in a `.cube` colour table (the open format free look packs and other editors use) and puts it on last, with an amount slider.
- **Presets from Lightroom.** Presets panel > **Import** takes in `.xmp` and `.lrtemplate` presets (tone, presence, colour mixer and tone curve; the rest is left out).
- **Background work.** **Export in the background** and **Run in the background** (merges, AI Denoise) close the window and work while you keep editing; a tray at the bottom right shows progress. One job runs at a time.
- **A plain list of your catalog.** File > Catalogs > **Export a list…** writes a CSV of every photo with stars, flags, details, camera settings and keywords.
- **Stars and flags on the big picture** (single photo and Survey), also with the lights out.
- **Cat's eye and Swirly** bokeh shapes (the spots get narrower, or turn round the middle, towards the corners).
- **Culling remembers** what it measured, so scanning a shoot a second time is quick.
- Not in this build: stopping an export that has started, real shutter control for tethering (use the watched folder), learning crops and masks in My style.

## Before that (Beta 7)

- **Relight.** A new **Relight** tab adds up to four virtual lights after the photo was taken. Each has brightness (a negative one darkens), position, height, reach and colour. **Drag a light on the photo** to place it (or use the arrow keys when it is selected); the ring shows how far it reaches. **Measure depth** lets the light follow the shapes in the photo, with a **3D shape** slider. It shades the picture: it cannot make an object cast a shadow. It goes into exports.
- **Lens blur (fake bokeh).** In Develop > Masks, **Blur the background** finds the subject and blurs everything else. The blur can be a plain blur or the shape of a lens opening: round disc, soap bubble, ring, pentagon, hexagon, octagon, star or heart, with a **Highlight glow** slider that keeps bright points bright. The subject no longer leaves a pale halo in the blurred background. If the subject finder takes in something in the background (a big logo, say), that stays sharp; edit the mask to fix it.
- **16-bit export.** In Export, with the format set to PNG or TIFF, **Bits per colour** can be 16 bit. RAW photos are developed at full 16-bit depth. Turning, lens fixes, crop, size, colour and tone are made in 16 bits. Masks, Relight, detail, effects, sharpening, the watermark, AI Denoise and AI enlarging are made in 8 bits and only their change is added, so they can still show faint steps where they work. Files are twice the size.
- **Faster first use of the AI tools.** The depth and subject models start loading when you open the Relight tab or move to the Masks buttons, so the first press does not wait several seconds.
- **A "what computer you need" section** (above) with times measured on an old laptop.
- Not in that build: dragging a light is on the picture only at the fitted size (not at 100%), a 16-bit picture on screen.

## Before that (Beta 6)

- **Update box.** When a newer version is out, a box in the middle of the window offers **Update now** (downloads the installer, checks it, and starts it) or **Skip this update**. One-click update works on Windows; on Linux the box links to the download.
- **Smoother panning at 100%.** Dragging a photo zoomed to 1:1 was slow after edits; it now renders a larger area at once and moves freely.
- **Lens corrections from a database.** In Develop > Lens corrections, **Use the lens profile** finds your lens (1,579 lenses, 1,062 cameras, from the Lensfun project, CC BY-SA 3.0) from the camera and lens names in the file and corrects distortion, colour fringes and dark corners. I tested it on made-up pictures only, not yet on real lens photos: please try it and tell me if a lens is wrong or the correction looks off.
- **Camera profiles from DCP files.** Basic > Browse profiles now lists camera profiles (.dcp) made for your camera, with a search and **Open a .dcp file…**. The program ships none; it reads the ones other programs keep on your computer or ones you choose. I compared it on one Canon RAW only, and it is not matched to Lightroom's own render, so some colours may differ.
- **AI Denoise inside Develop.** A new **AI Denoise** slider in Detail > Noise reduction. The first pass takes a few seconds (up to about half a minute at 1:1 or in an export of a large photo), then the slider only blends. I have not tried it on many real high-ISO photos: please tell me how it looks.
- **Watermarks are kept in the program.** The logo you choose in Export is copied into the program's own folder, so it keeps working if you move or delete the original; **Use one kept earlier** brings back an older one and **Forget this one** removes it.
- **Buy the developer a coffee** opens the PayPal page in your browser (it was opening a folder window on Windows). Please check it.
- **Single keys in Develop:** **Q** spot removal, **M** linear gradient mask, **K** brush mask, **O** mask overlay (all can be changed in Preferences).
- **Cancel** for a long AI enlarge in Export (not tested by hand).
- Not in this build: 16-bit export.

## Before that (Beta 5)

- **Pay by card.** Next to "Buy the developer a coffee" (PayPal) there is now a **Pay by card** button, for people who have no PayPal. It opens a payment page in your web browser where you choose an amount (R20, R50, R100, R200 or your own, R10 to R5000) and pay by card through PayFast. You pay in rand; international cards work and your bank converts the amount. The program sends nothing, card details go only to PayFast, and giving is optional and buys nothing. Please try a small payment and tell me if anything fails.
- **Hide and resize the panels, like Lightroom.** **F7** hides or shows the left panel, **F8** the right panel, **F6** the filmstrip and **F5** the module bar (also in the View menu, which can hide every panel at once). A small tab at each window edge hides or shows its side panel. Drag the edge between a side panel and the picture to make the panel wider or narrower (200 to 520 pixels); double-click the edge, or press Home while it is selected, to put it back, and the arrow keys step it. The program remembers what you chose. Lightroom's Tab key is not used, because Tab moves between buttons for people who use the keyboard. Please try it in Library, Develop and Retouch and tell me if anything is cut off.
- Nothing else changed from Beta 4.

## Before that (Beta 4)

- **Highlights and Shadows now copy Lightroom Classic.** I measured what Lightroom Classic does with a test chart and two photographs (put through it at several slider values), and the sliders here now follow those measurements. On the photographs the result is within about 3 to 7 brightness levels (out of 255) of Lightroom's, with almost no tendency to be brighter or darker. Things that are different from Beta 3 and earlier, because that is what Lightroom does: Highlights also moves the midtones a little (a mid-grey by about 14 levels at -100, in proportion), Highlights -50 is half of -100, and the Shadows slider is much weaker for the same number (Shadows +50 gives about 40% of +100). The presets and Auto tone were adjusted so they look the same as before, so some slider numbers are higher (Open shadows now shows Shadows 100, for example). Lightroom also boosts fine texture in the areas it adjusts and treats large areas more strongly than small ones; this is not copied yet. Please compare a photo against Lightroom if you have it and tell me where it differs.

## Before that (Beta 3)

- **Highlights now only moves the bright tones.** In Beta 2 it also nudged mid-bright tones such as skin, so it felt like it was changing the whole picture. Now nothing below about 60% brightness moves at all, and the effect builds up through the bright tones (a window, a sky, a white shirt) and stays level to white. Please try it on a portrait with a bright window behind and tell me if the face stays put.

## Before that (Beta 2)

- **Highlights and Shadows feel more like Lightroom.** They were too sensitive: a small move did a lot. Now the first half of each slider does much less, and a full Highlights pull darkens the brightest tones by about a stop instead of nearly two. They also work from the brightness of the surrounding area, so a bright window or sky comes down as a whole and keeps its texture, with no glow around edges. The built-in presets and Auto tone were adjusted so they look the same as before; their slider numbers are higher because of that (Open shadows now shows Shadows 68, for example). Please try Highlights on a bright sky or window and tell me if it feels right, or still too strong or too weak.
- **Masks have an Amount slider** (0 to 100), like Lightroom's: how strongly the mask's adjustments apply. 100 is the full effect, and photos edited before Beta 2 keep 100.

## Before that (Beta 1)

- **This is Lucent Raw Beta 1.** The "test" numbers are finished: what was test 20 is the first beta, with the same features. Beta 2, 3 and so on will follow. The program's update notice understands the new names, but copies older than Beta 1 do not, so this one needs to be installed by hand.

- **Export > Social media > Optimise for.** Pick Instagram (portrait 4:5, square or landscape), Story/Reel/TikTok 9:16, Facebook or LinkedIn, X, or Pinterest and every photo comes out at exactly that size, as a high quality sRGB JPEG sharpened for the screen, with no camera details or place in the file. **Fit** chooses between filling the frame (the edges are cropped, from the middle) and keeping the whole photo (bars of a colour you choose). The preview shows the result. Please try a few photos in each shape and tell me if the crop cuts a face or the colours look different on your phone.
- **Import > Include photos in sub-folders.** On by default, as before. Untick it to bring in only the photos in the folder you chose. What you pick is remembered for next time.

## Before that (test 19)

- **Lucent Raw is free.** The 30 day trial and the licence key are gone: nothing is locked and no key is needed. (The trial and key code are still in the program, switched off.)
- **"Buy the developer a coffee"** button in the header and in Preferences under Licence. It opens a PayPal donation page in your web browser; the program sends nothing. Giving is optional and buys nothing. (The page is made from the developer's PayPal address, so please try it and tell me if PayPal says it cannot take a donation.)
- The terms and conditions and the privacy policy are updated for all of this.

## Before that (test 18)

- **The program now tells you when a newer version is out.** When it starts (and you are online) it asks GitHub for the list of releases and shows a small notice in the header if there is a newer one; pressing it opens the release page in your web browser. Nothing is downloaded or installed by itself, and nothing about you or your photos is sent. It can be switched off in Preferences > Updates, where there is also a Check now button. The privacy policy and terms describe it.
- **Preferences > About now shows the exact build** (for example 0.1.0-test18).
- **Security testing:** a damaged sidecar file could crash the program (a stack overflow); damaged sidecars are now refused. The local AI connection's export no longer accepts a network share or a relative folder. 120 deliberately damaged RAW and JPEG files, the picture protocol and the AI connection were also tested hard and held.

## Before that (test 17)

- **Pimples, moles and specks are now removed.** In test 16 spots on the cheeks were left in: a safety margin switched the retouch off over much of the lower face. Spots lighter, darker or redder than the skin right round them are healed, and each is filled with the grain of clean skin beside it, so it does not look smoothed over. Beads, lashes, lips and glasses are left alone.
- **Lips and brows:** a new panel in Retouch, Lip colour and Eyebrows. Auto retouch uses a little of both.
- **Auto tone looks at faces:** when there are people in the picture the exposure is nudged towards the faces (by at most 0.4 of a stop).

## Before that (test 16)

- **Retouch is rebuilt again, and this time checked on studio headshots.** The earlier version softened the picture: it erased eyelashes, faded glasses frames and beads, greyed the skin and left smudged patches. Now it works on brightness only, so colour and pores stay; it evens blotches instead of blurring; and it keeps well clear of lashes, brows, lips, hair, glasses and jewellery.
- **Blemishes and pimples:** only small, roundish, isolated spots are healed (not nostrils, folds or strands), and each is filled with the grain of the skin beside it.
- **New Finish sliders:** Skin highlights (brings out the light on the forehead, nose and cheekbones) and Skin texture (brings out the pores). Auto retouch uses both.
- **Faster:** about 3 to 4 seconds on a 6 megapixel headshot, plus about 4 seconds the first time a face is seen (it was about 20).
- **Terms and conditions** are in Preferences under About, with the privacy policy.

## Before that (test 15)

- **The program file is now called Lucent Raw.exe** (it was penumbra.exe, the old working name). If you installed an earlier test build, uninstall it first (Settings > Apps) so the old penumbra.exe is not left behind. Your photos and catalog are kept.
- **Retouch:** the face is now found by a face-parsing model, so skin, hair, eyes, lips and brows are told apart properly (not just by ovals). New sliders: Even tone (dodge and burn), Shine and Even colour. Body skin now covers the neck from the same model.
- **People masks** (Masks panel): Face skin, Hair, Eyes, Eyebrows, Lips, Teeth, Neck and Clothes.
- **Auto tone** now adds a little saturation too, so photos are not left flat.
- **Security:** the catalog database library was updated to fix a reported memory-exposure bug.
- Retouch with Body skin on takes a couple of seconds on a large photo.

## Before that (test 14)

- **Zoom** works again: at 100% the picture was drawn shifted off to one side, so you could not move around it. It now fills the view; drag it, use the mouse wheel or two-finger swipe to move.
- **Navigator:** a new panel under Presets (at the top in Retouch). A small picture with a frame on the part you are viewing: click it to zoom in there, drag the frame or use the arrow keys to move around.

## Before that (test 13)

- **Retouch** is rebuilt with frequency separation: it evens out tone and keeps the pores, so the picture no longer looks smeared or muddy. New sliders: Detail size, Amount, Texture.
- **Body skin:** a new slider in the Skin panel smooths the neck, shoulders and arms (skin of the face's colour below the chin; clothes and hair are left alone). Auto retouch uses it too.
- **Face finding** now also finds faces on their side or upside down, and faces cut by the edge of the frame, and says how each face is turned (for example "turned 25° left"). Finding faces takes about 2 seconds. A face in full profile that is also half out of the frame can still be missed.
- **Auto tone** no longer looks hazy and flat: it adds contrast and vibrance, sets the black and white points from the picture, and does not darken blown-out whites to grey.

## Before that (test 12)

- **Look:** the installer now shows the Lucent Raw logo and dark banner, and the program shows the banner while it starts.

## Before that (test 11)

- **Retouch** was making photos look bad. It now smooths blotches and keeps the pores, works on dark skin (before, it barely touched it), and no longer turns eyelids orange or paints white dots. A new **Auto retouch** button in the face selector finds the faces and gives them a light, natural retouch.
- **Highlights** no longer darken the whole picture when you pull them down.
- **Sliders** move at half speed when you drag them (a tenth with Shift held), and the handle no longer jumps to where you click.
- **Privacy policy** is now in Preferences, under About.

## Before that (test 10)

- **Auto tone now keeps the Standard look**: it corrects the exposure and gently rescues bright and dark parts, and no longer changes contrast, whites, blacks or colour strength.
- If the program closes by itself, send the file `crash.log` from the folder `%APPDATA%\app.penumbra.dev` (a closing without a message may leave no file; then say what you were doing).

## Before that (test 9)

- **B BOT** no longer gives two exposure suggestions that overwrite each other, and shows how the photo looks to most people (a score out of 10, a rough guide).
- **Retouch**: a Find faces button appears where the sliders ask for a face.

## Before that (test 8)

- **Fixed:** portrait photos from Canon cameras (CR2) came out sideways in Develop, Export and the AI tools. Photos in the Library grid, Compare and the Export size box also fitted badly; the type is smaller and the sliders have more room.
- **Find dust** was healing real detail (letters on a banner). It is stricter now, but still over-eager on busy photos; please check every spot it adds and delete the wrong ones. It works best on plain sky.
- **Tried on real Canon EOS 600D photos by the maker:** AI denoise, depth, subject, object, near, far and sky masks, face and eye finding, crop, Compare, Survey, Book, Print, Copy as DNG. Not tried on real hardware: printers, a second screen, a camera tethered.
- **AI Enlarge is about seven times faster** than before, and still slow: roughly 1.5 minutes for a 2048-pixel photo and ten minutes for a full 18 megapixel photo on the maker's computer. It shows its progress. Use Smooth when you cannot wait.

## Earlier (test 4)

Since test 3 (see the user guide, chapter 16 and 16b). Almost all of it is new and has only been tried with pretend data or made-up pictures, not on real photos, cameras, printers or screens, so please test it on your own files:

- **AI**: AI Denoise (Photo menu), + Object, + Near and + Far masks with a Lens blur slider, adaptive presets, Find dust, Find eyes. The AI models are inside the program (about 300 MB more), and run offline.
- **Merges and conversion**: Merge to HDR, Merge to panorama, Copy as DNG on import, DNG as an export format. DNG has never been run on a real RAW file here.
- **Print**: the Print tab, then Print… (try Microsoft Print to PDF first, then a real printer).
- **Library**: Compare (C), Survey (N), stacks (Ctrl+G, S), auto-stack, smart previews, export and import of another catalog, a watched folder (try it with your camera's own tether program, with the "show each new photo" tick).
- **Develop**: soft proofing (give it a printer profile), profiles, before and after (Y), the eye on each panel, a second window (Window menu: please try it on a second screen).
- **Export**: details written into the file; open the pictures after exporting.
- **Sidecars**: reading Lightroom's develop settings from its .xmp files.
## What to try

1. Import a folder of photos (include some RAW files from your own camera). Note which cameras open and which do not.
2. Rate, flag and keyword some photos; use the filter bar and the Edits filter.
3. Edit in Develop: the Basic sliders, tone curve, colour mixer, detail, crop (including a ratio of your own), masks and presets. Use the icon row at the top of the right-hand column, and hold Alt to see the number shortcuts.
4. Retouch: spots, red eye, portrait tools. Ask B BOT for a second opinion on a photo.
5. Export a few photos with a border and the camera settings caption, with different layouts and letter weights.
6. Back up the catalog and restore from the list.
7. Close and reopen the program: everything should be where you left it.

## What is not built yet (so you need not report it)

- No Map, Slideshow or Web modules.
- No shutter control for tethering (only the watched folder), no cloud or mobile sync.
- Camera profiles are read from DCP files you already have (none come with the program), and Adobe presets are not read. Lens profiles come from the Lensfun database.
- "Enlarge" has a smooth and an AI method; AI Denoise works on the 8-bit picture, not the RAW data.
- Only the single-letter keyboard shortcuts can be changed (Preferences > Keyboard shortcuts).
- Not built: a working colour space wider than sRGB (files can be tagged with a wider space, but edits are made in sRGB), 16-bit in the on-screen picture.
- Photos from a few cameras cannot be read (the program says so instead of guessing).

## When something goes wrong

Please tell us: what you did, what you expected, what happened, the camera or file type, and a screenshot if you can. The program keeps a log at `%APPDATA%\app.penumbra.dev\` (the folder name is the program's internal identifier). Do not send your photos unless asked.
