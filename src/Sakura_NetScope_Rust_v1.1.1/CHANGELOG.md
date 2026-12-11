## 1.1.1 (قانونِ مالکیت در فیلترها | The ownership in the filters)

- fa: فیلتر مالکیت اصلاح شد — فیلتر کپی‌ها و شورتکات‌ها در هر اپ ساکورا فقط AppID خودِ همان اپ را می‌شناسد (netscope)، نه واژهٔ خانوادگی «sakura»؛ بدین‌سان صفحهٔ حذف یک اپ دیگر هرگز فایل اپ دیگر را «کپی خودش» نمی‌داند و به‌روزرسانی یک اپ (مثلاً آپدیت netscope) هرگز کپی نصب‌شدهٔ اپ دیگر (مثلاً starter) را با خودش به سطل زباله نمی‌فرستد — گزارش میدانی همین باگ از سمت اپ خواهرخوانده بود
- en: the ownership filter was fixed — every Sakura app's copy and shortcut filters now know only that app's own AppID (netscope), never the family word "sakura"; one app's Uninstall page never lists a sibling product's file as its own copy again, and one app's update (a NetScope update, say) never trashes a sibling's installed copy (the Starter's, say) with it — the field report of this exact bug came from the sister app
- fa: چک زمان‌بندی‌شدهٔ به‌روزرسانی به‌جای «هیچ‌وقت» حالا به‌صورت دیفالت روزانه است — پاپ‌آپ «چه چیزهایی آپدیت شده» دیگر خاموشِ دیفالت نیست و به محض انتشار ریلیز تازه در ریپوی خانواده ظاهر می‌شود
- en: the scheduled update check now defaults to daily instead of never — the "what's been updated" popup is no longer off by default and appears as soon as a fresh release is published to the family repository

## 1.1.0 (ریپوی خانواده + قانون AppID + پوشهٔ agent | The family repository + the AppID law + the agent folder)

- fa: منبع به‌روزرسانی قانونی شد — دیفالت همهٔ اپ‌های ساکورا ریپوی مشترک cherryCTL/SakuraSmollApps را می‌پیماید و ریلیز اپ دیگر هرگز پنهان نمی‌ماند
- en: The update source became law — every Sakura app walks the shared cherryCTL/SakuraSmollApps release list by default, and a sibling app's release never masks ours
- fa: چک آپدیت از releases/latest به پیمایش لیست ریلیزها رسید — فقط ریلیزی مال ماست که فایلش AppID ما را داشته باشد (netscope)
- en: The check moved from releases/latest to walking the release list — a release is ours only when an asset carries our AppID (netscope)
- fa: قانون AppID — همهٔ شناسه‌های سیستمی (دسکتاپ، آیکون، کلاس پنجره، پوشهٔ تنظیمات) از ثابت‌های تک‌منبع Core مشتق و با تست قفل شدند
- en: The AppID law — every system identity (desktop entry, icon, window class, settings folder) derives from single-sourced Core constants, pinned by a test
- fa: تمیزکاری پوشهٔ agent — مستندات هوش مصنوعی کنار هم در agent/ با فقط یک بلوپرینت فعال (۴.۷.۰)؛ ریشه فقط README و CHANGELOG و جفت build را نگه می‌دارد
- en: The agent-folder cleanup — every AI document lives in agent/ with exactly one active Blueprint (4.7.0); the root keeps only README, CHANGELOG and the build pair

## 1.0.0 (نسخهٔ پایدار: ساکورا از آزمون بیرون آمد | The stable release: Sakura is out of its trial)

- fa: برنامه به نسخهٔ پایدار ۱.۰.۰ رسید — ساکورا دیگر نسخهٔ آزمایشی نیست
- en: The app reaches the stable 1.0.0 — Sakura is not a trial version any more
- fa: این پروژه آزمونِ کاملِ بلوپرینت خانوادهٔ ساکورا بود و حالا الگوی ساخت همهٔ اپ‌های بعدی با این استایل است
- en: This project was the Sakura family blueprint's proving ground and is now the template for every future app built in this style
- fa: همهٔ چیزهایی که در صد و هشت نسخهٔ آزمایشی ساخته شد در این نسخهٔ نهایی و پایدار جمع شد
- en: Everything built across the one hundred and eight trial releases comes together in this final, stable version

## 0.9.108 (شفافیت اکوا برگشت + خروجی تک‌فایلی ویندوز + اسکرول دیاگنوستیک | The translucent Aqua back, the one-file Windows exe, the diagnostics scroll)

- fa: متریال اکوا دوباره شفاف شد — آبشار پس‌زمینه مثل قبل (و مثل ایرو) از داخل جزیره‌ها و دکمه‌ها رد می‌شود و رفع لایه‌بندی نسخهٔ قبل (ذرات زیر پنل‌ها) دست‌نخورده ماند
- en: The Aqua material is translucent again — the background waterfall passes through the islands and buttons like before (and like Aero), while the previous version's layering fix (particles under the panels) stays untouched
- fa: «بکاپ این نسخه» فقط فایل AppImage را به دسکتاپ می‌برد — باینری‌های آزاد TUI و GUI دیگر بکاپ نمی‌شوند
- en: "Backup this version" cuts ONLY the AppImage file to the Desktop — loose TUI/GUI binaries are never backed up any more
- fa: خروجی ویندوز شد یک فایل exe خالی و تکی (فقط GUI) بدون پوشه، زیپ و DLL — لودر WebView2 داخل خود فایل لینک می‌شود
- en: The Windows output is ONE bare portable exe (GUI only) with no folder, zip or DLL — the WebView2 loader is linked inside the file
- fa: نسخهٔ مک حذف شد و بیلد ویندوز دیگر سؤال‌های AppImage (نیتیو/پرتابل و انتخاب فرانت‌اند) را نمی‌پرسد
- en: The macOS build is retired, and a Windows build no longer asks the AppImage questions (native/portable, frontend variant)
- fa: بخش diagnostics صفحهٔ About در TUI اسکرول (j/k) گرفت و روی ترمینال عریض دو ستونه نمایش داده می‌شود
- en: The TUI About page's diagnostics island scrolls (j/k) and lays out in two columns on a wide terminal

## 0.9.107 (آبنمای اکوای تمام‌مات + لایه‌بندیِ درستِ آب‌وهوا + خروجی ویندوز از خود build.sh | The solid-enamel Aqua, the waterfall behind the pages again, the Windows zip from build.sh itself)

- fa: ریشهٔ اصلی مشکل پیدا و رفع شد — پینِ لایه‌بندیِ نسخهٔ 0.9.103 (z-index ذرات) روی پنل محتوا مهار نشده بود و دانه‌ها و قطره‌ها روی خودِ جزیره‌ها و دکمه‌ها و ردیف‌ها رسم می‌شدند، طوری که انگار پنل‌ها شفافند («انگار جزیره‌ها پس‌زمینهٔ شفاف دارن که میشه دید انیمیشن رو داخلشون»؛ روی متریال پیش‌فرضِ تمام‌مات کاملاً لو می‌رفت) — لایهٔ انیمیشنِ محتوا حالا خودش با z-index: 0 یک بافتِ لایه‌بندی می‌سازد و کل صحنهٔ آب‌وهوا (ذره‌ها، برفِ نشسته، صاعقه) داخلش می‌ماند؛ ترتیبِ درختِ DOM مثل قبل پنل‌ها را روی آبشار نگه می‌دارد و انیمیشن فقط در فضای خالی بین آیتم‌ها و داخل جزیرهٔ سایدبار (طراحیِ تأییدشده) دیده می‌شود
- en: The root cause is found and fixed — the v0.9.103 layer pin (the particles' z-index) was never contained on the content panel, so the flakes and droplets painted OVER the islands, buttons and rows themselves, reading exactly like see-through panels (the field report: "the islands seem to have transparent backgrounds so you can see the animation inside them" — obvious under the fully opaque Default material); the content animation layer now carries z-index: 0, its own stacking context holding the whole weather scene (the particles, the settled bank, the lightning) INSIDE, while DOM tree order keeps the panels on the waterfall exactly as before and the animation shows only in the empty space between items and inside the sidebar island's own approved frame
- fa: زیر متریال اکوا (پیش‌فرض کارخانه) دیگر هیچ سطحی شفاف نیست — پنل‌ها، جزیره‌ها، منوها، فیلدها و حالت‌های هاور/انتخاب همگی کاملاً مات شدند و انیمیشن پس‌زمینه فقط در فضای خالی بین آیتم‌ها دیده می‌شود، نه داخل خودشان («دکمه‌ها منوها و اینجور چیزا نباید شفاف باشن و انیمیشن داخلشون دیده بشه»)؛ عمقِ متریال حالا از گرادیان‌ها و برقِ لعاب می‌آید، نه از دید-through — دو متریال دیگر (پیش‌فرض و ایرو) دست‌نخورده ماندند
- en: Under the Aqua material (the factory default) no surface is translucent any more — the panels, the islands, the menus, the fields and the hover/selected states are all fully opaque, so the background animation shows only in the empty space between items, never inside them (the field report: "buttons and menus must not be transparent with the animation visible inside"); the material's depth now comes from its gradients and its gloss alone, never from see-through — the other two materials (Default and Aero) are untouched
- fa: خروجی ویندوز حالا از خود build.sh ساخته می‌شود — «./build.sh --windows» (یا «--platform windows-zip») روی لینوکس از طریق llvm-mingw که یک بار در انبار ابزارها دانلود می‌شود کراس‌کامپایل می‌گیرد و زیپ پرتابل ویندوز (سه فایل exe به‌همراه WebView2Loader.dll و راهنمای دوزبانه) را روی دسکتاپ و در dist می‌گذارد؛ روی خود ویندوز (CI) هم بیلد نیتیو می‌گیرد؛ «--platform macos-app» هم بستهٔ .app مک را روی خود مک می‌سازد و کارهای CI که از قبل منتظر همین پرچم‌ها بودند حالا واقعاً کار می‌کنند
- en: The Windows output now builds from build.sh itself — "./build.sh --windows" (or "--platform windows-zip") cross-compiles on Linux through an llvm-mingw toolchain the tool shed fetches ONCE, and lands the portable Windows zip (the three exes plus WebView2Loader.dll and a bilingual README) on the Desktop and in dist/; on a Windows host (CI) it builds natively; "--platform macos-app" assembles the macOS .app bundle on a Mac, so the release workflow's platform jobs that already call these flags now actually work
- fa: رابط گرافیکی روی ویندوز بدون پنجرهٔ کنسول اضافه باز می‌شود — باینری رابط در نسخهٔ release زیرسیستم windows می‌گیرد؛ لانچر و رابط ترمینال که خروجی کنسول دارند دست‌نخورده ماندند
- en: The GUI opens on Windows without a stray console window — the release GUI binary takes the windows subsystem; the launcher and the terminal interface, whose console output matters, stay console binaries
- fa: یک تست قراردادی جدید کل خانوادهٔ سطوح اکوا را در هر تم، هر ظاهر و هر درصد شفافیت روی ماتِ کامل پین می‌کند تا هیچ بازگشتِ شفافیتی ممکن نباشد
- en: A new contract test pins the whole Aqua surface family fully opaque at every theme, appearance and transparency, so no translucency regression can ever land quietly

## 0.9.106 (برفِ جمع‌شده فقط در پنل کنار + آسمونِ تندتر و پرتر + بهینه‌سازی | The side panel's own snowbank, the faster fuller skies, the optimization pass)

- fa: آپدیت قبلی کامل لغو شد و درخت برنامه به نسخهٔ 0.9.104 برگشت — لایهٔ تمام‌صفحه‌ای که لایه‌بندیِ «پس زمینه، انیمیشن، آیتم‌ها» را بهم ریخته بود کلاً حذف شد و انیمیشن دوباره پشت دکمه‌ها و آیتم‌های هر دو پنل پلی می‌شود
- en: The previous update is rolled back wholesale and the tree returns to the 0.9.104 baseline — the whole-window layer that broke the BACKGROUND → ANIMATION → ITEMS stacking is gone, and the waterfall plays behind every panel's buttons and items again
- fa: برفِ جمع‌شده حالا فقط داخل پنل کنار (جزیرهٔ سایدبار) می‌نشیند و همان‌جا انباشته می‌شود و ذوب می‌شود؛ دانه‌های پنل محتوا هنوز روی زمین همان پنل فرود می‌آیند اما دیگر آنجا انباشته نمی‌شوند
- en: The collected snowbank now settles ONLY inside the side panel's island (gathering there, piling there, melting there); the content panel's flakes still land on its own floor but never gather into a drift
- fa: سرعت باریدن باران و برف در همهٔ حالت‌ها دقیقاً ۳۵ درصد بیشتر شد و تعداد قطره‌ها و دانه‌های روی صفحه هم ۳۵ درصد پرتر شد
- en: The rain and the snow fall exactly 35% faster in every mood, and the on-screen droplet and flake count reads 35% fuller (the volume lift compensates the faster members' shorter lives)
- fa: موتور انیمیشن بهینه‌تر و درست‌تر شد — حلقهٔ تیک دیگر اسنپ‌شاتِ کنترل را clone نمی‌کند، رندر لیست کامل span ها را بازسازی نمی‌کند، نوشتن‌های DOM روی پنجرهٔ ۱۰۰ میلی‌ثانیه‌ای batch می‌شوند و باگ قدیمیِ گردشدنِ فاصله‌های زیرِ یک تیک در اسپاون (که بخشی از تراکمِ طراحی‌شده را می‌خورد) رفع شد
- en: The animation engine runs leaner and truer — the tick loop borrows its control snapshot instead of cloning it, the render no longer rebuilds the whole span list, the DOM writes coalesce into one batch per 100 ms window, and the long-standing sub-tick spawn-interval rounding bug (which silently ate part of every designed downpour's cadence) is fixed
- fa: باگ بازگشتِ پیش‌فرض «متریال اکوا» برطرف شد — درخت بازیابی‌شده به اشتباه به نسخهٔ قدیمی برگشته بود و پیش‌فرض را از دست داده بود
- en: The lost Material Aqua default is restored — the silently rolled-back tree had been shipping the old Default material against the 0.9.103 release note

## 0.9.104 (جوهرِ آب‌وهواییِ از تم + صاعقهٔ مرئی در روشن | The weather ink from the theme, the bolt that shows in the light)

- fa: رنگ‌های آب‌وهوا کلاً به سیستم تم وصل شد — دیگر هیچ رنگی در CSS حساب نمی‌شود؛ جوهرِ برف و صاعقه در راست از توکن‌های خودِ تم ساخته و داخل هر ذره پخته می‌شود، همان دستورِ گلبرگ‌ها
- en: The weather colours are wired to the theme system outright — no colour arithmetic in the CSS any more; the snow/bolt ink is derived in Rust from the theme's own tokens and baked into every particle, the blossoms' own recipe
- fa: برف در تم سفید بالاخره مرئی شد — جوهرش از متنِ خودِ تم می‌آید (که رزولور تضمینش می‌کند) پس در تم تاریک سفیدِ همیشگی می‌ماند و در تم روشن به خاکستریِ تیرهٔ خوانا تبدیل می‌شود؛ دیگر هیچ تمی نمی‌تواند برف را نامرئی کند
- en: The snow finally shows in the white theme — its ink comes from the theme's own text colour (contrast-guaranteed by the resolver): the dark themes keep their familiar white, the light themes get a readable deep slate; no theme can ever blank the snow again
- fa: صاعقهٔ طوفان هم از همین جوهر می‌آید — رعدِ سفیدِ ثابت در تم روشن نامرئی بود؛ حالا در تاریک سفیدِ داغ می‌ماند و در روشن به ضربهٔ تیرهٔ خوانا تبدیل می‌شود و درخششِ آسمان هم رنگِ تم را می‌گیرد
- en: The storm's bolt rides the same ink — the fixed white bolt was invisible on a light theme; it stays white-hot in dark and turns into a readable deep strike in light, and the sky flash picks up the theme's own hue too
- fa: باران از قبل روی پالتِ تم سوار بود و همان‌جا می‌ماند — رگه‌ها و موج‌ها رنگ‌شان را از تنوع‌های رنگیِ خودِ تم می‌گیرند که رزولور کنتراست‌شان را تضمین کرده
- en: The rain was already riding the theme's palette and stays there — the streaks and ripples draw their colour from the theme's own contrast-resolved accent variations
- fa: درختِ ناقص‌شده دوباره بازسازی شد — فایل shell.rs به نسخهٔ قدیمی برگشته بود (بدون رندر بارش/برف/صاعقه) و از روی تحویل قبلی بایت‌به‌بایت برگشت
- en: The partially-reverted tree was rebuilt again — shell.rs had rolled back to an old version (without the rain/snow/bolt rendering) and was restored byte-for-byte from the previous delivery

## 0.9.103 (فرود روی بانک برفی + برفِ مرئی در تم روشن + دیفالتِ اکوا | The landing on the bank, the snow that shows in the light, the Aqua default)

- fa: دانه‌های برف حالا روی خودِ تیکهٔ برفیِ پایین صفحه می‌نشینند و هر فرود، برفِ نشسته را کمی عمیق‌تر و پُرتر می‌کند
- en: Snowflakes now land ON the settled bank at the bottom, and every landing piles it a little deeper and fuller
- fa: باگ کات‌شدن برف‌ها برطرف شد — قطره‌ها و دانه‌ها همیشه بالای لایهٔ برفِ نشسته رسم می‌شوند و دیگر رسیدن به آن سایه ناگهانی قطع نمی‌شوند؛ رنگ تیکه هم برفِ تمیزتری شد
- en: The sudden cut-off is fixed — the drops and flakes always paint ABOVE the settled bank (never cut at its shadow again), and the bank's face is cleaner snow now
- fa: برف در تم‌های روشن مرئی شد — رنگش از تم پیروی می‌کند: در تم تاریک سفید می‌ماند و در تم روشن خاکستریِ آبیِ ملایم می‌شود
- en: The snow is visible in the light themes now — its colour follows the theme: white stays white in dark, a soft cool grey in light
- fa: تنظیمات دیفالت از این نسخه: انیمیشن پس‌زمینه گلبرگ، سبک متریال اکوا و سبک کنترل نرمال
- en: The defaults from this release: petals background animation, Material Aqua style, and the normal control style
- fa: باگ بیلد سورس برطرف شد — درخت ناقص‌شده (۴۰ فایل گم‌شده و ده‌ها فایل برگشته به نسخه‌های قدیمی) از روی تحویل قبلی بایت‌به‌بایت بازسازی شد
- en: The source build is fixed — the partially-reverted tree (40 lost files and dozens rolled back to old versions) is rebuilt byte-for-byte from the previous delivery

## 0.9.102 (آسمون پرتر + اسپاون فقط از بالا + فرود بی‌ترمز | The fuller skies, the top-only entry, the unbraked landing)

- fa: حجم باران و برف در هر سه حالت (اروم، متعادل، طوفانی) دقیقاً دو برابر شد
- en: The rain and snow volume doubled EXACTLY in all three moods (calm, balanced, stormy)
- fa: اسپاون باران و برف حالا همیشه از بالاترین نقطهٔ برنامه است — فیدِ ورود هر عضو یک پنجرهٔ زمانی ثابت شد (نه سهمی از مسیر) و برگشتن از مخفی/مینیمایز دیگر قطره‌ها را وسط صفحه ظاهر نمی‌کند؛ سیل از بالا دوباره پر می‌شود
- en: Rain and snow now ALWAYS enter from the very top — each member's entry fade is a fixed-time window (no longer a share of the fall), and a surface returning from hidden/minimised no longer pops frozen drops back in mid-screen; the stream refills from above
- fa: ترمزِ قبل از ایمپکت برداشته شد — نقطهٔ فرود دقیقاً روی وِی‌پوینت نشست، شکلِ کندشوندهٔ برف (SoftSine) بازنشسته شد و قطره با تمام سرعتش به زمین می‌رسد، درجا ناپدید می‌شود و بعد موجِ ایمپکت پخش می‌شود؛ برف هم همینطور، فقط با ذوبِ کمی نرم‌تر
- en: The pre-impact brake is gone — the landing point now sits exactly ON its waypoint, the snow's end-decelerating easing (SoftSine) is retired, and a drop reaches the ground at FULL speed, vanishes on the spot, then the impact ripple plays; the snowflake lands the same way, just with a slightly softer melt
- fa: سرعتِ خودِ انیمیشن ایمپکت دست نخورد — موج باران و پُفِ برف دقیقاً همان سرعتِ تأییدشدهٔ نسخهٔ قبل را نگه دارند
- en: The impact animations' own speed is untouched — the rain ripple and the snow bloom keep exactly their previously approved timing

## 0.9.101 (زمینِ آب‌وهوا + ایمپکتِ سریع‌تر | The Weather's Ground + the Faster Impact)

- fa: انیمیشنِ ایمپکت باران و برف ۲۰ درصد سریع‌تر شد — سرعتِ سقوط خودِ قطره‌ها دست‌نخورده ماند
- en: The rain and snow impact animations run 20% faster — the drops' own fall speed stays untouched
- fa: پایینِ برنامه «زمین» شد — یک‌پنجمِ پایین هر سطح؛ قطره‌ها و دانه‌های برف هر جایی از این زمین فرود می‌آیند، نه فقط لبهٔ پایین
- en: The bottom fifth of every surface is now "ground" — drops and snowflakes land anywhere on it, not only on the bottom edge
- fa: زمین از ارتفاعِ زندهٔ پنجره حساب می‌شود، پس با ریسایزِ برنامه به‌هم نمی‌ریزد
- en: The ground derives from the window's live height, so resizing the app never breaks the landings

## 0.9.100 (آسمان زندهٔ سه‌حالته + ایمپکت باران و برف | The three-mood living sky + the rain and snow impact)

- fa: خانوادهٔ «گربه‌ها» به‌طور کامل بازنشسته شد — انیمیشن، کل کد و همهٔ استایل‌هایش پاک شدند و انتخاب ذخیره‌شدهٔ «cats» حالا به گلبرگ‌ها برمی‌گردد
- en: The "Cats" family is RETIRED outright: the animation, its whole code and all its styles are gone, and a stored "cats" choice now folds back onto the blossoms
- fa: باران و برف آسمانِ زندهٔ خودشان را گرفتند: سه حالت — اروم و دل‌انگیز (حجم کم، همون سرعت همیشگی، برای برف چرخش‌های ملایم و ریلکس)، متعادل (میانهٔ اروم و طوفانی) و طوفانی — که هر ۷ تا ۱۳ دقیقه (رندوم، حدود «هر ۱۰ دقیقه»ی خودتان) عوض می‌شوند
- en: The rain and the snow gained their LIVING SKY: three moods — CALM (low volume, the same fall speed, gentle relaxing spins for the snow), BALANCED (between calm and storm) and STORMY — re-rolled every 7–13 minutes (random, around your own "every 10 minutes")
- fa: آسمان یکی و مشترک است: هر دو سطح برنامه (سایدبار و پنل) همیشه یک هوا را می‌بینند — سمت باران در حالت طوفانی با بادهای تند و سریع چپ و راست عوض می‌شود و گاهی رعد و برق رندوم می‌زند
- en: The sky is ONE SHARED SKY: both surfaces (the sidebar and the content panel) always fly the same weather — the storm leans the whole rain stream left and right with quick strong gusts, and draws the occasional random thunder+lightning
- fa: طوفانِ برف واقعی است: دانه‌ها سریع‌تر و یک‌ورده بزرگ‌تر می‌بارند، حدود یک‌پنجم باریدن‌ها قطرهٔ بارانِ همراه است و پایین برنامه یک‌مرتب برف نشسته می‌شود — کف برفی که با تمام شدن طوفان آرام آرام ذوب می‌شود
- en: The SNOWSTORM is real: faster, noticeably bigger flakes, about one draw in five is a mixed-in rain droplet, and a SNOWBANK settles at the bottom of the surface — melting gently away once the storm passes
- fa: باران و برف بالاخره «فرود» دارند: قطره‌ها به کف می‌خورند و به یک موج کوچکِ پهن‌شونده می‌ترکند، دانه‌های برف نرم فرود می‌آیند و در یک پفِ ظریف نشسته می‌شوند — دیگر هیچ‌کدام بی‌صدا از پایین صفحه رد نمی‌شوند
- en: The rain and the snow finally LAND: droplets hit the floor and burst into a small expanding ripple, snowflakes settle softly into a gentle bloom (neither slips silently past the bottom of the screen anymore)

## 0.9.99 (کلونی گربه‌ها + آب‌وهوای زنده | The cat colony & the living weather)

- fa: خانوادهٔ گربه‌ها به یک «کلونی همیشگی» تبدیل شد — گربه‌ها یکی‌یکی پذیرفته می‌شوند و هر کدام هویتش را یک بار قرعه می‌زنند و برای همیشه نگه می‌دارند: رنگ (دیگه عوض نمی‌شه)، اندازه و شخصیت (تنبل، ریکس، کنجکاو، بازیگوش، ترسو)
- en: The cats family became a PERENNIAL COLONY — cats are adopted one by one, each drawing its identity once and keeping it for life: colour (never re-rolled), size and temperament (lazy, chill, curious, playful, skittish)
- fa: گربه‌ها حالو واقعی دارند: چهار دست و پا راه می‌روند و می‌دوند، می‌نشینند، پایین لای‌لای خواب می‌شوند (با zzz شناور)، می‌غلتند و زوم می‌زنند، از دیوارها بالا می‌روند و می‌پرند پایین — و گربه‌های شناور جدایند: دست‌وپای باز، عین یه ستارهٔ چهارپر که آروم توی فضا می‌چرخه
- en: The cats LIVE: they walk and run on all fours, sit, sleep curled with floating zzz, roll over and zoom, climb the walls and leap back down — and the FLOATING ones are their own thing: paws spread wide, a four-pointed star slowly spinning in space
- fa: سر گربه‌ها گاهی به سمت موس برمی‌گردد (کنجکاوها بیشتر، ترسوها از موس می‌گریزند) و می‌شود نازشان کرد — موس را روی سرشان بکشید: چشم‌هایشان بسته می‌شود، تند دم می‌زنند، خرخر می‌کنند و قلب بالای سرشان می‌پرد
- en: The cats' heads sometimes turn to follow the cursor (the curious often; the skittish bolt from it) and you can PAT them — drag the pointer over a head: eyes squint shut, the tail swishes, the body purrs and a heart floats up
- fa: باران آب‌وهوای زنده گرفت: هر ۸ تا ۱۴ دقیقه باد جهت باران را چپ یا راست می‌کند و حجم ریزش بین کم و زیاد نفس می‌کشد؛ حجم کلی هم بیشتر شد تا واقعاً باران خوانده شود؛ برف هم پرتر شد و رندوم‌تر — سرعت فرود و چرخش هر دانه رندوم است (معمولاً آروم) و گلوله‌ها کوچک‌تر و کم‌رنگ‌تر شدند تا واقعاً برف بیاید
- en: The rain gained LIVING WEATHER: every 8–14 minutes a wind leans the whole stream left or right, and the shower volume breathes between light and heavy (the overall stream is fuller now, a real shower); the snow is denser and more random — each flake draws its own fall speed and spin (usually calm) and the flakes are smaller and paler, real snowfall now

## 0.9.98 (خانوادهٔ گربه‌ها | The cats family arrives)
- fa: انیمیشن «گربه‌ها» به پس‌زمینه اضافه شد — سیلوئت‌های کوچک و تنبل که آروم و کم‌تعداد پایین می‌آیند، با یک تکیهٔ ملایم که موقع فرود صاف می‌شود (گربه همیشه روی پا می‌افتد) و دمی که گاهی تکان می‌خورد؛ کم‌تر از گلبرگ‌ها حضور دارند چون جذابیتشان در دیده‌شدن است نه شلوغی
- en: The "Cats" background animation arrives — lazy little silhouettes drifting down sparsely, with a soft lean that straightens by the landing (a cat always lands on its feet) and an occasional tail flick; they fly below the blossom baseline on purpose, because the charm is the sighting, not the swarm
- fa: گربه‌ها اولین خانواده‌ای هستند که کاملاً از روی همان دستورالعمل شش‌مرحله‌ای مستند اضافه شدند — فقط شش نقطهٔ مشخص تغییر کرد و هیچ چیز دیگر جابه‌جا نشد
- en: The cats are the first family added purely through the documented six-touch-point recipe — exactly the six named points changed, nothing else moved

## 0.9.97 (باران و برف + پاکسازی باگ‌های ترمینال | Rain & snow, plus the terminal's bug sweep)

- fa: دو انیمیشن جدید «باران» و «برف» به پس‌زمینه اضافه شد — باران بسته به ساعت روز آرام یا شدید می‌بارید و شب‌ها گاهی رعد و برق می‌زند (حدود ۱ درصد)، برف هم آروم و آرامش‌بخش است
- en: Two new background animations — "Rain" and "Snow": the rain's calm and intensity follow the hour of the day with a rare night lightning flash (about 1%), and the snow drifts calm and peaceful
- fa: اضافه کردن انیمیشن جدید حالا یک دستورالعمل شش‌مرحله‌ای مستند است — هر خانوادهٔ تازه (مثل cats برای بعداً) فقط شش نقطهٔ مشخص را تغییر می‌دهد و چیزی دیگر جابه‌جا نمی‌شود
- en: Adding a new animation is a documented six-touch-point recipe now — a future family (cats, one day) drops in without touching anything else
- fa: باگ دوبار اجرا شدن حذف برنامه در TUI برطرف شد — برگشتن به صفحه وسط پاک‌سازی دیگر اجازهٔ اجرای دومی نمی‌دهد و دکمهٔ Cancel موقع کار قفل می‌شود
- en: The TUI uninstall double-run race is fixed — re-entering the page mid-clean can never start a second removal, and Cancel locks while a run is on
- fa: سیستم آپدیت TUI دقیقاً به قوانین نسخهٔ گرافیکی رسید — چکِ بسته‌شده دیگر چیزی پارک نمی‌کند، نسخهٔ جایگزین‌شده درست گزارش می‌شود و پیام آپدیت وسط کار هم دیده می‌ماند
- en: The TUI's update system now follows the GUI's exact rules — a dismissed check stays dismissed, the replaced version is reported correctly, and the offer stays visible while the update runs
- fa: دروازهٔ ستاپ دیگر با Esc رد نمی‌شود و هشدارهای کامپایل هم پاک شدند — تست‌های ترمینال روی سیستمی که برنامه نصب است هم درست پاس می‌شوند
- en: The setup gate can no longer be Esc'd past, and the compiler warnings are gone — the terminal tests now pass on a machine with the app installed too

## 0.9.96 (تشخیص نوع کامپایل + ستاپ بعد از حذف + انتخاب پوشه در ترمینال | The build answers, uninstall re-arms setup, the terminal picks its folder)

- fa: وقتی برنامه فقط GUI یا فقط TUI کامپایل شده باشد، گذینهٔ «Default interface» دیگر در ستاپ نمایش داده نمی‌شود — تشخیص کامپایل کامل/تکی حالا در هستهٔ مشترک است و مقدار ذخیره‌شدهٔ قدیمی هم موقع خواندن درست می‌شود
- en: A GUI-only or TUI-only build no longer offers the "Default interface" choice on either setup page — the complete/single-compile detection now lives in the shared core, and a stale saved value is repaired on load
- fa: حذف کردن برنامه دوباره دروازهٔ ستاپ را مسلح می‌کند — وقتی ردپای نصب (کپی، باینری، لانچر، شورتکات، آیکون، دستور PATH) پاک شود و چیزی نصب نماند، رکورد ستاپ و نشانگر لایو پاک می‌شوند تا اجرای بعدی مثل اولین اجرا ستاپ را باز کند؛ پاک کردن صرف داده‌ها (تنظیمات/کش) هرگز این کار را نمی‌کند
- en: Uninstalling re-arms the setup gate — when the install footprint (the copy, binary, launcher, shortcut, icon, PATH command) is removed and nothing installed survives, the setup record and the live marker are cleared so the next run opens setup like a first run; a data-only clean (settings/cache) never does
- fa: انتخاب پوشهٔ نصب در TUI دروازهٔ خودش را روی ردیف گرفت — حلقهٔ پوشه حالا «~/Applications → ~/AppImages → انتخاب پوشهٔ نصب…» را نشان می‌دهد و با Space/Enter روی همان گذینه پرامپت مسیر باز می‌شود؛ مسیر تایپ‌شده با ~ هم مثل انتخاب‌گر گرافیکی به مسیر کامل باز می‌شود
- en: The TUI's install-folder choice got its own visible door — the folder ring now reads `~/Applications → ~/AppImages → Choose installation folder…`, Space/Enter parked there opens the path prompt, and a typed `~/…` path expands to the absolute folder exactly like the GUI's native picker
- fa: فیلدهای متنی حروف تکراری را نمی‌خورند — گیتِ تکرار کلید (برای کلیدهای نگه‌داشته‌شده) حرف دومِ تایپ‌شدهٔ سریع را هم می‌بلعید؛ حالا وقتی یک فیلد متنی فوکوس دارد فقط کلیدهای ناوبری ریتم تکرار را نگه می‌دارند و هر حرف تازه مستقیم به فیلد می‌رود؛ پرامپت پوشهٔ نصب هم فیلد متنی واقعی شد (تایپ q در مسیر دیگر برنامه را نمی‌بندد)
- en: Text fields no longer eat fast double letters — the key-repeat gate (built for held keys) was swallowing the second letter of a fast double press; while a text field owns focus only the navigation family keeps the held-key rhythm and every character goes straight to the field. The install-folder prompt is a real text surface now too (typing a `q` in a path no longer quits the app)

## 0.9.95 (ستاپ به عنوان دروازهٔ اولین اجرا | Setup becomes the first-run gate)

- fa: گذینهٔ setup از صفحهٔ About پاک شد — ستاپ دیگر یک گذینهٔ منو نیست
- en: The setup entry left the About page — setup is no longer a menu option
- fa: ستاپ حالا وقتی اجرا می‌شود که برنامه روی سیستم کاربر نصب نباشد
- en: Setup now runs when the program is not installed on the user's machine
- fa: پایین ستاپ جفت دکمهٔ Install / Live نشست: Install صفحهٔ نصب را باز می‌کند و Live بدون نصب وارد برنامه می‌شود
- en: Setup closes with the Install / Live pair: Install opens the install page and Live enters the app without installing
- fa: انتخاب Live به خاطر سپرده می‌شود و در اجراهای بعدی این صفحه نمی‌آید
- en: The Live choice is remembered, so later launches skip the gate

## 0.9.94 (کنسل و تایید در هر سه صفحه | Cancel & Confirm on every lifecycle page)

- fa: کلید Space روی صفحه‌های setup و install و uninstall گزینه‌ها را روشن و خاموش می‌کند — قبلاً اصلاً کار نمی‌کرد
- en: The spacebar toggles the options on the setup, install and uninstall pages — it never worked before
- fa: Enter دیگر نصب یا حذف را همان لحظه اجرا نمی‌کند؛ مثل Space فقط گزینه را عوض می‌کند
- en: Enter no longer runs the install or the clean on the spot; like Space it only changes the option
- fa: پایین هر سه صفحه جفت دکمهٔ Cancel / Confirm نشست؛ عملیات فقط با تایید اجرا می‌شود و Cancel به‌صورت پیش‌فرض فعال است
- en: Every one of the three pages closes with the Cancel / Confirm pair; the action runs only through Confirm, and Cancel is armed by default

## 0.9.93 (صفحه‌های setup و install و uninstall در TUI | The Setup, Install and Uninstall pages arrive in the terminal)

- fa: صفحه‌های setup و install و uninstall مثل GUI به TUI آمدند: setup با ستون‌های نیازمندی‌ها و انتخاب‌های مشترک (Theme و Default interface) و دکمه‌های Install/Start؛ install با چک‌باکس‌های دیالوگ GUI (کپی + پوشه، لانچر، شورتکات، PATH، trash و بازهٔ بروزرسانی)؛ uninstall با انتخاب تک‌تک آیتم‌ها، اندازه‌ها و کلید بکاپ — ردیف دکمه‌های About هم شد «Setup · Install · Uninstall · Glossary · Switch to GUI»
- en: The setup, install and uninstall pages arrived in the TUI like the GUI's: setup with the requirement columns, the SHARED choices (Theme and Default interface — the GUI-only language/material/animation settings never port) and the Install/Start pair; install with the GUI dialog's own checkboxes (copy + folder, launcher, shortcut, PATH, tidy-up and the update interval); uninstall with per-item selection, sizes and the backup switch — the About row reads `Setup · Install · Uninstall · Glossary · Switch to GUI`
- fa: تنظیمات TUI دقیقا مثل GUI سه تب شد (Personalization با ردیف‌های صدا، Monitoring و VPN) — دسته‌های scanning و security پاک شدند
- en: The TUI settings mirror the GUI's own three tabs (Personalization with the Sound rows, Monitoring, VPN) — the scanning and security categories are gone
- fa: بخش سکیوریتی مثل GUI به خود صفحهٔ ssh آمد به صورت منوی advanced: کلید بکاپ SSH، بررسی امنیتی، بررسی با sudo، اعمال پیکربندی امن + جدول تنظیمات مؤثر
- en: The security section moved into the SSH page itself as an Advanced menu, like the GUI: the SSH key-backup switch, the security audit, the privileged audit, the safe baseline and the effective-settings table
- fa: جزیرهٔ stats وقتی جا زیاد است دو ردیفه نشان داده می‌شود (نه ۵ ردیفه) و فقط وقتی جا کم است تعداد ردیف‌ها بیشتر می‌شود
- en: The stats island shows TWO rows when there is room (not five) and the row count only grows when space is tight
- fa: نوار progress وسط جزیرهٔ خودش نشست (هم افقی هم عمودی) و متن failed حذف شد؛ به جاش زیر نوار نوشته می‌شود «failed 0 ~ succeeded 14»
- en: The progress bar sits in the MIDDLE of its own island (both axes) and the bare failed word retired; under the bar it now reads `failed 0 ~ succeeded 14`

## 0.9.92 (شمارش‌ها در هدر ترافیک + فاصله‌های استاندارد | The Counts Header + the Dashboard-Spaced Islands)

- fa: خط شمارش ترافیک به هدر جدول رفت: `{ALL · 37} ~ PROXY · 10 ~ TUN · 0 ~ BYPASS · 0 ~ DIRECT · 26` با کروشه روی صافی فعال — کلمهٔ اضافی «traffic» از بالا پاک شد
- en: The traffic counts line moved into the table's header: `{ALL · 37} ~ PROXY · 10 ~ TUN · 0 ~ BYPASS · 0 ~ DIRECT · 26` with the active filter braced — the stray `traffic` word left the top
- fa: جزیرهٔ سرچ ترافیک حذف شد؛ با زدن `/` صفحه‌ای شبیه find باز می‌شود که در آن جستجو می‌کنی، Enter ردیف را انتخاب می‌کند و Esc برمی‌گرداند
- en: The traffic search island is gone; `/` opens a find-like search page instead — type to filter, Enter applies the picked row, Esc goes back
- fa: صفحهٔ find از نو ساخته شد و مثل GUI شد: کلیدهای ۱-۵/Space برای صافی نوع‌ها، لیست results با شمارنده و اسکرول، و Enter دقیقا همان کاری را می‌کند که find در GUI می‌کند (تنظیم‌ها، ردیف ارائه‌دهنده، پروسهٔ ترافیک)
- en: The find page was rebuilt to full GUI parity: kind toggles you can walk and switch, a counted scrolling results list, and Enter doing exactly what the GUI's find does (settings rows, provider rows, traffic processes)
- fa: سه جزیرهٔ tools و stats و progress در configs کنار هم نشستند (stats حداکثر دو ستونه) و جزیرهٔ outputs عرض کامل زیرشان را گرفت
- en: The configs tools, stats and progress islands now sit side by side (stats at most two columns) with the outputs island spanning the full width below them
- fa: فاصلهٔ جزیره‌ها در همهٔ صفحه‌ها شبیه داشبورد شد — ssh، find، speedtest و passwords دیگر جای خالی ندارند و جزیره‌ها لبه‌به‌لبه می‌بندند
- en: Island spacing now matches the dashboard on every page — ssh, find, speedtest and passwords no longer leave blank gaps; the islands close edge-to-edge

## 0.9.91 (کیبورد هر زبانی + ترافیک از نو | Any-Layout Keys + the Traffic Rebuild)

- fa: شورتکات‌ها با هر layout کیبورد کار می‌کنند (فارسی، عربی، روسی، یونانی، عبری) — کلید فیزیکی حساب می‌شود نه حرف تایپ‌شده
- en: Shortcuts fire on the physical key under any keyboard layout (Persian, Arabic, Russian, Greek, Hebrew) — not just English
- fa: خط شمارش ترافیک جای چیدمان صافی‌ها را گرفت: `{ALL · 50} ~ PROXY · 17 ~ …` با هایلایت روی صافی فعال؛ جزیرهٔ سرچ کوچک پایین جدول نشست و جزیرهٔ VPN/PROXY PROVIDERS کلا حذف شد
- en: The traffic counts line became the filter row (`{ALL · 50} ~ PROXY · 17 ~ …`, active one highlighted); a small search island moved in below the table and the VPN/PROXY PROVIDERS island is gone
- fa: میرورها فشرده شدند: «pacman · up 120 ms ~ آدرس» در یک ردیف (در صفحهٔ تنگ، آدرس زیر می‌آید) و جزیرهٔ متن‌های اضافی (Last tested / Scan complete) پاک شد
- en: Mirror rows went compact: `pacman · up 120 ms ~ URL` on one line (stacked on narrow terminals), and the junk island (Last tested / Scan complete) is gone
- fa: صفحهٔ configs حداکثر دو ستونه شد، آیتم‌های stats پخش‌تر شدند و جزیرهٔ progress تمام‌عرض و بزرگ‌تر شد؛ اندازه‌بندی جزیره‌های SSH و جدول تاریخچه‌اش درست شد
- en: The configs page is two columns at most, the stats items spread out and the progress island grew full-width; the SSH islands and its history table are sized right
- fa: Enter روی هر ردیف ترافیک صفحهٔ جزئیات کاملش را باز می‌کند و جزیرهٔ preset پیشوندها آمد؛ فاصلهٔ جزیره‌ها لبه‌به‌لبه شد و ریموت‌های flatpak در هر دو رابط نمایش داده می‌شوند
- en: Enter on a traffic row opens its full detail page and the prefix preset island arrived; islands sit edge-to-edge and flatpak remotes show in both frontends

## 0.9.90 (قانون ساندویچ + جزیرهٔ tab shortcuts | The Sandwich Rule + the Tab-Shortcuts Island)

- fa: جزیرهٔ شورتکات‌های هر صفحه دقیقا هم‌اندازهٔ جزیرهٔ tabs شد (تمام عرض، همیشه یک اندازه) با تیتر «tab shortcuts» و آیتم‌های وسط‌چین `~`-جدا؛ جا نشدن آیتم‌ها پشت `...` می‌رود
- en: Every page's shortcut island became the exact size of the tabs island (full width, one fixed size) titled `tab shortcuts`, its pairs centered on one `~`-joined line; pairs that cannot fit drop behind the ellipsis
- fa: قانون ساندویچ — محتوای هر تب بین دو جزیرهٔ شورتکات بسته می‌شود؛ باگ رفتن محتوا زیر جزیرهٔ پایین (و قایم شدن جزیرهٔ Progress در Configs باریک) در Glossary، About، Diagnostics، Find، Dashboard، SSH، Mirrors و Configs فیکس شد
- en: The sandwich rule — every tab's content closes between the two shortcut islands; the slides-under-the-foot-island bug (and the Progress island vanishing on narrow Configs) fixed on the Glossary, About, Diagnostics, Find, Dashboard, SSH, Mirrors and Configs pages
- fa: متن‌های اضاف پاک شد (fetching/scanning از Tools) و به‌جاش تیتر جزیرهٔ Progress وضعیت را می‌گوید: Progress ✿ Ready / ✿ Finished / ◓ Scanning… / ◓ Fetching… و نوار دریافتش وسط جزیره چین شد
- en: The extra texts retired (the bare fetching/scanning notes left Tools) and the Progress island's title carries the state instead: Progress ✿ Ready / ✿ Finished / ◓ Scanning… / ◓ Fetching…, with its fetch bar centered inside the island
- fa: آمار (STATS) سه‌ستونه شد و سهم عرضی بیشتری گرفت و سه جزیرهٔ بالای Configs حدود ۱۵٪ کوتاه‌تر شدند
- en: The STATS island lays its counters in THREE columns with a wider share, and the Configs top trio shrank about 15%
- fa: داشبورد در ترمینال‌های کوتاه: جزیرهٔ محیط اول جا می‌دهد تا چهار پنل پریست لبه‌هایشان بسته بمانند
- en: On short terminals the dashboard's environment box gives ground first so the four preset panels keep their closing edges

## 0.9.89 (جزیرهٔ شورتکات‌های هر صفحه + جزیرهٔ پیشرفت | The Per-Page Shortcut Islands + the Progress Island)

- fa: ردیف تب‌ها `CTRL + 1 dashboard ~ 2 mirrors ~ … ~ f find` شد — خانوادهٔ کلیدها یک بار اول می‌آید تا کاربر بفهمد ترکیب Ctrl است
- en: The tab row reads `CTRL + 1 dashboard ~ 2 mirrors ~ … ~ f find` — the chord family leads once so the user sees every key is a Ctrl combo
- fa: اسم جزیرهٔ شورتکات‌های کلی به «tabs» تغییر کرد
- en: The global-shortcuts island was renamed to `tabs`
- fa: شورتکات‌های هر صفحه به جزیرهٔ کوچک وسط‌چین خودشان رفتند (یک خط، کلیدها رنگی) — مثل داشبورد و میرورز و تنظیمات
- en: Every page's own shortcuts moved into their own small centered island (one line, coloured chords) — dashboard, mirrors, settings and all
- fa: تیتر باکس اصلی داشبورد مثل GUI شد: `✿ Network environment` (به جای اسم برند)
- en: The dashboard's main box title matches the GUI: `✿ Network environment` (instead of the brand)
- fa: تب Configs: ابزارها و آمار دو ستونه شدند و جزیرهٔ آمار نصف شد؛ سمت راستش جزیرهٔ «Progress» آمد — اسپینر لودینگ، پوشهٔ جاری، شمارنده‌ها و نوار دریافت دقیقاً مثل GUI
- en: The Configs tab: tools and stats render two columns with the stats island halved; a `Progress` island sits beside it — the loading spinner, current directory, live counters and the fetch bar, exactly like the GUI

## 0.9.88 (جزیرهٔ شورتکات‌های کلی | The Global-Shortcuts Island)

- fa: ردیف IPها فقط شهر را نشان می‌دهد (مثل `Tehran, Iran`) — هم در TUI هم در GUI
- en: The IP rows show only the city (like `Tehran, Iran`) — in both the TUI and the GUI
- fa: شورتکات‌ها به جزیرهٔ خودشان با تیتر `global shortcuts` رفتند (متن وسط‌چین، `CTRL + f find` آخر ردیف) و در عرض‌های کوچک اسم تب‌ها کوتاه می‌شود (`1 dash`)
- en: The shortcuts moved into their own centered `global shortcuts` island (`CTRL + f find` last) and at small widths the tab names abbreviate (`1 dash`)
- fa: تب Configs دوباره چیده شد: بالا Tools (چپ، کوچک) و Stats (راست)، پایین Outputs پهن و بزرگ
- en: The Configs tab rearranged: Tools (left, small) and Stats (right) on top, the big wide Outputs below
- fa: حذف اپ در TUI گزینهٔ «بکاپ از این نسخه» گرفت (کلید b) و آیتم‌ها اسم و حجم دارند
- en: The TUI uninstall got the "backup this version" option (`b`) and the items carry their label and size
- fa: دو کرش ترمینال‌های کوتاه در Speedtest و Traffic و اسکرول لقِ لیست اندپوینت‌ها فیکس شد
- en: Fixed two short-terminal crashes in Speedtest and Traffic, and the endpoint-list scroll runaway

## 0.9.87 (نقشهٔ بالا + صفحهٔ آپدیت | The Top Map + the Update Page)

- fa: نقشهٔ شورتکات‌ها به بالای همهٔ صفحه‌ها رفت؛ تبِ فعال با آکولاد روشن می‌شود (`{dashboard}`) و رنگ اسم‌ها از تم متمایز شد
- en: The shortcut map moved to the top of every screen; the active tab lights up in braces (`{dashboard}`) and the names carry their own theme colour
- fa: جزیره‌های خالی بی‌فایدهٔ صفحهٔ میرور حذف شدند و «آخرین تست» و «اسکن کامل» به جزیرهٔ خودشان زیر لیست رفتند
- en: The useless empty mirror islands retired, and "Last tested" and "Scan complete" moved into their own island below the list
- fa: تیتر میرورهای فعلی `Current mirrors ~ EndeavourOS (x86_64)` شد و اسم دیسترو رنگ تم گرفت
- en: The current-mirrors title reads `Current mirrors ~ EndeavourOS (x86_64)` with the distro name in the theme's colour
- fa: تب Configs سه ستون کامل شد: Tools حدود ۱۰٪، Outputs حدود ۶۰٪ و Stats باقیمانده — آمارها عمودی شدند
- en: The Configs tab became three full columns: Tools ~10%, Outputs ~60% and Stats the remainder — with the stats stacked vertically
- fa: پاپ‌آپ آپدیت صفحهٔ اختصاصی خودش را گرفت: کارتِ بزرگ‌ترِ وسط‌چین به‌جای نمایش روی داشبورد
- en: The update popup got its own dedicated page: a bigger centered card instead of overlaying the dashboard

## 0.9.86 (پاپ‌آپِ به‌روزرسانی در TUI | The Update Popup reaches the TUI)

- fa: پاپ‌آپِ به‌روزرسانی GUI به TUI آمد: پیشنهاد آپدیت، پچ‌نوت‌ها از چنج‌لاگ، دانلود و نصب با پیشرفت زنده
- en: The GUI's update popup reached the TUI: the offer, the patch notes from the changelog, download and install with live progress
- fa: توقف در داشبورد جزیره‌ها را هم به حالت PAUSED می‌برد و ردیف‌های IP حالت آدرس و موقعیت را با هم نشان می‌دهند
- en: The dashboard pause freezes every island at PAUSED, and the IP rows show the address and its location together
- fa: تب Configs به سه جزیره بازطراحی شد: Tools و Outputs (با تعداد لینک‌ها و اطلاعات NPV) و Stats زیر آن
- en: The Configs tab was redesigned into three islands: Tools, Outputs (with the live link count and the NPV facts) and Stats below it
- fa: لیست میرورهای فعلی دو ستونه شد و اسکرول فقط محتوا را می‌گرداند؛ «کپی همه» هم پایان کارش را با نوتفیکیشن می‌گوید
- en: The current-mirror list renders in two columns and scrolling moves only the content; "Copy all" now announces its completion

## 0.9.85 (پازِ کامل + جزیره‌های میرور در TUI | The Full Pause + the Mirror Islands)

- fa: توقف در داشبورد TUI همه‌چیز را پاز می‌کند و صفحه‌های رهاشده بعد از ۳۰ ثانیه کارهای خودکارشان متوقف می‌شود
- en: The TUI dashboard pause parks everything, and a page left behind parks its automatic work after 30 seconds
- fa: جزیره‌های میرورهای لینوکس به صفحهٔ Mirrors آمدند (مثل GUI) با چهار جای خالی برای جزیره‌های بعدی
- en: The Linux-mirror islands moved to the Mirrors page (like the GUI) with four empty slots reserved for future islands
- fa: صفحهٔ کانفیگ TUI به‌روز شد: مدیریت پسوردها، لغو، پیشرفت زنده، حذف فایل و تنظیمات اسکن مثل GUI
- en: The TUI Configs page caught up: the passwords manager, cancel, live progress, file delete and the GUI's scan settings
- fa: «کپی همه» دیگر وقتی کارش تمام شد پیام می‌دهد و نوارهای دانلود/آپلود سرعت تست هم‌عرض شدند
- en: "Copy all" now reports when it finishes, and the speed-test download/upload bars measure the same

## 0.9.84 (پریست‌ها به TUI | The Presets reach the TUI)

- fa: TUI به کاتالوگ هدف GUI پیوست: داشبورد چهار جزیرهٔ پریست‌دار دارد و داده‌ها همان `target_prefixes.json` مشترک است
- en: The TUI joins the GUI's target catalog: the dashboard renders the four preset islands over the same shared `target_prefixes.json`
- fa: کلیدهای `[` و `]` پریفیکس جزیرهٔ فعال را عوض می‌کنند؛ جزیره‌های شبکه بالا و سایت‌ها پایین (۲×۲) می‌نشینند
- en: `[` and `]` cycle the focused island's prefix; the networks sit above and the sites below (2×2)
- fa: تنظیمات: زیرصفحهٔ «Manage items» (هر چهار گروه: افزودن/ویرایش/حذف آیتم، پریفیکس و مرتب‌سازی زنده) و پریفیکس‌های پراکسی نت‌اسکوپ
- en: Settings: the "Manage items" sub-page (all four groups: item add/edit/delete, prefixes and the live sort) plus the NetScope proxy prefixes
- fa: ردیف‌های قدیمی هاست/پورت/نوع پراکسی و IP family/DNS host با نسخهٔ GUI حذف شدند و TUI به بک‌اند مشترک امروز وصل شد
- en: The old proxy host/port/type and IP family/DNS host rows are retired to match the GUI, and the TUI now rides today's shared backend

## 0.9.83 (فقط انگلیسی برای TUI + صدا | English-only TUI + Sounds)

- fa: زبان فارسی از TUI کامل حذف شد — ترمینال از این به بعد فقط انگلیسی است
- en: The Persian language is fully removed from the TUI — the terminal is English-only from now on
- fa: نوتفیکیشن و صدا به TUI آمد: تنظیمات صدا، صفحهٔ کاستومایز و صدای اتمام کارها (بدون صدای کلیک)
- en: Notifications and sounds arrive in the TUI: the Sound settings, the customize page and task-finished sounds (no click sounds)
- fa: داشبورد TUI بازطراحی شد: محتوا و جزیره‌ها کل صفحه را می‌گیرند و شورتکات‌ها دو خط شدند
- en: The TUI dashboard is reworked: the content and islands fill the whole screen and the shortcuts shrank to two lines
- fa: صفحهٔ About توی TUI مثل GUI شد: برچسب نسخهٔ جدید، دانلود و نصب آپدیت و «بررسی نسخهٔ جدید» در نصب
- en: The TUI About mirrors the GUI: the update offer, the download & install flow and "Look for updates" on the install tab

## 0.9.82 (رنگ‌ها و پریفیکس‌ها | Colors & the Prefixes)

- fa: کلیدهای روشن/خاموش رنگی شدند: روشن شبیه «افزودن منبع» و خاموش شبیه «به‌روزرسانی همهٔ فعال‌ها»
- en: The on/off pills got the action-button paint: on like "Add source", off like "Refresh all enabled"
- fa: راست‌کلیکِ پریفیکس حذف شد — کلیک روی چیپ صفحهٔ ویرایش را با «پیش‌فرض کردن» و «حذف» باز می‌کند
- en: The prefix right-click is gone — a click on the chip opens the edit dialog with "Make default" and "Delete"
- fa: اسم‌ها کوتاه شدند: «حذف بعد از تبدیل» و «پریفیکس برای پایش»؛ چیپ‌ها زیر دراپ‌داون نشستند
- en: Shorter names: "Delete after convert" and "Prefix for monitoring"; the chips sit below the dropdown
- fa: داشبورد: «اسم پراکسی» بالای «پراکسی سیستم» نامِ پریفیکسِ انتخاب‌شده را نشان می‌دهد
- en: Dashboard: "Proxy name" above "System proxy" shows the chosen prefix's name

## 0.9.81 (پریفیکسِ پراکسی + ریورکِ تنظیمات | Proxy Prefixes + the Settings Rework)

- fa: قابلیت جدید: پریفیکس‌های پراکسی — «افزودن پریفیکس» (نام، آیکن، هاست، پورت، نوع) ذخیره و به‌شکل چیپ نشسته است
- en: New: the NetScope proxy prefixes — "Add prefix" (name, icon, host, port, type) saves and sits as chips
- fa: راست‌کلیک روی چیپ منوی ویرایش را باز می‌کند؛ «پیش‌فرض کردن» هایلایتش می‌کند و همان پراکسیِ داشبورد می‌شود
- en: A right-click opens the chip's menu; "Make default" highlights it and it feeds the dashboard's proxy
- fa: جزیره‌های VPN عنوان و دکمه‌ها روبه‌روی هم نشستند و دو کلید روشن/خاموش دکمهٔ رنگیِ «~ روشن» شدند
- en: The VPN islands' titles and buttons now face each other, and the two on/off switches became "~ on" state pills
- fa: جزیره‌های مدیریت: شمار آیتم در تیتر (~ ۱۹)، دکمه‌های افزودن بالا، سورتِ پیش‌فرض «سریع‌ترین» و آخرین پریفیکس غیرقابل حذف
- en: The manage islands: the count rides the title (~ 19), the add buttons moved up, the default sort is "fastest", the last prefix undeletable
- fa: ذره‌بین «Open find» شد و تولتیپش زیر دکمهٔ جمع‌کردن نوار کناری نمی‌رود؛ صدای «پایان فچ» کوتاه شد
- en: The magnifier is "Open find" and its tooltip clears the hide-sidebar button; the config-fetch sound is "Fetch finished"

## 0.9.80 (بازگشتِ دراپ‌داون + بکاپِ نسخه | The Dropdown Returns + Version Backup)

- fa: دراپ‌داون انتخاب صدا از تم سیستم به صفحهٔ کاستومایز صدا برگشت، کنار دکمهٔ «کاستوم»
- en: The system sound-theme dropdown is back on the customize page, beside the "Custom" button
- fa: قابلیت جدید: «بکاپ این نسخه» در صفحهٔ حذف — فایل اپ به‌جای حذف به دسکتاپ منتقل می‌شود (دیفالت خاموش)
- en: New: "Backup this version" on the uninstall page — the app file is cut to the Desktop instead of deleted (off by default)
- fa: صفحهٔ حذف بازطراحی شد و تغییر متریال دیگر استایل دکمه‌ها و تنظیمات دیگر را عوض نمی‌کند
- en: The uninstall page is restyled, and changing the material no longer restyles buttons or other settings
- fa: علف‌های انیمیشن ocean در صفحهٔ محتوا ۳ به ۸ رسید و چهار جزیرهٔ شخصی‌سازی هم‌اندازه شدند
- en: The ocean content backdrop grew from 3 to 8 seaweeds, and the four personalization islands are now perfectly equal

## 0.9.79 (صدای کاستوم + شخصی‌سازی | Custom Sounds + Personalization)

- fa: قابلیت جدید: دکمهٔ «کاستوم» برای هر رویداد — انتخاب فایل صدا (mp3 و…) از فایل‌پیکر سیستم
- en: New: a "Custom" button per event — pick any audio file (mp3 etc.) from the system file picker
- fa: صفحهٔ کاستومایز صدا دو ستونه شد، دکمه‌ها کوتاه شدند («برگشت»، «پیش‌فرض») و Esc برمی‌گرداند
- en: The sound customize page is two per row, the buttons are one word ("Back", "Default") and Esc returns
- fa: صدای کلیک به‌صورت پیش‌فرض خاموش شد و نوتفیکیشن و صدای اتمام کارها اول صفحه آمدند
- en: Click sounds ship off by default; the notification and config-fetch rows lead the page
- fa: بخش «ظاهر» تنظیمات به «شخصی‌سازی» تغییر نام یافت و متن‌های توضیحی اضافه حذف شدند
- en: The Appearance section is renamed "Personalization" and the verbose hint texts are gone

## 0.9.78 (کاتالوگِ صدا + صفحهٔ کاستومایز + واریانت‌های بیلد | The Sound Catalog + the Customize Page + the Build Variants) — گزارشِ میدانیِ پس ازِ v0.9.77

گزارشِ میدانیِ v0.9.78 — «صدا برای بعضی چیزا پخش میشه ولی برای چیزای دیگه پخش نمیشه — مثلا نوتفیکیشن صدا پخش میکنه یا دکمهٔ اپدیت توی پاپ‌آپ صدا پخش میکنه ولی پخشِ نمونه اینکارو نمیکنه؛ احساس میکنم سیستم نمیتونه صدارو پیدا کنه که میخواد / زیرِ دکمهٔ پخشِ نمونه یه دکمهٔ دیگه بزار به اسمِ کاستومایز صدا که یه صفحهٔ دیگه باز کنه — از اینجا بشه صدا انتخاب کرد برای هر بخش، مثلا صدا برای نوتفیکیشن یا صدا برای کلیک، و توی همین صفحه بشه جدا جدا volium هر صدایی رو تنظیم کرد / فقط ایندفعه نوتفیکیشن رو روشن کن به صورت دیفالت / موقعِ بیلد با build.sh برنامه بیاد بپرسه کامل باشه یا فقط gui یا فقط tui — جدا جدا بشه کامپایل کرد / دکمهٔ switch-to و F1 فقط برای full build بمونن» — سه خواستهٔ یک نسخه.

### صدا: کاتالوگِ تمِ سیستم، نه حدسِ شناسه‌ها (services/sound.rs)

- fa: **تشخیصِ ریشه‌ای:** دسکتاپ‌ها همهٔ شناسه‌هایِ مشخصاتِ نام‌گذاری را ندارند — تمِ فعال می‌تواند `button-pressed` را جواب بدهد (کلیک‌ها صدا داشتند) و هیچ‌کدام از شناسه‌های اتمام را نداشته باشد (اتمام‌ها و دکمهٔ پخشِ نمونه ساکت ماندند). برنامه حالا خودش پوشه‌هایِ صدایِ سیستم (`XDG_DATA_HOME` و هر `XDG_DATA_DIRS`) را اسکن می‌کند و هر فایلِ موجود را با نامش می‌شناسد.
- en: **The root cause:** desktops do not carry every Sound Naming id — an active theme can answer `button-pressed` (so clicks sounded) while owning none of the completion ids (so completions and the sample button stayed silent). The app now SCANS the system's sound-theme folders (`$XDG_DATA_HOME` + every `$XDG_DATA_DIRS`) and knows every file that actually exists, by name.
- fa: **پخشِ فایل‌محور:** صدایِ انتخاب‌شده از طریقِ `canberra-gtk-play -f <فایل>` پخش می‌شود — دورِ گشتنِ تم می‌زند؛ اگر فایل رویِ دیسک باشد حتماً شنیده می‌شود. مسیرِ قدیمیِ `-i` فقط برایِ دسکتاپِ بی‌هیچ‌فایل (فال‌بکِ تاریخی) می‌ماند.
- en: **File-based playback:** the chosen sound plays through `canberra-gtk-play -f <file>` — theme lookup is bypassed entirely; if the file is on disk, it sounds. The legacy `-i` event-id path survives only for a desktop with no theme files at all.
- fa: **زنجیرهٔ فال‌بک:** نامِ بایندشده → شناسهٔ خودِ رویداد → صداهایِ عمومی (bell، message و…) → اولینِ فایلِ موجود؛ تا وقتی کاتالوگ خالی نباشد هیچ پخشی بی‌صدا نمی‌ماند — و کاتالوک یک‌بار در هر پروسه اسکن و در باز شدنِ صفحه تازه می‌شود.
- en: **The fallback chain:** the bound name → the event's own spec id → generic theme sounds (bell, message…) → the first available file; as long as the catalog is non-empty no playback stays silent — and the catalog is scanned once per process, refreshed when the customize page opens.

### صفحهٔ «کاستومایز صدا» (pages.rs + settings.rs + i18n.rs + main.css)

- fa: **دکمه زیرِ پخشِ نمونه:** دکمهٔ «کاستومایز صدا» صفحه‌ای کامل باز می‌کند — برای هر رویداد (کلیک، کلیدِ روشن/خاموش، فچِ کانفیگ، تستِ میرور، تستِ سرعت، نصبِ بروزرسانی، نسخهٔ جدید، نوتفیکیشن): نام + دکمهٔ «پخش»، دراپ‌داونِ صداهایِ موجود از تمِ سیستم، و اسلایدرِ بلندیِ خودِ همان رویداد (۰٪ = قطعِ کاملِ همان صدایِ خاص).
- en: **The button under the sample:** a "Customize sound" button opens one full page — for every event (click, toggle on/off, config fetch, mirror test, speed test, update installed, update found, notification): name + a "Preview" button, a dropdown of the system theme's available sounds, and that event's OWN volume slider (0% = that one sound's hard mute).
- fa: **ولومِ دومرحله‌ای:** بلندیِ هر رویداد در سیاههٔ `sound_event_volumes` رویِ اسلایدرِ اصلی سوار است (master × per-event)؛ صداهایِ انتخابی در `sound_event_sounds` ذخیره می‌شوند و ۱۰۰ = پیش‌فرض یعنی بدونِ ردیفِ اضافه در فایلِ تنظیمات. دکمهٔ «برگرداندن به پیش‌فرض» هر دو نقشه را پاک می‌کند.
- en: **Two-stage volume:** each event's volume (stored in `sound_event_volumes`) rides ON TOP of the master slider (master × per-event); choices persist in `sound_event_sounds`, and 100 = the default (no extra row in the settings file). A "Reset sounds to defaults" button clears both maps.
- fa: **نوتفیکیشنِ روشن + یک صدا در هر لحظه:** پلِ notify-send حالا دیفالتِ روشن است («ایندفعه نوتفیکیشن رو روشن کن» — دفعهٔ قبل خاموش بود)؛ و وقتی روشن است خودِ لحظه را می‌گیرد: یک توست + صدایِ خودِ رویدادِ نوتفیکیشن (قابلِ انتخاب) — هرگز دو صدا رویِ هم انبار نمی‌شود.
- en: **Notifications ON + one sound per moment:** the notify-send bridge now ships ON by default (the report turned the old shipped-off choice around); and when it is on it OWNS the moment: one toast plus the notification event's own (choosable) sound — never two sounds stacked on one event.

### واریانت‌های بیلد: both / gui / tui (build.sh + build.rsها)

- fa: **منوی بیلد:** `./build.sh` بدونِ فلگ حالا می‌پرسد: ۱) both (دیفالت — با زدنِ ۱ هر دو فرانت‌اند + لانچر در یک AppImage)، ۲) فقطِ gui، ۳) فقطِ tui؛ فلگ‌هایِ `--both` / `--gui` / `--tui` هم برایِ مسیرِ غیرتعاملی. بیلدِ tui حتی به بسته‌هایِ توسعه‌ایِ GTK/WebKit نیاز ندارد (سرورِ بدونِ دسکتاپ) و AppImage-اش `Terminal=true` و پسوندِ `-tui` دارد؛ بیلدِ gui پسوندِ `-gui`.
- en: **The build menu:** a bare `./build.sh` now asks: 1) both (the default — pressing 1 builds launcher + GUI + TUI in ONE AppImage), 2) gui only, 3) tui only; the `--both` / `--gui` / `--tui` flags cover the non-interactive path. A TUI-only build needs no GTK/WebKit dev packages (a headless server can build it), ships `Terminal=true` and a `-tui` artifact suffix; the GUI-only artifact appends `-gui`.
- fa: **شناساییِ زمانِ کامپایل:** `SAKURA_VARIANT` رویِ فراخوانِ cargo می‌نشیند و build.rsِ هر چهار crate همان cfg را می‌سازد؛ مقدارِ نامعلوم یا خالی = both — یعنی `cargo build` ساده در درخت همچنان بیلدِ کامل است.
- en: **Compile-time identity:** `SAKURA_VARIANT` rides the cargo invocation and every crate's build.rs emits the same cfg; an unknown or unset value folds to both — a plain `cargo build` in the tree stays the complete product.
- fa: **سوئیچ فقط در بیلدِ کامل:** دکمهٔ «رفتن به رابطِ ترمینال/GUI» و آکوردِ F1 در بیلدِ تک‌فرانت‌اند کامپایل نمی‌شوند (جدولِ Aboutِ TUI سه دکمه می‌ماند، رجیستریِ F1 از هسته حذف می‌شود)؛ لانچر در بیلدِ تکی همان فرانت‌اندِ موجود است تا تنظیمِ ذخیره‌شده به باینریِ غایب اشاره نکند.
- en: **The switch is full-build only:** the "switch to" buttons and the F1 chord compile OUT of single-frontend builds (the TUI About row keeps three buttons, the core registry drops F1); the launcher in a single build IS its frontend so the saved default can never point at a binary that did not ship.

- قرارداد: باتری‌هایِ `v0978_the_sound_catalog_and_the_customize_page` و `v0978_frontend_variants_are_compile_time_and_both_is_the_default` و `v0978_the_switch_affordances_are_full_build_only` و `v0978_build_sh_asks_the_variant_and_packages_it` (کاتالوگ + فایل‌محوری + زنجیرهٔ فال‌بک + نقشه‌های هر-رویداد + دیفالتِ روشنِ نوتفیکیشن + صفحه/دکمه/اسلایدرِ کاستومایز + i18n دوزبانه + cfgهای واریانت در هر چهار crate + منو/فلگ/بسته‌بندیِ build.sh) + تست‌های درون‌فایلیِ sound.rs (ولیمِ دومرحله‌ای، بایندینگِ مؤثر، پارتیشنِ خانوادهٔ notify) + آپدیتِ پین‌های v0.9.77 (دیفالتِ نوتفیکیشن و ردیفِ Aboutِ پنج‌تایی). بامپِ نسخه: Cargo.toml، چهارِ Cargo.lock، پین‌های قرارداد.

## 0.9.77 (جزیرهٔ صدا + چنج‌لاگِ دوزبانه + یادآورِ چنج‌لاگ | The Sound Island + the Bilingual Changelog + the Changelog Reminder) — گزارشِ میدانیِ پس ازِ v0.9.76

گزارشِ میدانیِ v0.9.77 — «یه سیستم خوب که change log هارو به ai یاد اوری کنه و بنویسه / ترجمه ی فارسی و انگلیسی برای چنج لاگ و چیزایی که جدید اضافه شدن نشون بده — الان وقتی برای اپدیت توی گیتهاب چک میکنه فارسی مینویسه که چیزی پیدا نکرده، یعنی ترجمه نشده / برای gui یه اپدیت بزرگ: برنامه باید از soundtheme سیستم استفاده کنه و برای کلیک کردن و تست کردن صدا پخش کنه، صداهای مختلف؛ مثلا وقتی فچِ کانفیگ تموم شد یا تستِ سرعتِ میرورها تموم شد صدا بده؛ توی بخشِ Appearance یه جزیره برای صدا با اسلایدرِ بلندی؛ بشه جدا جدا صداها رو خاموش کرد — مثلا فقط صدای کلیک خاموش بشه؛ یه دکمه هم که وقتی فعاله برای کارهای تموم‌شده با notify-send نوتفیکیشن بده — دیفالتِ اون خاموش ولی صدای تموم‌شدنِ پروسس دیفالتِ روشن» — سه خواستهٔ یک نسخه؛ این بخشِ اولِ چنج‌لاگی است که خودش را دوزبانه می‌نویسد.

### صدا: تمِ سیستم، نه فایلِ خودمان (services/sound.rs — جدید)

- fa: **تمِ سیستم:** پخش از مسیرِ رسمیِ رویدادِ صدا — `canberra-gtk-play -i <event-id>` که خودش تمِ XDGِ دسکتاپ را می‌خواند؛ هیچ صدایی داخلِ باینری نمی‌نشیند و همهٔ شناسه‌ها از مشخصاتِ نام‌گذاریِ freedesktop است: کلیک `button-pressed`، کلیدِ روشن/خاموش `button-toggle-on/off`، فچِ کانفیگ `complete-download`، تستِ میرورها `complete-scan`، تستِ سرعت `completion-sucess` (املایِ خودِ مشخصات)، نصبِ بروزرسانی `complete-copy`، نسخهٔ جدیدِ پیدا‌شده `software-update-available`.
- en: **The system theme:** playback rides the official event-sound path — `canberra-gtk-play -i <event-id>` resolves the desktop's own XDG theme; no audio is bundled into the binary and every id comes from the freedesktop Sound Naming Specification: click `button-pressed`, toggles `button-toggle-on/off`, a config fetch `complete-download`, the mirror test `complete-scan`, a speed test `completion-sucess` (the spec's own spelling), an installed update `complete-copy`, found update news `software-update-available`.
- fa: **بلندی با اسلایدر:** درصدِ اسلایدر به dB نگاشت می‌شود (`-V`؛ ۱۰۰٪ = بدونِ تضعیف، ۰٪ = خاموشِ مطلق و بدونِ spawn)؛ هر پخشِ detached با stdioِ null است و هیچ‌وقت حلقهٔ رندر را نمی‌بندد.
- en: **The volume slider:** the percent maps to dB (`-V`; 100% = unattenuated, 0% = a hard mute that never spawns); every playback is detached with nulled stdio and never blocks the render loop.
- fa: **کلیکِ همه‌جا با یک شیم:** شنوندهٔ `pointerdown` در همان کانالِ JSِ میان‌برهای صفحه — فقط عناصرِ تعاملی صدا می‌دهند، دکمه‌های ازکارافتاده و اسلایدر و فیلدِ متنی ساکت‌اند، و کلیدها جهتِ بعدی‌شان را گزارش می‌کنند تا روشن/خاموش صدای خودشان را داشته باشند.
- en: **One shim for every click:** a `pointerdown` listener on the same JS channel the keyboard registry rides — only interactive elements sound, disabled buttons, sliders and text fields stay silent, and toggles report the state they are ABOUT to flip so on/off carry their own ids.

### جزیرهٔ صدا در بخشِ ظاهر (pages.rs + settings.rs + i18n.rs)

- fa: **جزیرهٔ چهارمِ ظاهر:** اسلایدرِ بلندی (۰ تا ۱۰۰، گامِ ۵) → سه کلید: صدای کلیک، صدای تمام‌شدنِ کار، نوتفیکیشنِ notify-send → دکمهٔ «پخشِ نمونه» که بی‌توجه به کلیدهای دسته پخش می‌کند تا بلندی با گوش تنظیم شود؛ همهٔ ردیف‌ها در جستجو ثبت‌اند و ذخیره با همان `on_save` می‌نشیند.
- en: **The fourth Appearance island:** the volume slider (0–100, step 5) → three toggles: click sounds, task-finished sounds, the notify-send bridge → a "play a sample" button that ignores the category switches (an explicit ask always sounds) so the volume can be tuned by ear; every row is a searchable setting and persists through the same `on_save`.
- fa: **جدا-جدا خاموش کردن:** صدای کلیک و صدای تمام‌شدن دو کلیدِ مستقل‌اند (خواستهٔ خودِ گزارش) — می‌شود فقط کلیک را خاموش کرد و اتمامِ کارها را روشن نگه داشت؛ دیفالت: کلیک روشن، تمام‌شدن روشن (خواستهٔ گزارش)، نوتفیکیشن خاموش (خواستهٔ گزارش).
- en: **Separate mute:** the click family and the task-finished family are two independent switches (the report's own ask) — clicks alone can be silenced while completions keep speaking; defaults: clicks on, completions on (the report's own default), notifications off (the report's own default).
- fa: **نوتفیکیشنِ سیستم:** وقتی روشن باشد برای هر کارِ تمام‌شده `notify-send -a Sakura NetScope` با متنِ همان بخش می‌رود (فچِ کانفیگ‌ها/تستِ میرورها/تستِ سرعت/نصبِ بروزرسانی — دوزبانه)؛ کارِ لغوشده «تمام‌شده» نیست و ساکت می‌ماند.
- en: **System notifications:** when on, every finished job posts `notify-send -a Sakura NetScope` with that section's own (bilingual) body; a cancelled run is not a completion and stays silent.

### چنج‌لاگِ دوزبانه (release_notes.rs + i18n.rs + components.rs)

- fa: **نشانه‌گذاریِ زبان:** عنوانِ بخش «فارسی | English» می‌شود و هر بولت با `- fa:` / `- en:` خودش را معرفی می‌کند؛ برشِ `changelog_notes` حالا زبان می‌گیرد — رابطِ فارسی فارسی می‌بیند، رابطِ انگلیسی انگلیسی؛ بخش‌های قدیمیِ بی‌نشانه به همان متن‌های خودشان fallback می‌کنند (به‌جای هیچ).
- en: **Language markers:** a section title becomes «fa | en» and every bullet introduces itself with `- fa:` / `- en:`; the `changelog_notes` cut now takes a language — the Persian interface sees Persian, the English interface sees English; unmarked legacy sections fall back to their own text (not to nothing).
- fa: **نُت‌های گیت‌هاب هم:** بدنهٔ ریلیز با همان نشانه‌ها فیلتر می‌شود (`lines_for_language`) تا بادیِ دوزبانه هر رابط را نیمهٔ خودش برساند؛ متنِ بی‌نشانه (نُت‌های خودکارِ انگلیسیِ گیت‌هاب) دست‌نخورده می‌گذرد.
- en: **GitHub notes too:** the release body filters through the same markers (`lines_for_language`) so a bilingual body hands each interface its own half; unmarked text (GitHub's auto-generated English notes) passes through untouched.

### یادآورِ چنج‌لاگ برای ai (AGENTS.md + build.sh + قراردادها)

- fa: **AGENTS.md در ریشهٔ پروژه:** قراردادِ دستیار — قالبِ دوزبانه با مثال، چک‌لیستِ بامپِ نسخه (۶ گام)، گیت‌های تحویل؛ SESSION_STATE قانونِ ششم را به آن می‌رساند تا هیچ جلسه‌ای نگوید «نگفته بودند».
- en: **AGENTS.md at the repo root:** the assistant contract — the bilingual format with an example, the version-bump checklist (six steps), the delivery gates; SESSION_STATE points rule 6 at it so no session can claim it was never told.
- fa: **گیتِ بیلد:** build.sh قبل از هر چیز چک می‌کند CHANGELOG.md با `## <version>` همینِ نسخه باز شود — نسخهٔ بی‌چنج‌لاگ دیگر بیلد نمی‌شود (خواندنِ pipe-free با awk، درسِ v0.9.75).
- en: **The build gate:** build.sh now refuses to build unless CHANGELOG.md opens with this very version's `## <version>` section — a changelog-less release no longer builds (pipe-free awk read, the v0.9.75 lesson).
- fa: **پینِ قرارداد:** باتریِ v0.9.77 علاوه بر صدا، خودِ چنج‌لاگ را پین می‌کند: بخشِ اولِ چنج‌لاگِ داخلِ باینری = نسخهٔ Cargo، عنوانش «|» دوزبانه دارد و بولتِ `en:` حاضر است.
- en: **The contract pin:** the v0.9.77 battery pins the changelog itself besides the sound system: the bundled changelog's first section equals the Cargo version, its title carries the bilingual «|», and `en:` bullets exist.

- قرارداد: باتریِ `v0977_the_sound_island_and_the_bilingual_changelog` (تمِ سیستم، نگاشتِ dB، کلیدهای جدا، دیفالت‌ها، شیمِ کلیک، چهار نقطهٔ اتمام + UpdateAvailable، جزیره با انکرها، نشانه‌های زبان، گیتِ build.sh، AGENTS.md) + تست‌های درون‌فایلیِ sound.rs و release_notes.rs (برشِ دوزبانه، fallback، فیلترِ نُت‌های remot) + آپدیتِ پین‌های نسخه. بامپِ نسخه: Cargo.toml، چهارِ Cargo.lock، پین‌های قرارداد.

## 0.9.76 (پاپ‌آپِ به‌روزرسانی در هر اندازه — پنج خطِ چنج‌لاگ + ردیفِ پین‌شده + عرضِ واقعی) — گزارشِ میدانیِ پس ازِ v0.9.75

گزارشِ میدانیِ v0.9.76 — «اون پاپ‌آپی که موقعِ نسخهٔ جدید میاد بالا یه باگی داره: اگه چنج‌لاگ طولانی باشه عمودی کلی جا می‌گیره و پنجره توی فضای کوچیک پر می‌شه؛ بدتر از اون دیگه دکمه‌های آپدیت یا آپدیت نکردن رو نمی‌بینی و نمی‌زنی / درستش کن تا توی هر اندازه‌ای بشه استفاده کرد / چنج‌لاگ رو فقط ۵ خط نشون بده وقتی پنجره کوچیکه و توی اون حالت بزار اسکرول کرد — ولی سیستمِ اسکرول رو هم شبیه جزیره‌های داشبورد نکن / برای این پاپ‌آپ از فضای افقی بیشتر استفاده کن، اصلاً استفاده نکردی» — سه خواستهٔ یک نسخه.

### ریشهٔ باگ: پاپ‌آپ بدونِ سقفِ ارتفاع (components.rs + main.css)

- **تشخیص:** `.update-dialog` هیچ `max-height` نداشت — چنج‌لاگِ زندهٔ v0.9.74 (تا ۲۴ خطِ تا-۲۲۰-کاراکتری) کارت را از پنجره بلندتر می‌کرد و ردیفِ ✓/✗ که آخرِ جریانِ طبیعی بود، پایینِ صفحهٔ دید گم می‌شد؛ رویِ شیلدِ شفاف هم اسکرولی نبود که به آن رسید. پاپ‌آپ «کار نمی‌کرد» چون دکمه‌هایش فیزیکی دیده و کلیک نمی‌شدند.
- **درمان — سه لایه:** (۱) کارتِ پاپ‌آپ حالا ستونِ flex با سقفِ `calc(100vh - 48px)` است؛ (۲) **لیستِ چنج‌لاگ تنها ناحیهٔ اسکرولِ واقعی است** — `overflow-y: auto` ساده و بومی (اسکرول‌بار فقط وقتِ نیاز، در جای طبیعی‌اش — نه سیستمِ `direction: rtl` با ترکِ همیشه‌روشن و لِینِ رزروشده مثلِ جزیره‌های داشبورد)، با سقفِ «۵ خط وقتی پنجره کوچک است»: `max(calc(104px×font-scale), min(calc(100vh−300px), 340px))` — کفِ ۱۰۴px یعنی ۵ ردیفِ ۱۱.۵px/۱.6؛ با بزرگ‌شدنِ پنجره تا ~۱۷ ردیف رشد می‌کند؛ (۳) بدنه فقط به‌عنوانِ آخرینِ پنجه‌ها (پنجره‌های خیلی کوتاه) `overflow-y: auto` دارد — `overscroll-behavior: contain` هم اسکرولِ پشتِ پاپ‌آپ را نمی‌برد.
- **ردیفِ پین‌شده:** مقصد و دکمه‌ها از بدنهِ اسکرول‌شونده بیرون آمدند به `.update-dialog-foot` — دکمه‌های ✓/✗ دیگر هیچ طولِ چنج‌لاگی نمی‌تواند آن‌ها را بیرونِ صفحه براند.

### عرضِ واقعی + ریزِبازی‌ها (main.css + components.rs)

- **کارت ۴۴۰ → ۶۴۰px** (`min(640px, calc(100vw−48px))`) — خطوطِ چنج‌لاگ حالا ~۶۰٪ عرضِ بیش‌تر دارند و خیلی کمتر می‌شکنند؛ فازهای اسپینر/نتیجه با `.update-dialog-compact` کارتِ باریکِ ۴۴۰ را نگه می‌دارند.
- **مقصد در همان ردیفِ دکمه‌ها:** چیپِ تک‌خطی با `text-overflow: ellipsis` (به‌جایِ بلوکِ `word-break: break-all` که سه ردیف می‌خورد) — مسیرِ کامل رویِ نشانگرِ ماوس (`title`).
- **باگِ کلیدهای تکراری:** لیست با `key: "{note}"` رندر می‌شد — چنج‌لاگ می‌تواند یک متنِ گلوله‌ای یکسان را در دو نسخه داشته باشد و کلیدهای تکراری رندرِ پاپ‌آپ را می‌شکنند؛ کلیدها حالا ایندکس‌اند.
- **بازسازیِ rsx:** هر فاز علاوه بر بدنه، خطِ مقصد را هم برمی‌گرداند (`(Element, Option<String>)`) — مقصد از داخلِ بدنه به ردیفِ پین‌شده می‌رسد؛ همهٔ پین‌های قراردادی (نام‌کلاس‌ها، دکمه‌های آیکونی، رشته‌های دوزبانه) دست‌نخورده ماندند.

- قرارداد: باتریِ `v0976_the_update_popup_fits_every_window` (سقفِ ارتفاع، عرضِ ۶۴۰ و کارتِ فشرده، فرمولِ پنج‌خطیِ لیست، `overflow-y: auto` بدونِ سیستمِ جزیره، ردیفِ foot و تولتیپِ مسیر، کلیدهای ایندکسی) + به‌روزرسانیِ پینِ حلقهٔ v0.9.64 (`for (index, note)`) و پین‌های نسخه. فالبکِ دوزبانهٔ `update_notes` هم برای این نسخه بازبریده شد.

## 0.9.75 (نیمهٔ گمشدهٔ انبارِ ابزار + شکارِ باگ‌های build.sh) — گزارشِ میدانیِ پس ازِ v0.9.74

گزارشِ میدانیِ v0.9.75 — «هنوزم دقیقا همون مشکل رو داره به اضافه ی اینکه یکم باگی تر شده انگار درست کار نمیکنه؛ یه دور کل کدشو ببین هرچی باگ میتونی ازش در بیار» — ترنسکریپتِ ترمینالِ پیوست، دو بیماریِ جدا را نام می‌برد و یک شکارِ کاملِ باگ رویِ خودِ build.sh.

### ریشهٔ «همون مشکل»: runtime هم دانلود می‌شد، آخرِ کار (build.sh)

- **تشخیص:** هر چهار اجرای ترنسکریپت، تست‌ها و کامپایل را پاس می‌کردند و درست در **آخرین خط** می‌مردند: «Failed to download runtime: server returned status code 0» — انبارِ v0.9.73/74 فقط نیمهٔ اولِ وابستگیِ شبکه (خودِ appimagetool) را کَش می‌کرد؛ در لحظهٔ بسته‌بندی، خودِ ابزار runtime-type2 را از GitHub می‌گرفت و رویِ شبکهٔ ناپایدار کلِ بیلدِ ده‌دقیقه‌ای را دور می‌ریخت. **runtime حالا همان قراردادِ انبار را دارد:** در پیش‌پروازِ زودهنگام تأمین می‌شود (قبل از تست و کامپایل — درسِ v0.9.74 رویِ وابستگیِ شبکهٔ دوم)، اتمیک و ELF-راستی‌آزمایی می‌شود، و خطِ بسته‌بندی `--runtime-file` می‌گیرد تا ابزار **هرگز** به شبکه دست نزند.
- **بازیابیِ آفلاین:** اگر دانلود شکست بخورد، هر AppImage تایپ-۲ِ رویِ همین ماشین runtime خودش را «اهدا» می‌کند — خودِ appimagetoolِ انبار، بیلدهای قبلی رویِ Desktop/Applications/AppImages/Downloads/پوشهٔ پروژه (جدیدترین اول): فایلِ تایپ-۲ یعنی رشتهٔ بایت‌های runtime + اسکوش‌اف‌اس؛ هرچی قبل از جادویِ `hsqs` است خودِ runtime است. بعد از یک اجرای موفق، بیلد برای همیشه بی‌نت کار می‌کند.
- **دانلودهای مهارشده:** هر دو دانلودِ انبار حالا `--connect-timeout 15 --max-time/retry` دارند — شبکهٔ لَوس دیگر بیلد را هنگ نمی‌کند.

### مرگِ خاموشِ تصادفی: rulet روسیِ SIGPIPE (build.sh)

- **تشخیص (بازتولید شد):** `ldd --version | head -n1` زیرِ `set -euo pipefail` رولتِ روسی است — هر وقت head بعد از خطِ اول لوله را ببندد و ldd هنوز در حالِ نوشتنِ بلوکِ کاپیرایت باشد، ldd با SIGPIPE (۱۴۱) می‌میرد، انتساب شکست می‌خورد و `set -e` اسکریپت را **بی‌صدا** همان‌جا می‌کُشد. در sandbox با نرخِ ~۱ از ۵ بازتولید شد — و در ترنسکریپتِ کاربر، **سه اجرا از چهار** دقیقاً بعد از «Host platform: Linux» (همین خط!) بی‌هیچ پیامی مردند؛ اجرای چهارم از مسابقهً راسا رد شد و تا انتها رفت. خطِ «kitten failed with exit status 141» هم داغِ همین مرگِ ناگهانی بود (واکنشِ ابزارِ prompt خودِ ترمینال به خروجِ abrupt)، نه باگِ build.sh.
- **درمان:** نسخهٔ glibc از رشتهٔ captured پارس می‌شود — بدونِ هیچ لوله‌ای؛ ۳۰۰ تکرارِ متوالی، صفر مرگ. همین درمان برای خواندنِ نسخه از Cargo.toml و rustc و کاوشِ interpreter با readelf (که با `|| true` مهار شد).
- **پیش‌پروازِ libxdo:** کاوش حالا دایرکتوریِ multiarch دیبیان‌خانواده (`/usr/lib/<arch>-linux-gnu`) را هم می‌شناسد — قبلً ماشین‌های Debian/Ubuntu با libxdo-dev نصب‌شده هم «missing» اعلام می‌شدند چون پروب فقط `/usr/lib` خام را می‌گشت.

### بقیهٔ شکار (build.sh)

- **مسیرِ خروجیِ غلط در پیامِ پایانی:** پیامِ «✔ … Output:» برای بیلدِ native پسوندِ `-native` را نمی‌گفت و فایلی را نشان می‌داد که وجود ندارد — درست‌شد.
- **Categories با یک دستهٔ اصلی:** `Network;Monitor;` به‌جای سه دستهٔ اصلیِ پشت‌سرهم — hintِ دوباره‌ی appimagetool («might appear more than once in the application menu») در هر بیلد چاپ می‌شد.
- **Ctrl-C پاک‌سازی می‌کند:** trap روی INT/TERM هم نشست — exit trapِ تنها، بعد از سیگنال اجرا نمی‌شد و یک بیلدِ نیمه‌کاره یک AppDir کاملِ ~۱۰۰MB در انبار جا می‌گذاشت.

- قرارداد: باتریِ `v0975_the_runtime_shed_and_the_pipefree_preflight` (۲۵+ ادعا: جایگاهِ زودهنگامِ runtime نسبت به `cargo test`، ELF-راستی‌آزمایی، `--runtime-file`، بازیابیِ hsqs با magic تایپ-۲، دایرکتوری‌های دونور، خطوطِ pipe-free همهً خوانده‌های نسخه، multiarch، پسوندِ خروجی، Categories، timeoutهای curl، trap سیگنال) + هارنسِ bashِ هفت‌حالته برای انبارِ runtime (fresh / reuse / heal / استخراجِ آفلاین با دونورِ واقعی / انتخابِ جدیدترین دونور / شکستِ بی‌دونور / پاسخِ ربوده‌شده) + هارنسِ هشت‌حالتهٔ v0.9.73 همچنان سبز. بامپِ نسخه: Cargo.toml، چهارِ Cargo.lock، ۹ پینِ قرارداد.



## 0.9.74 (پالیشِ آخر: انبارِ ابزارِ زودهنگام + چنج‌لاگِ واقعی + سطلِ زبالهٔ بروزرسانی + اسکرولِ میرورها) — گزارشِ میدانیِ پس ازِ v0.9.73

گزارشِ میدانیِ v0.9.74 — «هنوز build.sh هر بار موقعِ کامپایل دانلود میکنه اون appimage tool رو؛ اینبار یه بار کامپایل کردمش بعد نت خاموش کردم دوباره کامپایل کردم و نوشت نتونسته دانلود کنه / بهتره هر بار که اپدیت میکنی اپ رو اون پیامِ اپدیت که مینویسه change log رو بنویسی، الان سه نسخه اس این اپدیت نمیشه / اون پاپ‌آپی که میگه app رو اپدیت کن وقتی میزنی update باید کپی کرده باشه و اون نسخه‌ای که الان اجرا میشه رو پاک کنه کنه، اینکارو نمیکنه / بخشِ میرورهای فعلیِ لینوکس استایلش اپدیت نیست مثلِ جزیره‌های شبکهٔ داخلیِ داشبورد، اسکرول نداره و همه‌چی رو با هم نشون میده» — چهار پالیشِ پایانی، یک نسخه.

### انبارِ ابزار، این بار درست (build.sh)

- **ریشه‌یابیِ واقعی:** آزمایشِ خودِ کاربر (کامپایل با نت، قطعِ نت، کامپایلِ بعد) ثابت کرد دانلودِ v0.9.73 **آخرِ کارِ بیلد** اجرا می‌شد — بعد از تست‌ها و کامپایل و self-check. اولین بیلدی که جایی از همین مسیر می‌شکست (یا نیمه‌کاره می‌ماند) ابزار را هرگز کَش نمی‌کرد و بیلدِ بی‌نتِ بعدی چیزی برای استفاده نداشت. **انبار حالا در پیش‌پرواز است** — قبل از تست و کامپایل: یک اجرا با نت، ابزار را برای همهٔ اجراهای بعدی کَش می‌کند، فارغ از اینکه آن بیلد کجا تمام شود.
- **راستی‌آزماییِ ELF پیش از ورود:** پاسخِ ۲۰۰ِ ربوده‌شدهٔ ISP (صفحهٔ HTML به‌جای باینری) دیگر هرگز واردِ انبار نمی‌شود — فقط فایلِ executable و بالایِ ۱۰۰KB با جادویِ `7f 45 4c 46` جابه‌جا می‌شود؛ دانلودِ خراب چیزی در انبار به جا نمی‌گذارد و پیامِ خطا مسیرِ دقیقِ انبار را می‌گوید. هارنسِ هشت‌حالته (fresh / reuse با صفرِ فراخوانِ curl / adopt از مکانِ قدیمی / heal از فایلِ زباله / heal از بیتِ +x گم‌شده / شکست بدونِ سیستم / fallback به سیستم / **پاسخِ ربوده‌شده**) همه سبز.

### چنج‌لاگِ واقعی در پاپ‌آپِ بروزرسانی (services/release_notes.rs)

- **CHANGELOG.md داخلِ باینری می‌نشیند** (`include_str!`) و `changelog_notes` رشتهٔ نسخه‌هایِِِ بینِِِ نصب‌شده وِِِِِِِِ اجرایِ فعلی را زنده برش می‌زند: به‌ازایِ هر نسخه «شماره — عنوان» + تا ۴ بولتِ همان بخش، با همانِ سقف‌هایِ لیستِ remot (۲۴ خط · ۲۲۰ نویسه). دیگر هیچ متدِ دست‌نویسی وجود ندارد که هر ریلیز یادش برود — **لیست با خودِ اپ بروز می‌شود** («الان سه نسخه اس این اپدیت نمیشه» ریشهٔ همین فراموشیِ سه‌نسخه‌ای بود).
- ارقام فارسیِ خودکار در فارسی؛ برشِ خالی (درختِ dev بدونِ بخش) به همانِ لیستِ ایستایِ قدیمی fallback می‌کند؛ پاپ‌آپِ remot همچنان متنِ خودِ ریلیزِ گیتهاب را می‌گیرد — باینریِ قدیمی راهی به دانسته‌های نسخهٔ جدید ندارد. تستِ پارسر روی فایلِ واقعی: خطِ اول دقیقاً نسخهٔ همین بیلد را نام می‌برد.

### سطلِ زباله بعد از بروزرسانی (services/updater.rs)

- **✓ روی پاپ‌آپ حالا مثلِ تیکِ دیالوگِ نصب عمل می‌کند:** بعد از فرودِ نسخهٔ جدید، خودِ فایلِ در حالِ اجرا (همانِ دانلودز) هم به سطلِ زبالهٔ freedesktop می‌رود — با همانِ گاردها: کپی‌ای که نشد (اجرای مستقیم از پوشهٔ نصب) پاک‌کاری‌ای نمی‌خواهد؛ فایلی که مسیرِ walk خودش به سطل فرستاده دو بار جابه‌جا نمی‌شود؛ شکستِ حرکت بی‌صدا می‌ماند و فایل سرِ جای خود می‌ماند. `UpdateReport.source_trashed` در `perform_update` محلیِ خودش set می‌شود (مسیرِ remot منبعش دانلودِ موقتِ دورریز است — حذفش با خودِ فراخوان است) و یادداشتِ «نصب شد» صادقانه اضافه می‌کند: «؛ نسخهٔ در حال اجرا هم به سطل زباله رفت».

### اسکرول برای میرورهای فعلی (pages.rs + main.css)

- جزیرهٔ **Current mirrors** به خانوادهٔ جعبه‌هایِ اسکرولِ داشبورد پیوست: `.current-mirrors-scroll` با همانِ هندسهٔ پنج‌ردیفه (۲۸۰٫۵px لاتین / ۲۹۱٫۷px فارسی، مقیاس‌پذیر با فونت)، همانِ لاینِ رزروشدهٔ اسکرول‌بارِ چپِِ کِشیده و همانِ ردیف‌هایِ `.provider-row` — به‌جایِِِ بریزاندنِِِِ کلِ آینه‌ها با هم («اسکرول نداره و همه‌چیو نشون میده»). ردیف‌ها جهتِ خودِ اپ را نگه می‌دارند؛ rtl رویِ جعبه فقط جایِ اسکرول‌بار را چپ پارک می‌کند، مثلِ جزیره‌هایِ شبکهٔ داخلی.

- قرارداد: باتریِ `v0974_…` (۲۵+ ادعا: include_str چنج‌لاگ، برشِ بازه، fallback، پرچمِ source_trashed و دو call-site، گاردهایِ mover، کلاسِ اسکرول و هندسه‌اش، جایگاهِ زودهنگامِ انبار با مقایسهِٔ آفست نسبت به `cargo test`، راستی‌آزماییِ ELF) + ۶ تستِ درون‌فایلیِ release_notes (لبه‌هایِ بازه، سقف‌ها، فایلِ واقعی، هدینگِ بدونِ پرانتز) + ۳ تستِ درون‌فایلیِ سطلِ زباله (با mover ضبط‌کننده) + تستِ i18n (برشِ واقعی + ارقامِ فارسی + عبارتِ سطل در هر دو زبان) + هارنسِ bash هشت‌حالته. بامپِ نسخه: Cargo.toml، چهارِ Cargo.lock، ۹ پینِ قرارداد.

## 0.9.73 (انبارِ ابزار: دانلودِ یک‌بارهٔ appimagetool + پاسخِ ممیزیِ SakuraDevInv) — گزارشِ میدانیِ پس ازِ v0.9.72

گزارشِ میدانیِ v0.9.73 — «حس میکنم build.sh میاد چیزایی مثل appimage tool رو دانلود میکنه دوباره هر بار کامپایل میکنی. بیا اینم کاری کن که بیاد یه بار دانلودش کنه توی پوشه ی sakuradevinv بزارش توی یه پوشه بعد موقع کامپایل اون پوشه رو نگاه کنه اگه اونجا بود این ابزار که دیگه دانلودش نکنه از همون استفاده کنه اگه نبود هم دانلودش کنه بزاره توی این پوشه. حس میکنم بعد اپدیتی که برای build.sh کردی کد قبلی یکم تغیر کرده دیگه از sakuradevinv درست استفاده نمیکنه. یه چک بکن کدشو» — دو خواسته: یک ممیزیِ صادقانه و یک انبارِ ابزارِ شکست‌ناپذیر.

### ممیزی اول: کدِ SakuraDevInv دست‌نخورده ماند

قبل از هر تغییری، دو نسخهٔ تحویل‌شده diff شدند: بینِ build.sh و v0.9.72 **فقط جابه‌جاییِ گزینه‌های منو** (Native به اول) فرق دارد — منطقِ خودِ inventory، `CARGO_HOME`، `CARGO_TARGET_DIR` و دانلودِ appimagetool هیچ تغییری نکرده بود. حسِ «دیگه درست استفاده نمیکنه» از جایی می‌آمد که واقعاً بود ولی جای دیگری: **اسکریپتِ قدیمی هیچ‌وقت نمی‌گفت ابزار را از انبار برداشته** — وقتی کَش کار می‌کرد سکوتِ مطلق بود و فقط لحظهٔ دانلود حرف می‌زد؛ و سراغِ `PATH` را قبل از انبار می‌برد. این نسخه هر دو را برمی‌گرداند و رو می‌کند.

### انبارِ ابزار (SakuraDevInv/tools)

- **یک پوشهٔ صریح، اولویتِ اول:** `SakuraDevInv/tools/` از این به بعد تنها خانهٔ appimagetool است — تنها چیزی که build.sh دانلود می‌کند (کِرِیت‌ها در `SakuraDevInv/cargo` می‌مانند و target در `SakuraDevInv/target`). ترتیبِ نگاه: **اول انبار، بعد هیچ‌چیز** — `PATH` دیگر کَش را سایه نمی‌کند («اگه اونجا بود این ابزار که دیگه دانلودش نکنه از همون استفاده کنه»).
- **دانلودِ اتمی:** فایل اول در `.part` می‌نشیند و بعد از `chmod +x` با `mv` به جای اصلی می‌رود — یک دانلودِ نیمه‌کاره دیگر هرگز نمی‌تواند کَشِ نسخهٔ بعد را مسموم کند؛ خطای شبکه چیزی در انبار باقی نمی‌گذارد.
- **صحت‌سنجیِ ELF:** کَشِ معتبر باید executable و غیرخالی و بالایِ ۱۰۰KB و با جادویِ `7f 45 4c 46` شروع شود — فایلِ ناقص یا خراب دقیقاً **یک** دانلودِ تازه خودش را درمان می‌کند، نه بیشتر.
- **تبعیتِ مکانِ قدیمی:** کپیِ موجود در `SakuraDevInv/appimagetool/` (از v0.9.14) adopt می‌شود و به انبارِ تازه منتقل — هرگز دوباره دانلود نمی‌شود؛ پوشهٔ خالیِ قدیمی هم جمع می‌شود.
- **مصرّ به دیده‌شدن:** هر بیلد روی صفحه می‌گوید ابزارش از کجا آمده — «✔ cached in the tool shed (reused, nothing downloaded)» یا «downloaded ONCE» یا fallback به appimagetoolِ سیستمِ وقتیِ شبکه ناتوان است (بیلد هرگز به‌خاطرِ دانلودِ شکست‌خورده قفل نمی‌شود؛ فقط وقتی نه انبار کار کند نه سیستم است که با پیامِ روشن می‌ایستد).
- **بیانیهٔ انبار:** گزارشِ budget انتهای بیلد حالا `tools` را هم جدا می‌شمارد؛ `--prune-inventory` صریح می‌گوید کَشِ کِرِیت‌ها و انبارِ ابزار هر دو می‌مانند («nothing re-downloads»).
- **--help تمام‌قد:** بازهٔ خشکِ `sed -n '2,87p'` که با رشدِ هدر قدیمی شده بود و یادداشت‌های asset-check را ساکت می‌بری، با بازهٔ نشانگری تا `set -euo pipefail` عوض شد — help از این به بعد خودش را با هدر هماهنگ نگه می‌دارد.
- قرارداد: هارنسِ state-machine هفت‌حالته (`scripts/test_tool_shed_v0973.sh` بیرون از درختِ پروژه) — fresh، reuse (صفرِ فراخوانِ curl)، adopt (صفرِ فراخوان)، heal از فایلِ زباله، heal از بیتِ +x گم‌شده، شکستِ دانلود بدونِ سیستم (exit 1 بدونِ .part) و fallback به سیستم — همه سبز. `bash -n` سبز.

### پاسخِ سؤالِ مسیرها (ممیزیِ بلوپرینت §2.1)

بک‌اند (netscope-core) دقیقاً روی قواعدِ بلوپرینت ایستاده است: `AppPaths::discover` سه ریشهٔ XDG را با هویتِ `SakuraSuit/sakura_netscope` می‌سازد — تنظیمات در `~/.config/SakuraSuit/sakura_netscope/` (settings.toml، providers.conf، speedtest.conf، configs.toml، npv_passwords.json، traffic_prefixes.json، target_prefixes.json، ssh_history.tsv، install-manifest.toml، terminal-tasks/، ssh-key-vault/)، داده‌های ماندگار در `~/.local/share/SakuraSuit/sakura_netscope/` (netscope.log) و کَش در `~/.cache/SakuraSuit/sakura_netscope/` — هر سه با مجوزِ 0700. هر دو فرانت‌اند از همان `AppPaths` هسته سوار می‌شوند، پس این چیدمان با آپدیتِ GUI/TUI عوض نمی‌شود؛ تنها نوشتارهای بیرونی، انتگریشنِ دسکتاپ است (entry در `~/.local/share/applications` — استانداردِ خودِ XDG) و مقصدِ نصبِ AppImage که انتخابِ کاربر است.

## 0.9.72 (قفل‌های NPV می‌شکنند با پسوردِ خودت + جزیرهٔ پیشرفت + سه فیکس پنهان) — گزارشِ میدانیِ پس ازِ v0.9.71

گزارشِ میدانیِ v0.9.72 — «یه سری باگ هست هنوز توی بخش configs که اینا باید درست بشه: دکمهٔ cancel کار نمیکنه یعنی کنسل نمیکنه به کل / وقتی داره fetching remote sources میکنه نمیشه دید چندرصد کارش انجام شده و موفق بوده — یدونه جزیرهٔ دیگه مابین جزیرهٔ output و file results درست کنه که فقط وقتی مشغوله با انیمیشنِ گل و زیرش بگه از ۱۰ تا endpoint چندتا چک شده، چندتا موفق، چندتا ناموفق و چند درصد / فایل‌های npv قفل‌شده رو نمیتونه باز کنه — دکمهٔ passwords بین npv و copy all که یه صفحه باز کنه برای لیست پسوردهای prefix با اسم و آیکونِ سفارشی، برنامه به‌ترتیب همه رو امتحان کنه تا فایل از قفل دربیاد، برای هر کانفیگِ locked / دکمهٔ show author information کنار locked که پیامِ فایل npv رو نشون بده / متنِ گزینهٔ نصب بشه "اضافه کردن به لانچر" / توی build.sh من ۲ ۱ ۱ میزنم بیا اینا بشن گزینهٔ اول» — شش خواسته، یک نسخه، به‌علاوهٔ سه خطای کامپایلِ پنهان که گزارشِ کاربر یکی را دیده بود و دو تای دیگر پشتِ همان پنهان بودند.

### باز کردنِ قفلِ NPVS با پسوردهای خودِ کاربر (services/npvs_unlock.rs)

- **درگاهِ کاملِ مسیرِ known-passphrases مرجع:** کلِ رمزنگاری این بار درونِ فایل و بدونِ هیچ وابستگیِ تازه پیاده شد — SHA-256 با midstate، HMAC، PBKDF2-HMAC-SHA256 (تا ۲۰۰هزار دور)، HKDF، بلوکِ ChaCha20، و Poly1305 با اندام‌های ۲۶بیتی (الگوریتمِ donna). **صحت‌سنجیِ متقاطع، نه خود‌آزمایی:** بردارهای RFC 8439/4231/5869 و FIPS 180 + دو فیکسچرِ کاملِ Gen-1 و Gen-2 که با JavaScriptِ خودِ مرجع ساخته و با npvsPhase2Decode همان «unlocked · creator-passphrase» تأیید شدند (scripts/gen_npvs_fixtures.cjs) — تست‌های Rust همین فایل‌ها را باز می‌کنند. مرزِ امنیتی مثلِ مرجع پابرجاست: فقط پسوردهایی که کاربر از قبل دارد، عیناً و به‌ترتیبِ خودش، هیچ حدس و جهشی ساخته نمی‌شود و شکستِ تگ یعنی همان «قفل می‌ماند».
- **Gen-1 و Gen-2 واقعی:** KDK با PBKDF2 از رویِ salt و دورهای فایل، تگِ DEKِ پیچیده شکانده می‌شود؛ بعد Gen-1 کلِ بدنه را با AADِ هدرِ JSON باز می‌کند و Gen-2 متادیتای رمزنگاری‌شده، رکوردهای NPF با کلیدهای HKDFِ مستقل و جدولِ sentinel ۶۵۵۳۵ را با جانشینیِ npvs1: و فیلدهای عددی — دقیقاً npvsSubstitute مرجع — بازسازی می‌کند. مسیرِ «هرچه روشِ فایل passphrase نیست» صادقانه NotApplicable برمی‌گردد، نه «پسوردِ غلط».
- **موتورِ امتحانِ فهرست:** `try_passphrases` به‌ترتیبِ فهرست می‌رود، بینِ دورهای پرهزینهٔ KDF پرچمِ لغو را می‌خواند و `(شمارهٔ تلاش، کل)` را زنده گزارش می‌کند. گزارشِ موفقیت **نامِ** پسورد را می‌گوید («باز شد با «main»»)، هرگز خودِ راز را.

### کانفیگز: پسوردها در جریانِ اسکن، اطلاعاتِ نویسنده، جزیرهٔ پیشرفت

- **«پسوردها» بینِ NPV و Copy all:** دیالوگِ مدیرِ پسورد با ردیفِ افزودن (نام + پسوردِ ماسک‌شده + انتخابگرِ آیکون از همان پالتِ ✿ ● ♞ ⚓ …) و حذفِ هر ردیف؛ فهرست تا ۱۲۸ پسوردِ ۲۵۶نویسه‌ای و در `npv_passwords.json` فقط-خواندنی-برای-مالک (0600) می‌نشیند — راز هرگز لاگ نمی‌شود. اسکنِ NPV فهرست را با خود می‌برد: هر فایلِ قفل‌شده همه را به‌ترتیب امتحان می‌کند، موفقیتِ هر فایل **پسوردِ برنده را برایِ فایل‌های بعدی صدرِ فهرست می‌کند** (رفتارِ promote-first مرجع — یکِ دورِ KDF در هر فایل صرفه‌جویی) و ردیفِ نتیجه نشان می‌دهد با کدام نام باز شد؛ هرچه باز نشد مثلِ قبل «قفل‌شده» می‌ماند و فایل دست‌نخورده محفوظ است.
- **«اطلاعاتِ نویسنده» کنارِ قفل‌شده:** پیامِ بارگذاریِ فایل npv — فیلدهای خوانای هدرِ متنِ Gen-1 (note/author/title/…، هرگز بلوک‌های رمز) و برایِ Gen-2 کارتِ شناساییِ ساختاری (config id، دورهای KDF، گیرندگان، حجمِ بدنه) — در دیالوگِ خودش؛ چیزی که بدونِ هیچ کلیدی خوانده می‌شود، صادقانه جدا می‌شود.
- **جزیرهٔ پیشرفتِ میانِ خروجی و نتیجهٔ فایل‌ها:** متنِ Ready دیگر جابه‌جا نمی‌شود؛ وقتی کار می‌ running است جزیره‌ای جدا با همان گلِ چرخانِ مرکزِ به‌روزرسانی بالا می‌آید و زیرش برایِ fetch **ریلِ درصد + «اندپوینت‌ها: بررسی‌شدهٔ ۳ از ۱۰ · موفق: ۲ · ناموفق: ۱ · ۳۰٪»** (مخرج = تعدادِ اندپوینت‌های فعالِ تنظیمات) و برایِ اسکن شمارنده‌های زندهٔ پوشه/فایل به‌علاوهٔ خطِ «پسوردها: ۴ از ۲۰ · file.npvs». نتیجهٔ فایل‌ها به جزیرهٔ خودِ خودش رفت تا آن جزیره واقعاً «مابینِ» بنشیند.
- **فیکسِ واقعیِ Cancel:** پرچمِ لغو حالا **درونِ پرواز** خوانده می‌شود — هر درخواستِ fetch در `tokio::select!` با نگهبانِ ۲۵۰میلی‌ثانیه‌ای مسابقه می‌دهد، پسِ فشارِ لغو آیندهٔ درخواست همان لحظه رها می‌شود (قبلاً فقط بینِ اندپوینت‌ها چک می‌شد و یکِ اندپوینتِ آویزان تا سقفِ timeout همه چیز را گروگان می‌گرفت).

### سه خطای کامپایلِ پنهان + پالایش‌های هم‌راستا

- **E0061 (گزارشِ کاربر):** فراخوانیِ `install_done_note` درِ TUI آرگومانِ `trashed` را نمی‌گرفت — با `false` (نصبِ دسکتاپِ TUI هیچ نسخه‌ای به سطل نمی‌فرستد) کامل شد. دو خطایِ دیگر پشتِ همین پنهان بودند (بیلدِ TUI زودتر می‌شکست و cargo کارِ GUI را ناتمام می‌گذاشت): **E0277** `i64::from(u64)` درِ چکِ زمان‌بندیِ آپدیت → cast امن (مقادیر ۰..۷)؛ **E0308/E0382** درِ دیالوگِ نصبِ صفحهٔ راه‌اندازی (prop مقدارِ Texts و `settings` منتقل‌شده) → کپیِ صریح و خواندنِ زندهٔ سیگنال. این نسخه با toolchainِ ۱.۱۰۰ درِ سندباکسِ بدونِ root (پیشوندهای GTK با ۲۹۰ بستهٔ deb) کامل کامپایل و تست شد.
- **«اضافه کردن به لانچر»:** متنِ گزینهٔ .desktop درِ هر دو زبان جایگزین شد (en: «Add to launcher»).
- **منویِ build.sh:** «AppImage نیتیو» گزینهٔ اول و دیفالتِ منو شد — مسیرِ روزانهٔ «۲ ۱ ۱» حالا Enter، Enter، Enter است؛ مسیرِ پرچم‌دار و غیرترمینالی همان دیفالتِ تاریخیِ bundle را نگه داشتند. یک باطریِ قراردادِ کهنه (v0923) هم که v0.9.71 پشتِ خطایِ کامپایل جا گذاشته بود صادقانه به‌روز شد.
- قرارداد: باتریِ v0972 (ده‌ها ادعا: حضورِ رمزنگاریِ درون‌فایل، فیکسچرهای مرجع، ترتیبِ دکمه‌ها، جزیرهٔ پیشرفت، دیالوگِ پسوردها، select!ِ لغو، متنِ لانچر، درگاهِ TUI) + ۹ تستِ درون‌فایلیِ رمزنگاری (بردارهای RFC و فیکسچرهای مرجع) + ۴ تستِ یکپارچگیِ configs (بازشدنِ Gen-1/Gen-2، ارتقایِ صدرِ فهرست، لغو) + پیمانکاریِ persistence (رفت‌وبرگشتِ 0600 و سقف‌ها) + بازنویسیِ سه ادعایِ نسخه درِ قراردادها. تست‌ها: core ‏۴۳۹ (۳۳۱+۱۴+۶۶+۲۰+۸)، gui ‏۲۶، launcher ‏۵، tui ‏۱۱۲ — همه سبز، `cargo check --workspace --locked` سبز.

## 0.9.71 (شکوفاییِ دومِ دیالوگِ نصب: انتخابِ پوشه + سطلِ زباله + زمان‌بندیِ چک) — گزارشِ میدانیِ پس ازِ v0.9.70

گزارشِ میدانیِ v0.9.71 — «تنها چیزی که مونده به نظرم اپدیت ظاهر صفحه ی نصب عه یکم انگار ظاهرش خرابه و قدیمی ظاهرش رو به روز کن بر اساس دیزاینی که داریم خودمون الان برای اپ. یه گذینه اضافه کن که بشه تایین کرد کجا نصب بشه appimage یعنی فقط دوتا پوشه نداشته باشیم، گذینه‌ای به اسم choose installation folder که زدنش فایل پیکر سیستم رو باز کنه و بپرسه کدوم پوشه نصب شه. تیک هم باشه که دیفالت روشنه و بعد از کپی و نصب، این نسخه که در حال اجراس رو بندازه توی trash (مثلا از تو دانلود اجراش کردم و نصبش کردم، اون نسخه‌ی توی دانلودز بره سطل زباله). یه تنظیمات هم اضافه کن به install که توی دراپ‌داون بشه انتخاب کرد بین ۱ روز ۳ روز ۵ روز ۷ روز یا هیچ‌وقت، بعد خودکار برای اپدیت بگرده و اگه بود پاپ‌آپ نشون بده — دیفالتش هم هیچ‌وقته» — چهار خواسته، یک نسخه.

### چهرهٔ جدیدِ دیالوگِ نصب

- **یک کامپوننت، دو جریان:** نشانه‌گذاریِ تکراریِ دیالوگ در «درباره» و «راه‌اندازیِ اولین‌بار» حذف شد و جای خودش را `InstallDialog`ِ مشترک داد — دو صفحه از این به بعد هم‌شکل‌اند و هم رشد می‌کنند. زبانِ بصری همان مرکزِ به‌روزرسانی است: سربرگِ مدالیونِ ۴۴px با گلِ ✿ و هالهٔ primary، زیرعنوانِ یک‌خطی، **سه بخشِ برچسب‌دار** («برنامه کجا نصب شود» / «یکپارچه‌سازی با دسکتاپ» / «به‌روز نگه‌داشتن») با حروفِ کوچکِ بزرگِ secondary، و دکمه‌های ✓/✗ِ آیکنیِ خودِ مرکز به‌جای دکمه‌های قدیمی — دیالوگِ نصب و دیالوگِ آپدیت حالا یک خانواده‌اند. پهن‌تر (۴۸۰px)، گوشه‌های ۱۶px، خطِ بالایِ ردیفِ اکشن‌ها، و متریال‌های Aero/Aqua مدالیون و دکمهٔ انتخابِ پوشه و خطِ جداکننده را هم می‌پوشانند.

### انتخابِ پوشهٔ نصب (فایل‌پیکرِ سیستم)

- **`InstallFolder`:** `Applications` / `AppImages` / `Custom(PathBuf)` — گزینهٔ «انتخاب پوشهٔ نصب…» با فایل‌پیکرِ بومیِ سیستم (همان rfdِ پرتالِ xdg که انتخابگرِ پوشه‌هایِ VPN سوار است) باز می‌شود؛ پوشهٔ چیده‌شده ردیفِ سومِ رادیویی می‌شود و مسیرش verbatim و یک‌خطی (ltr، ellipsis) نشان داده می‌شود — دو پوشهٔ استاندارد همیشه یک کلیک فاصله دارند. `InstallOptions.copy_destination` جای `copy_to_home` نشست و entry/شورتکات/wrapper به کپیِ همان پوشه اشاره می‌کنند.
- **کشفِ واحد:** `updater::discover_installed_copies()` (دو پوشهٔ خانه + هدفِ entry + هدفِ wrapper) حالا یک فهرستِ واحدِ «نسخه‌هایِ نصب‌شده» است که هم صفحهٔ «حذفِ نصب» (کپیِ پوشهٔ سفارشی هم لیست می‌شود) و هم walkِ پلنِ آپدیتِ دور می‌خوانند — هرچه install بسازد، uninstall پاک می‌کند و update جایگزین می‌کند.

### تیکِ سطلِ زباله (دیفالتِ روشن)

- **بعد از کپیِ تازه:** `trash_source` (روشن، درِ همان بخشِ انتگریشن) وقتی کپیِ AppImage درِ پوشه فرود آمد، **نسخهٔ در حالِ اجرا** (همان فایلِ دانلودز) را با همان `trash_file`ِ v0.9.63 به سطلِ زبالهٔ freedesktop می‌فرستد — هرگز وقتی کپی انجام نشد (فایلِ در حالِ اجرا خودش نصب است)، هرگز خودِ مقصد، و شکستِ حرکت بی‌صدا می‌ماند و فایل می‌مانَد. هستهٔ خالصِ `trash_running_original` با moverِ پارامتری درون‌فایلی تست می‌شود (بدونِ لمسِ سطلِ واقعی) و یادداشتِ «نصب شد» صادقانه اضافه می‌کند: «· نسخهٔ در حالِ اجرا به سطلِ زباله رفت». تا وقتی تیکِ کپی خاموش است ردیفِ تیک هم dim می‌شود.

### زمان‌بندیِ چکِ آپدیت (۱/۳/۵/۷ روز یا هیچ‌وقت)

- **دراپ‌داون درِ بخشِ «به‌روز نگه‌داشتن»:** SakuraSelect با پنج پله — «هیچ‌وقت» (دیفالت، همون‌طور که گزارش خواست)، «هر روز»، «هر ۳/۵/۷ روز» (ارقامِ فارسیِ محلی) — و زیرش توضیحِ «در شروع برنامه · ریلیزهای گیتهاب». انتخاب **همان لحظه ذخیره می‌شود** (هر دو shell: درباره و setup).
- **چکِ خودکار درِ شروع:** اگر بازهٔ چیده‌شده از آخرین چکِ ثبت‌شده گذشته باشد، برنامه بی‌سروصدا `releases/latest` را می‌پرسد؛ **فقط نسخهٔ جدیدتر پاپ‌آپِ کلیک‌شدنیِ «یک به‌روزرسانی در دسترس است» را باز می‌کند** (همان Availableِ v0.9.70 — کلیک = دانلود + نصب)، هر جوابِ دیگر ساکت می‌ماند. مهرِ زمانِ `update_last_checked_unix` فقط بعد از چکِ پاسخ‌گرفته نوشته می‌شود — خطایِ شبکه مهر را نمی‌نویسد تا اجرایِ بعدی دوباره تلاش کند. پلنِ localِ استارتاپ صحنه را اول می‌گیرد؛ releaseِ دور منتظر می‌مانَد و دکمهٔ «به‌روزرسانی» راهِ ورودش است. `validate()` مقادیرِ دست‌کار را روی پنج پله snap می‌کند.
- قرارداد: باتریِ `v0971_the_install_dialogs_second_bloom…` + باتری‌های درون‌فایلیِ جدید (desktop_entry×۲: مسیرِ verbatimِ پوشهٔ سفارشی و قواعدِ سطلِ زباله؛ settings×۱: دیفالتِ هیچ‌وقت + snapِ پله‌ها + رفت‌وبرگشتِ مهر؛ i18n×۱: کپیِ دو زبانِ بخش‌ها/تیک/دراپ‌داون + پنج پلهٔ متمایز) + بازنویسیِ باتریِ کپیِ نصب برای نُتِ سطلِ زباله. تست‌ها به‌روزشده درِ قراردادِ منبع.

## 0.9.70 (مرکزِ به‌روزرسانی: دکمهٔ سه‌چهره + چکِ گیتهاب) — گزارشِ میدانیِ پس ازِ v0.9.69

گزارشِ میدانیِ v0.9.70 — «الان اپدیت local داریم که عالی کار میکنه ولی بهتره کاری کنیم که دکمه ی install توی about اینطوری کار کنه… دکمه ی install میتونه بین سه حالت update و install و installed عوض میشه… وقتی نصب کرد میشه installed… یدونه منو باز میشه جدید که توش انیمیشن loading نشون میده از گل ساکورا که میچرخه توی یه دایره و میگه looking for an update بعد میاد گیتهاب منو نگاه میکنه بخش release رو… اگه بود میگه an update avalible بعد اگه اونجا روی نوشته که نوشت کلیک شد اپدیت رو دانلود میکنه و نصب میکنه… حالا برای حالت update… یا حالت installed یدونه اپدیت پیدا کرده ولی کاربر نخواسته اپدیت کنه اومده بیرون، یا برنامه جدید اجرا شده و نسخه اش با نسخه ی قبلی فرق داره ولی کاربر توی اون پاپ اپ اپدیت گذینه update رو نزده… زیر اینام مینوسه پچ لیست رو که چیا تغیر کرده و چیا اضافه شده. برای گیتهاب منم ادرسش اینه فعلا هیچی نداره توش ولی کم کم با نسخه ی یک گیتهاب اضافه میشه — https://github.com/cherryCTL/SakuraSmollApps» — نیمهٔ دورِ سیستمِ به‌روزرسانی: همون قراردادِ دقیقِ جایگذینیِ v0.9.63، این بار با منبعِ دانلود.

### دکمهٔ سه‌چهره

- **سه حالت، یک دکمه:** «نصب» (هیچ انتگریشنی نیست — همان دیالوگِ کلاسیکِ install)، «نصب‌شده» (چیزی نصب است — کلیک، چکِ گیتهاب را باز می‌کند) و «به‌روزرسانی» (یک آپدیت منتظر است — کلیک، همان آفر را دوباره باز می‌کند). حالتِ «نصب‌شده» را `updater::is_installed` می‌دهد: entry یا کپیِ پوشهٔ خانه یا wrapper — و بعد از هر install از دیسک بازخوانی می‌شود تا هیچ شکستِ جعلی چهره را عوض نکند. چهرهٔ «به‌روزرسانی» با رنگِ primary و نبضِ ملایمِ setting-flash چشم را می‌کشد بی‌دون فریاد.
- **دو راهِ رسیدن به چهرهٔ «به‌روزرسانی» (دو اتفاقِ گزارش):** (الف) چکِ حالتِ نصب‌شده آپدیدی پیدا کرد و کاربر بیرون آمد — release در سیگنال ماند؛ (ب) پاپ‌آپِ استارتاپِ v0.9.63 (برنامهٔ جدید اجرا شده، نسخهٔ نصب‌شده قدیمی‌تر است) رد شد — همان plan ماند. رد کردن فقط برایِ این session است؛ دکمه تا آخرِ جلسه راهِ برگشت است و بعد از Done بسته می‌شود تا دکمه به حالتِ استراحت (نصب‌شده) برگردد.

### چکِ گیتهاب (services/release_check.rs)

- **`releases/latest` با User-Agentِ واقعی** (`SakuraNetScope/0.9.70` — API گیتهاب کلاینتِ بی‌نام را رد می‌کند) و timeoutِ کوتاه. **۴۰۴ صادقانه «هنوز نسخه‌ای منتشر نشده» است** — مخزنِ cherryCTL/SakuraSmollApps فعلاً خالی است و برنامه این را همان‌طور می‌گوید، نه «به‌روز هستی». تگِ ریلیز نسخهٔ کاندید می‌شود (`v0.9.71`→`۰.۹.۷۱`؛ مقایسه عددیِ همانِ v0.9.63) و فقطِِ نسخهِِٔ اکیداً جدیدتر آپدیت است.
- **پارسرِ خالصِِ تست‌شونده:** `parse_release_check` (JSONِ fixture، بدونِ شبکه) + `version_from_tag` + `clean_note_lines` (بدنهٔ ریلیز: خطوطِ خالی حذف، بولت/هدینگ/بولدِ مارک‌داون پاک، هر خط تا ۲۲۰ نویسه و کل لیست تا ۲۴ خط — «پچ لیست» خلاصه است نه مقاله) + انتخابِ asset: اولِِ AppImageِِ منطبق با معماری (`…x86_64…`)، بعدِ هر AppImageای؛ ریلیزِ بدونِ AppImage خطایِ روشن است نه تله.
- **دانلود با پیشرفتِ بایتی:** `download_release_asset` به فایلِ یکتایِ temp استریم می‌کند، بعدِ هر chunk پیشرفت را (دریافتی/کل) کال‌بک می‌دهد — کال‌بک با مالکیتِِ `FnMut` سوار است (سیگنال‌های Dioxus نه Send‌اند نه Sync؛ همان `spawn`ِ خودِ dioxus آیندهٔ غیر-Send را می‌پذیرد) — و شمارِِ بایت را با sizeِِ اعلام‌شدهٔ ریلیز تطبیق می‌دهد؛ دانلودِ ناقص خطاست. فایلِ temp بعد از install حذف می‌شود.

### نصبِ دانلود (همان قرارداد، منبعِ دیگر)

- **`perform_update_from(source, plan)`:** همان `perform_update` ولی با فایلِ صریح — منبعِِ آپدیتِِ دور، فایلِ دانلودشده است نه AppImageِ در حالِ اجرا. مقصد، سطلِ زبالهِٔ نسخه‌هایِ قدیمی‌تر، بازسازیِ entry/شورتکات/wrapper: همه همان v0.9.63.
- **`remote_update_plan(version)`:** کشفِ نسخه‌هایِ نصب‌شدهٔ قدیمی‌تر از نسخهِٔ هدف — این بار فایلِ در حالِ اجرا هم کاندید است (منبعِ جایگزینی دانلود است، پس جایگزینیِ خودِ فایلِ در حالِ اجرا هم مجاز و بی‌خطر است: trash یعنی rename، و mount زنده می‌ماند). اگر هیچ‌چیز قدیمی‌تر نبود، پلنِ نصبِ تازه در `~/Applications` — آپدیت همیشه خانه‌ای صادقانه دارد.
- **مرکزِ به‌روزرسانیِ یکپارچه (components.rs):** همان دیالوگِ v0.9.63 حالا فازهایِ `Checking` (گلِِ ساکورایِ ✿ چرخان داخلِ دایرهٔ ringدار + «در حال جستجوی به‌روزرسانی…» + نامِ مخزن)، `Available` (تیترِِِ کلیک‌شدنیِِ «یک به‌روزرسانی در دسترس است» — خودِ تیتر accept است، همان‌طور که گزارش خواست — + خطِ نسخه + پچ‌لیستِ ریلیز + مقصد)، `Offer` (✓/✗ با سؤال و «چه چیزهایی عوض می‌شود» و پچ‌لیست — برایِ planِ local همان متن‌های v0.9.64، برایِ release از خودِ بدنهٔ گیتهاب)، `Downloading` (گلِ چرخان + ریلِ پیشرفت + «x از y مگابایت» با ارقامِ فارسی)، `Installing` و Done/Failed را دارد. Downloading/Installing راهِ خروجِ میانِ پرواز ندارند؛ چکِِ لغوشده هیچ‌چیزِ بعدی را باز نمی‌کند.
- **یک فیکسِ همراه درِ build.sh (خودآزماییِ v0.9.67 کور بود):** خودآزماییِ قابلیتِ حمل فقط «=> not found» را می‌گرفت؛ لودر رویِِ باینریِِ که وابستگیِ مستقیمش هیچ‌جا resolve نمی‌شود با «error while loading shared libraries: …: cannot open shared object file» ساکت ساقط می‌شود — بدونِ هیچ خطِ not-foundای. دقیقاً همین باعث شده بود آرتیفکتِ این بیلد (ماشینی که libxdo‌اش در prefixِ غیرپیش‌فرض بود) بی‌صدا بیرون برود. حالا هر دو شکلِ خطا خوانده می‌شوند و خانوادهِٔ سیستم‌محور (webkit/gtk) مثلِ قبل فقط هشدار می‌گیرد — فیکسِ همانِ این بیلد، دوباره بیلد شد و libxdo.so.3 همراهش آمد و «env -i AppRun --version» از طریقِ لودرِ همراه جوابِ «Sakura NetScope 0.9.70» داد.
- قرارداد: باتریِ v0970 (پنج‌ده‌ادعا: URLِ مخزن، User-Agent، صداقتِ ۴۰۴، کال‌بکِ مالکیت‌دار، تطبیقِ بایت، سه چهرهٔ دکمه، سیم‌کشیِ‌ shell، دیالوگ، رنگ‌ها درِ هر دو تم، کپیِ دو زبان) + ۱۴ تستِ درون‌فایلیِ جدید (release_check×۸: تگ‌ها، پاک‌سازیِ یادداشت‌ها، fixtureهایِ JSON، arch-matching، صداقتِِ ۴۰۴؛ updater×۵: walkِ دور که فایلِ در حالِ اجرا را نگه می‌دارد، is_installed با هر انتگریشنِ تنها، پلنِِ پیش‌فرضِِ نصبِ تازه، perform_update_from با فایلِ دانلود؛ i18n×۱: کپیِ دو زبان + سه کامپوزر). تست‌ها: core ‏۳۰۸+۱۴+۶۴+۲۰+۸، gui ‏۲۶، launcher ‏۵، tui ‏۱۰۴+۸+۳۹ — همه سبز (sandbox با toolchainِ rustup ۱.۱۰۰ و prefixِ‌ GTKِ بدونِ root: ۲۹۰ بستهٔ deb استخراج و .pcها بازنویسی شدند). پیش‌نمایشِ کاملِ شیت + Playwright: پنج سناریو (سه چهرهٔ دکمه، اسپینر، تیترِ کلیک‌شدنی، آفرِ روشن، دانلود) — گل می‌چرخد و دایره نمی‌چرخد، تیتر pointer است، ریل درِ ۶۲٪، چهرهٔ pending می‌تپد؛ VLM تأیید کرد.

## 0.9.69 (منویِ تعاملیِ ساخت: build.sh خودش می‌پرسد) — گزارشِ میدانیِ پس ازِ v0.9.68

گزارشِ میدانیِ v0.9.69 — «خیلی خب بیا اپدیت بعدی یه کاری کن. به جای اینکه بنویسم ./build.sh --whatever وقتی خود build.sh اجرا شد بهم گذینه های مختلف بده مثلا چطوری بیلد کنمش برای چه پلتفرمی بیلدش کنم و اینجور چیزا. این خیلی بهتره» — دیگر لازم نیست پرچم‌ها را حفظ باشی؛ خودِ اسکریپت می‌پرسد.

### اجرایِ خالی رویِ ترمینال = منو

- **«این اجرا چه کند؟»:** `./build.sh` بدونِ هیچ پرچمی دیگر بی‌سروصدا مسیرِ پیش‌فرض را نمی‌رود — منو باز می‌شود: **(۱) AppImage همراه (قابلِ حمل)** — همانِ `--bundle`: لایب‌های برگ، مجموعهٔ vendor، لودر و glibc همه داخلِ فایل؛ اجرا رویِ هر x86_64 لینوکسی (Arch، Mint، Ubuntu، Debian…) به بهایِ حجم؛ **(۲) AppImage نیتیو** — همانِ `--native`: فقط همین ماشین با لودر و لایب‌های خودِ سیستم، فایلِ کوچک؛ **(۳) پاک‌سازیِ کشِ ساخت** — همانِ `--prune-inventory` (آرتیفکت‌هایِ SakuraDevInv پاک و خروج؛ بیلدِ بعدی یک‌بار می‌کامپایلد)؛ **(q) خروجِ بی‌عمل** — هیچ چیز لمس نمی‌شود. زیرِ منو میزبان و معماری صادقانه اعلام می‌شوند: AppImage برای معماریِ همین ماشین ساخته می‌شود و انتخابِ بالا تعیین می‌کند چقدر «سفر» کند — این همانِ پاسخِ صادقِ «برای چه پلتفرمی؟» است (cross-compile دروغین ارائه نمی‌شود).
- **دو پرسشِ پیگیر پس از انتخابِ بیلد:** پروفایل (release دیفالت / debug فقطِ توسعه) و اجرایِ تست‌ها (بله دیفالت / پرشِ مستقیم به کامپایل)؛ در پایان طرحِ اجرا یک‌خط جمع می‌شود («✔ Plan: PORTABLE AppImage (any x86_64 Linux) · release profile · tests on»). هر سه پرسش: Enter = دیفالت، ورودیِ خراب = بازپرسش (نه سقوط)، Ctrl-D = دیفالت. مسیرِ پاک‌سازی پرسش‌هایِ پیگیر را رد می‌کند — بیلدی در کار نیست.
- **پرچم‌ها دست‌نخورده و بی‌منو:** هر اجرایِ پرچم‌دار منو را کامل رد می‌کند و رفتارِ کلاسیک را دارد (CI، اسکریپت‌ها، حافظهٔ عضلانی). اجرایِ خالیِ بدونِ ترمینال (pipe/cron/CI) هم منو نمی‌بیند و همانِ دیفالت‌هایِ تاریخی (bundle · release · تست‌ها روشن) را می‌گیرد. چرخ‌دندهٔ جدیدِ `ask_choice` — پرسشِ شماره‌ایِ مقاوم در برابرِ ورودیِ خراب، در کنارِ `ask` قدیمی — پرسش‌هایِ asset (آیکن/فونت) را دست‌نخورده نگه می‌دارد.
- **یک اصلاحِ هم‌راستا:** یادداشتِ «glibc همراه سفر می‌کند» حالا فقط درِ مودِ bundle چاپ می‌شود؛ بیلدِ نیتیو پیامِ خودش را می‌گیرد («آرتیفکت آنجا اجرا می‌شود که glibcِ میزبان برابر یا جدیدتر باشد؛ مودِ PORTABLE همان است که لودرش را همراه می‌برد») — منو و متن‌هایِ اسکریپت یک حرف می‌زنند. `--help` هم بلاکِ v0.9.69 را نشان می‌دهد (محدودهٔ sed ‏2,64→2,77).
- قرارداد: تغییرِ فقط-بیلد (`bash -n` + سناریوهایِ اجرایی درِ PTYِ واقعی: منویِ کامل با سه انتخاب، Enter×۳ = دیفالت‌ها، ورودیِ خراب با بازپرسش، q، مسیرِ پاک‌سازی تا خروجِ موفق، دو مسیرِ عمیق با toolchainِ شبیه‌سازی‌شده تا فازِ cargo build، مسیرِ پرچم‌دار رویِ ترمینال، و مسیرِ غیرترمینالی — همه سبز). توجه: بامپِ نسخه درگاهِ نسل را فعال می‌کند — اولینِ بیلدِ v0.9.69 یک‌بار `cargo clean --workspace` می‌زند (فقطِ کرِیت‌هایِ خودی؛ کشِ وابستگی‌ها می‌ماند).

## 0.9.68 (باغِ همیشگی + مدرسهٔ رنگِ تم + فال‌بکِ کتابخانه‌ای) — گزارشِ میدانیِ پس ازِ v0.9.67

گزارشِ میدانیِ v0.9.68 — «خیلی خب اولین تغیر درست کردن اون علف های دریاییه. اولا اینکه تعداشدون متغیره که این خوب نیست. برای پنل side bar باید کلا دوتا از این علف ها وجود داشته باشه برای پنل محتوا هم ۳ تا. وقتی هم اسپاون شدن نباید دیگه ناپدید بشن. باید با تغیر اندازه ی پنجره هم جاشون عوض نشه… تعدادشون هم ۲ تا بیشتر کن. از روی تمی که هست رنگ های مختلف بگیرن هر ماهی رنگ خودشو داشته باشه ولی ۴۰ درصد ماهی ها رنگ دیفالت تم رو داشته باشن. هواست به تم روشن و تاریک هم باشه… برای علف های دریایی هم همین منطق باشه… ۷۰ درصدشون رنگ عادی تم رو داشته باشن. الان فقط رنگشون سبزه که اشتباهه باید رنگشون از تم بیاد. توی اپدیت اخر اینطوری کردی که همچیز بیاد توی appimage این خیلی خوبه ولی به نظرم بهتره توی build.sh چندتا مود بزاری… اگه سیستم هم نداشت سویچ میکنه مستقیم روی tui و یدونه صفحه جدید باز میکنه به اسم library errors… یکیش اینه که برنامه رو توی حالت tui نصب کنه… یکی دیگه هم اینه که مستقیم tui رو اجرا کنه از این به بعد» — سه خواسته: علفِ دریاییِ باغ‌مانند و پایدار، مدرسهٔ رنگِ تم برایِ ماهی‌ها و علف‌ها، و مودهایِ بیلد + زنجیرهٔ فال‌بکِ کتابخانه‌ای با صفحهٔ بازیابی.

### علفِ دریایی: از عضوِ جریانِ spawn به «باغِ همیشگی»

- **تشخیص:** علفِ v0.9.64 عضوِ جریانِ گذرا بود — قرعهٔ ~۸٪ از spawnهای اقیانوس، عمرِ ۲۰–۴۵ ثانیه، و با هر بازنشستن ریشه‌ی جدید و x تصادفی. نتیجه: تعداد متغیر (تا سقف)، ناپدیدشدنِ دوره‌ای، و با هر تغییرِ اندازه، ریشه‌ی پخته‌شده درِ y مطلق از کف جدا می‌افتد (پنجرهٔ بلندتر → علفِ معلق؛ کوتاه‌تر → زیرِ کف بریده) و جابجاییِ لبه‌ی چپِ پنلِ محتوا با جمع‌شدنِ سایدبار هم رندر را می‌کشاند.
- **درمان — باغِ همیشگی:** علف از dispatcher جریان بیرون رفت (`spawn_seaweed` و پرچمِ بودجه retاired). مدل حالا یک `garden: Vec<SeaweedStrand>` دارد: **دقیقاً ۲ رشته درِ سایدبار و ۳ درِ پنلِ محتوا**، یک‌بار درِ اولین تیکِ معنادار کاشته می‌شود (پخشِ لایه‌لایه: هر رشته درِ شیارِ خودش با جیتر) و دیگر هرگز باز‌قرعه نمی‌خورد — نه انقضا، نه جابه‌جایی. رندر از مسیرِ waypoint عبور می‌کند: لنگرِ جدیدِ `.seaweed-perennial` با `left: var(--rootx); top: 100%` — CSS خودش کف را درِ هر ارتفاعی بازمحاسبه می‌کند (تیغه همیشه رویِ بستر می‌نشیند) و x عددِ پخته‌ی ثابت است (درِ هر عرضی همان‌جاست). تاب برای همیشه می‌چرخد (`petal-sway-perennial` با `alternate` بی‌نهایت) و ساعتِ خودِ باغ فقط وقتیِ سطحِ در حالِ اجرا جلو می‌رود — بازگشتی از پشتِ پرده، فازِ تاب را با تأخیرِ منفیِ پخته همان‌جا ادامه می‌دهد (`seaweed-wake` هم فقط یک‌بار محو می‌آورد). فقط Off، ترکِ خانوادهٔ اقیانوس یا سطحِ خیلی کوچک باغ را برمی‌کاند.
- **ماهی‌ها:** قرعهٔ ماهی ۰٫۱۲→۰٫۲۰ (≈+۲ ماهیِ ثابت درِ هر سطح) و پالت از ۵ به **۱۰ مدخلِ مشتق از تم** گسترده شد: مدخلِ ۰ همان primary است (پیش‌فرضِ تم)، مخلوط‌هایِ تاریخی + پنج مشتقِ چرخش-فام (hue-shift) از خودِ توکن‌ها (±۲۸/±۵۵ درجه primary، +۳۶ secondary، −۳۶ مخلوط). ماهی‌ها **۴۰٪ رنگِ پیش‌فرض، ۶۰٪ رنگ‌های متنوع**؛ علف‌ها **۷۰/۳۰** — و چون همه از توکن‌هایِ resolve شده می‌آیند، حالتِ روشن و تاریک هر دو بی‌دست‌کاری کار می‌کنند.
- **رنگِ علف از تم:** چهار سبزِ hardcode شده‌ی v0.9.64 (#0c5a38/#21c47f/#2ed98c/#1fae6e) حذف شدند — گرادیانِ تیغه و شاخه‌های کناری حالا فقط از `--fill` می‌آیند (تیره درِ ریشه، روشن درِ نوک).
- **قرارداد:** باتریِ `v0968` + دو باتریِ درون‌فایلیِ جدید (`the_perennial_garden_plants_the_exact_count_and_never_lets_go` — شمارشِ دقیق، ماندگاری، پایداریِ ریشه درِ تغییرِ هندسه، خشمِ Off/خانواده؛ `fish_and_seaweed_roll_the_theme_colour_splits` — ۴۰/۶۰ و ۷۰/۳۰ رویِ ۴۰هزار قرعه + سلامتِ hue_shift). پیش‌نمایشِ کاملِ شیت + Playwright: سه صحنه (تیره، روشن، بلند/کوتاه) — هر تیغه درِ هر چهار صحنه رویِ کف و درِ x خودش اندازه‌گیری شد؛ VLM تأیید کرد.

### مودهایِ بیلد و زنجیرهٔ فال‌بکِ کتابخانه‌ای

- **`--bundle` (پیش‌فرض) / `--native`:** مسیرِ همراه (کتابخانه‌های برگ + مجموعهٔ vendor + لودر و glibcِ میزبانِ بیلد) همانِ v0.9.67 می‌ماند؛ `--native` برایِ «کامپایل رویِ کامپیوترِ خودت برایِ کامپیوترِ خودت» — هیچ باندلی نمی‌شود، AppRun کلاسیکِ ساده است و آرتیفکت پسوندِ `-native` می‌گیرد تا هرگز جعلیِ نسخهٔ همراه نباشد. هر بخشِ برداشت (برگ، vendor، rtld، خودآزمایی) پشتِ گیتِ `BUNDLING` نشسته.
- **زنجیرهٔ فال‌بک:** `services/libprobe.rs` — قبل ازِ اجرایِ GUI، لانچر از خودِ لودری که باینری را راه می‌اندازد `--list` می‌گیرد: زیرِ AppImage همان لودرِ همراه با همان `--library-path` (اولِ باندل، بعدِ سیستم — دقیقاً مثلِ اجرا)، بیرون از آن PT_INTERPِ خودِ باینری (خوانده از ELF). هر چیزی که هیچ‌جا resolve نشد، فهرستِ «کتابخانه‌های گمشده» است؛ دیوارهایِ نسخهٔ سمبل (`GLIBC_x not found`) هم خوانده می‌شوند. پروبی که نمی‌تواند اجرا شود `None` می‌دهد — صفحهٔ خطا هرگز از حدس باز نمی‌شود.
- **صفحهٔ «خطاهای کتابخانه» درِ TUI:** لانچر فهرست را با `--lib-errors` به TUI می‌دهد؛ صفحهٔ بازیابی دو گذینهٔ خودِ گزارش را می‌دهد: (۱) «باز کردنِ نصب و راه‌اندازی درِ رابطِ ترمینال» — همانِ bootstrapِ Requirements که حالا از TUI کامل می‌شود؛ (۲) «از این به بعد رابطِ ترمینال» — `default_interface=tui` را از همان مسیرِ F1/درباره ذخیره می‌کند و مستقیم واردِ TUI می‌شود. TUI حالا فال‌بکِ رسمیِ «GUI نمی‌تواند بالا بیاید یا کاربر نمی‌خواهد» است.
- قرارداد: باتریِ v0968 (بخش‌هایِ ۳a/۳b) + تست‌هایِ درون‌فایلیِ libprobe (هر دو گویشِ لودر، خوانندهٔ PT_INTERP رویِ ELF واقعی) و liberrors (پارسِ پرچم، ذخیرهٔ تنظیم). تست‌ها: core ‏۲۹۴+۱۴+۶۳+۲۰+۸، gui ‏۲۶، tui ‏۱۰۴+۸+۳۹، launcher ‏۵ — همه سبز.

## 0.9.67 (لودرِ همراه: AppImage دیگر از میزبانِ اجرا هیچ نمی‌خواهد) — گزارشِ میدانیِ پس ازِ v0.9.66

گزارشِ میدانیِ v0.9.67 — «این هنوز مشکل داره. چیکارش کنم؟ من رویِ ارچِ لینوکسم، دوستم رویِ Mint. جدای از اون باید جوری باشه که AppImage خودکار کار کنه روی هرچیز» — همان زخمِ v0.9.65، این بار تا ریشه: خروجیِ `ldd` رویِ باینریِ استخراج‌شده (`GLIBC_2.43 not found` و `libxdo.so.4 / libssl.so.4 / libcrypto.so.4 => not found`). کتابخانه‌های برگ از v0.9.46 همراه بوده‌اند و «not found»های آن‌ها هنوز آرتیفکتِ همان آزمونِ لخت است (ldd رویِ باینریِ خام، `AppRun` و مسیرِ کتابخانه‌هایش را دور می‌زند) — ولی خطِ glibc واقعی است: باینریِ ساخته‌شده رویِ توزیعِ جدیدتر، نسخه‌های سمبلِ glibcِ میزبانِ ساخت را در خود ضبط می‌کند و **لودرِ میزبانِ** اجرا آن را رد می‌کند؛ glibc فقط سازگارِ به‌عقب است و هیچ `LD_LIBRARY_PATH`ای لودری که فایل را نمی‌پذیرد درمان نمی‌کند.

### درمان: لودر و glibcِ میزبانِ ساخت، داخلِ AppImage سوار می‌شوند

- **برداشت (`usr/lib/rtld/`):** build.sh مفسرِ برنامه (`ld-linux-x86-64.so.2` — از `readelf` روی خودِ باینری‌ها) و خانواده‌ی glibc را که باینری‌ها واقعاً نیاز دارند (libc، libm، libgcc_s، libresolv + همراه‌های dlopenی: libnss_files/libnss_dns وقتی موجودند) از همان ماشینی که کامپایل کرده برمی‌دارد — لودر و libc همیشه جفتِ هم‌خانواده می‌مانند. glibc هرگز در `usr/lib` خودش یا در `vendor/appimage-libs` نمی‌نشیند تا به فرزندانِ میزبان (ssh، gio، ترمینال‌ها) نشت نکند.
- **AppRun از طریقِ لودرِ خودی اجرا می‌کند:** `exec "$RTLD" --library-path "…/usr/lib/rtld:…/usr/lib" …` — با `--library-path` (هر فراخوانی، موروثی نیست) نه `LD_LIBRARY_PATH` (متغیرِ محیطی، به فرزندانِ میزبان نشت می‌کند و آن‌ها را با libcِ ناهم‌خانواده مسموم می‌کند). نتیجه: payload هرگز ld.so و libcِ میزبان را نمی‌پرسد — بیلدِ ارچ (glibc ۲٫۴۳) روی Mint 21/22 و Ubuntu 22.04/24.04 و Debian 12 همان‌طور اجرا می‌شود؛ فقط کرنلِ کافی برایِ glibcِ همراه (≥۳٫۲) و runtimeِ سیستم‌Provided لازم است. هشدارِ «درِ dockerِ ubuntu:22.04 بیلد کن» بازنشسته شد — حالا هرچه میزبانِ بیلد جدیدتر باشد، دامنه‌ی میزبان‌های اجرا بیشتر است.
- **سه‌گانه‌ی handshake:** `SAKURA_RTLD` (مسیرِ لودر)، `SAKURA_RTLD_LIBRARY_PATH` (مقدارِ --library-path)، `SAKURA_RTLD_TARGET` (باینریِ واقعاً در حالِ اجرا) — سومی چون `/proc/self/exe` زیرِ این سبکِ exec مسیرِ **لودر** را می‌دهد نه برنامه را. هر `current_exe()`ای که به دنبالِ هم‌شاخه یا مقصدِ نصب می‌گشت حالا از `product_exe()` می‌گذرد (handoff، ssh، desktop_entry، icon، cleaner).
- **کلِ زنجیره‌ی spawn سوار است:** exec فرانت‌اند درِ لانچر، تعویضِ interface، تحویلِ GUI درِ bootstrapِ TUI، و آداپتورِ ترمینال (جلسه‌های SSH، راه‌اندازیِ TUI ازِ desktop entry — argv یعنی `[لودر، --library-path، مسیر، باینری]` و `SAKURA_RTLD_TARGET` درِ محیطِ فرزند کاشته می‌شود). برنامه‌هایِ میزبان و خودِ فایلِ .AppImage هرگز سوار نمی‌شوند. entryِ دسکتاپ و رپرِ `~/.local/bin` هم برایِ AppDirِ استخراج‌شده از همان خطِ لودر عبور می‌کنند.
- **خودآزماییِ موقعِ بیلد:** هر باینری با همان لودرِ همراه `--list` می‌شود؛ غیبتِ عضوی از خانواده‌هایِ همراه (glibc هسته، xdo/ssl/crypto/z) بیلد را می‌شکند؛ خانواده‌هایِ سیستم‌Provided فقط هشدار می‌گیرند.
- **رگرسیونی که در همان بیلدِ واقعی شکار شد:** نخستینِ برشِ v0.9.67 درِ بازنویسیِ heredoc حالا unquoted بود (برایِ جاگذاریِ نامِ لودر موقعِ بیلد) و خطِ `HERE=` بدونِ escape کامل مانده بود — مسیرِ CWDِ ماشینِ بیلد **به‌عنوانِ literal** داخلِ AppRunِ فرستاده می‌شد و AppImage رویِ هر ماشینی که آن مسیر را نداشت با «No such file or directory» می‌مُرد؛ تستِ AppRunِ خودش heredocِ درستِ خود را می‌نوشت و کور بود. با بیلدِ واقعی + استخراج + `env -i AppRun --version` شکار، فیکس، و پینِ دوطرفه (فرمِ escape‌شده حاضر، فرمِ شکسته غایب — هم درِ قرارداد، هم درِ گاردِ driftِ اسکریپتِ تست) شد.
- **همچنان سیستم‌Provided (طراحیِ عمدی):** webkit2gtk-4.1 و پشته‌ی GTK. رویِ Mint 21/22 و Ubuntu 22.04/24.04 درِ مخازن است (`sudo apt install libwebkit2gtk-4.1-0` اگر نبود)؛ اگر غایب باشد برنامه با پیامِ دقیقِ Requirements می‌ایستد، نه با خطای لودر.
- قرارداد: `v0967_the_bundled_runtime_loader_makes_the_appimage_host_blind` (+ باتریِ v0965 بازنویسی: دستورِ docker و خطِ مبنا retired). تست‌ها: core ‏۲۹۰+۱۴+۶۲+۲۰+۸، launcher ‏۵، tui ‏۱۰۲+۸+۳۹ — همه سبز؛ اعتبارسنجیِ کاملِ AppRun رویِ باینری‌هایِ release (هفت ✔ از drift guard تا TUI درِ pty)؛ AppImage واقعیِ release ساخته، استخراج و با `env -i` اجرا شد.

## 0.9.66 (علفِ دریایی که بالاخره دیده شد + چرخشِ یک‌درصد + دکمه‌ی روبه‌رو) — گزارشِ میدانیِ پس ازِ v0.9.65

گزارشِ میدانیِ v0.9.66 — سه خواسته‌ی کوچک: «خیلی خب انگار مشکل از برنامه‌ی دسکتاپم بود. الان بیا یه کار کوچیک دیگه هم بکن تمومه — اون انیمیشن اوشن قرار بود علف دریایی داشته باشه که نداره. ماهی هام درصد دور زدن ۱۸۰ درجشون رو کم کن — هر ۱۰۰ تا ماهی ۱ دونه باید دور بزنه. توی ترافیک واچ بیا اون دکمه‌ی make prefix رو بزار رو به روی نوشته‌ی prefixes، الان سمت راکشه».

### علفِ دریایی: از روزِ اول سبز بود، فقط دیده نمی‌شد

- **تشخیص:** رشته‌های علف از v0.9.64 هم‌یشه در حالِ spawn بودند و CSSشان هم درست بود — جز یک چیز: کی‌فریم‌های خودش (`@keyframes petal-sway`) **هم‌نام** بود با swayِ قدیمیِ شکوفه (همانِ `petal-sway`ای که از v0.9.3 برایِ حالتِ خالیِ Find می‌نشست، تهِ فایل). درِ CSS وقتی دو بلاکِ `@keyframes` هم‌نام باشند **آخرینِ آن‌ها برنده‌ی cascade است** — پس تیغه هرگز تاخِ ریشه‌دارِ خودش (`translate(-50%, -100%)` — آویزان ازِ لنگر، بالایِ کف) را نمی‌گرفت و به‌جایش با چرخشِ ساده‌ی ±۸ درجه‌ی شکوفه رندر می‌شد: قابِ تیغه ازِ نقطه‌ی لنگر (خودِ لبه‌یِ پایین) **رو به پایین** کشیده می‌شد — کاملاً بیرون از کادر. نامرئی، بی‌هیچ خطایی، از همانِ روزِ تحویل.
- **درمان:** کی‌فریم‌های علف **تغییرنام** یافتند به `petal-sway-root` (همِ مرجعِ `animation` و همِ خودِ بلاک) — نامِ `petal-sway` حالا فقط مالِ empty-flower است و دیگر هیچ قاعده‌ای سایه‌ نمی‌اندازد. سقفِ کمِ هر سطح (۲ رشته رویِ جزیره، ۴ رویِ پنلِ پهن) و همه‌ی پارامترهای v0.9.64 دست‌نخورده‌اند؛ فقط تیغه حالا واقعاً ازِ کفِ دریا بالایِ ریشه‌اش دیده می‌شود و دورِ ریشه تاب می‌خورد.
- **قرارداد:** باتریِ `v0966` علاوه بر تغییرنام، **تک‌بودنِ هر نامِ `@keyframes` در کلِ شیط را** چک می‌کند (با حذفِ کامنت‌ها قبل از شمردن) — کلاسِ باگی که علف را مخفی کرد دیگر نمی‌تواند بی‌صدا برگردد.

### ماهی‌ها: چرخشِ ۱۸۰ درجه، از عادت به رویداد

- **نرخ:** قرعه‌ی کاوشگر (ماهیِ رفت‌وبرگشتی که واقعاً ۱۸۰ درجه می‌چرخد) از **~۳۵٪ به ~۱٪** افتاد — دقیقاً همین که گزارش خواست: «هر ۱۰۰ تا ماهی ۱ دونه». چرخش خودش ذره‌ای تغییر نکرده: نیم‌دورِ پخته‌ی ±۱۸۰ درجه از اوجِ مسیر، برگشت به خانه‌ی ۴–۲۸٪ عرض، زمانِ تا ۳۳٪ بلندتر — فقط حالا **اتفاق** است نه عادت؛ دریای آرام‌تری با همان غافلگیری.
- **باتری:** `explorers_turn_one_in_every_hundred_fish` — ۶۰هزار قرعه‌ی واقعی از خودِ `spawn_fish`: نسبت در بازه‌ی ۱٪±۴σ پین می‌شود (۰٫۸۳–۱٫۱۷٪) و هر کاوشگرِ ظاهرشده همچنان تمامِ قراردادِ ساختاری (نیم‌دورِ دقیق، خانه‌ی داخلِ سطح) را پاس می‌کند.

### ترافیک واچ: دکمه‌ی «ساخت پیشوند» روبه‌رویِ عنوان

- **چیدمانِ درستِ وعده‌داده‌شده:** دکمه از v0.9.56 در heading جزیره‌ی پیشوندها بود و کامنتش ادعا می‌کرد «روبه‌رویِ عنوان» — ولی دکمه‌یِ لخت در ردیفِ flex بدونِ هیچ قانونی فقط **چسبیده به متن** می‌نشست (سمتِ راستِ نوشته). حالا در پوششِ استانداردِ `island-heading-actions` می‌نشیند که با `margin-inline-start: auto` دکمه را به **انتهایِ مقابلِ ردیف** می‌برد — روبه‌رویِ نوشته‌ی prefixes، آینه‌شده در RTL، هم‌شکلِ با همه‌ی جزیره‌های دیگرِ برنامه (SSH server، endpoint health و…). کامنتِ v0.9.56 صادقانه بازنویسی شد.
- **قرارداد:** باتریِ `v0966_the_visible_seaweed_the_rare_turn_and_the_facing_button` هر سه‌ی این‌ها را قفل می‌کند: تغییرنامِ کی‌فریم‌ها + تک‌بودنِ نام‌ها، نرخِ ۰٫۰۱ و باتریِ آماری‌اش، و پوششِ far-end دکمه در جزیره‌ی پیشوندها.

## 0.9.65 (شورتکاتِ بازسازی‌شده + کتابخانه‌های همراه) — گزارشِ میدانیِ پس ازِ v0.9.64

گزارشِ میدانیِ v0.9.65 — دو خواسته: «(۱) دسکتاپ شورتکاتی که می‌سازه توی پوشه‌ی desktop می‌زاره؛ اون رو پاک نمی‌کنه از اول بسازه موقعِ اپدیت — این باعث می‌شه اون .desktop که توی پوشه‌ی desktop‌ه و شورتکاتِ دسکتاپِ اپه دیگه کار نکنه بعدِ اپدیت کردن؛ باید بیاد اون رو هم تشخیص بده، پاک کنه و دوباره برایِ نسخه‌ی جدید بسازه. (۲) لایبری‌هایی که قبل اضافه شده بود برایِ دوستم هم می‌گه باز نداره … این‌دفعه توی پوشه‌ی پروژه بزارش و بعد موقعِ کامپایل با build.sh از تو پوشه‌ی پروژه بزاره توی فایل .appimage».

### شورتکاتِ دسکتاپ: کشف، حذف، بازسازی

- **کشف (`discover_desktop_shortcuts`):** هر راه‌اندازِ دسکتاپی که جریانِ Install جا گذاشته باشد پیدا می‌شود — هم پوشه‌ی دسکتاپِ XDG و هم `~/Desktop` (حذفِ تکراری‌ها). مالِ ما بودن با نامِ فایل (شاملِ sakura/netscope) یا با متنِ خطِ `Exec=` تشخیص داده می‌شود — پس **میان‌برِ مُرده** (که هدفش قبلاً به سطلِ زباله رفته) و حتی **میان‌برِ تغییرنام‌یافته** هم پیدا می‌شوند؛ فایلِ `.desktop`ِ غریبه هرگز لمس نمی‌شود.
- **حذف و بازسازی:** به‌جای کپی روی مسیرِ حدسی (رفتارِ v0.9.63 که اگر میان‌بر جای دیگری بود رها می‌شد و مرده می‌ماند)، هر میان‌برِ کشف‌شده **حذف و از نو نوشته می‌شود**: همان متنِ تازه‌ی entry با `Exec=` مقصدِ جدید و آیکنِ تازه‌شده، مجوزِ ۰۷۵۵، و بیتِ اعتمادِ `gio set … metadata::trusted true` (خوب-تلاش، بی‌سروصدا) برایِ دسکتاپ‌هایی که راه‌انداز را پشتِ «Allow launching» نگه می‌دارند. جریانِ Install هم حالا همان بیتِ اعتماد را رویِ میان‌برِ تازه‌ی خودش می‌زند.
- باتریِ درون‌فایلی: `a_stale_desktop_shortcut_is_discovered_deleted_and_rebuilt` — دقیقاً سناریویِ گزارش: میان‌برِ تغییرنام‌یافته با هدفِ مرده پیدا، حذف و بازسازی می‌شود؛ غریبه دست‌نخورده می‌ماند.

### کتابخانه‌های همراه + دیوارِ glibc

- **پوشه‌ی پروژه (`vendor/appimage-libs/`):** هر `*.so*` داخلِ آن پیش از پیمایشِ میزبانِ ساخت، عیناً داخلِ `AppDir/usr/lib` کپی می‌شود؛ پس کتابخانه‌ای که یک بار برداشت شده با خودِ پروژه سفر می‌کند و هر بیلدِ بعدی مستقل از چیدمانِ پکیجِ میزبان embed می‌شود. **برداشت (`SAKURA_VENDOR_LIBS=1`):** بیلد هر چیزی را که از این میزبان bundle کرده دوباره داخلِ همان پوشه برمی‌گرداند — همان سونام‌هایی که باینری واقعاً لینک کرده.
- **تشخیصِ درستِ گزارشِ دوست:** خروجیِ `ldd … | grep "not found"` رویِ باینریِ خارج‌شده از AppImage، `AppRun` را دور می‌زند و `LD_LIBRARY_PATH` آن را نمی‌بیند — کتابخانه‌های bundle‌شده به آن آزمون همیشه «not found» دیده می‌شوند حتی وقتی AppImage خودش بی‌نقص اجرا می‌شود. README همین را توضیح می‌دهد.
- **دیوارِ glibc (خواسته‌ی صادقانه):** خطای واقعیِ دوست `GLIBC_2.43 not found` است — باینری رویِ توزیعِ جدیدتری (glibc ≥ 2.43) کامپایل شده و glibc فقط سازگارِ به‌عقب است؛ هیچ bundle ای آن را حل نمی‌کند (لودر و libc باید جفتِ هم‌خانواده باشند). build.sh حالا **پیش‌پروازِ قابلیتِ حمل** دارد: اگر glibcِ میزبان از خطِ مبنا ۲٫۳۵ (نسلِ Ubuntu 22.04/Mint 21) جدیدتر باشد، با هشدارِ دقیق و دستورِ آماده‌ی `docker run … ubuntu:22.04 … ./build.sh` گزارش می‌دهد. درِ vendor هم README ممنوعیتِ گذاشتنِ glibc را می‌نویسد.
- قرارداد: `v0965_the_shortcut_rebuild_and_the_project_libraries`.

## 0.9.64 (اُقیانوسِ زنده + خلاصه‌یِ اپدیت) — گزارشِ میدانیِ پس ازِ v0.9.63

گزارشِ میدانیِ v0.9.64 — سه خواسته: «(۱) بهتره توی این pop up که ساختی ساده هم بنویسه توی این اپدیت جدید چیا اضافه
شده به برنامه؛ یه خلاصه‌ی ریز بده — پرفورمنس بهتر شده، انیمیشن اضافه شده، باگ فیکس داشته. (۲) برای انیمیشن ocean
ماهی‌ها رو یکم زنده‌تر کن؛ فقط از چپ به راست نرن؛ یکم بهشون جون بده — وسط راه یکم برن بالا یا پایین، یکم سرعتشون کم و
زیاد بشه، یا یهو اصلاً ۱۸۰ درجه برگردن. بعدش علف دریایی درست کن کفِ برنامه که اروم اروم به چپ و راست برن به صورتِ
رندوم با اندازه‌هایِ رندوم، کوچیک و بزرگ، انگار کفِ دریا — دقیقاً مثلِ یه اکواریوم یا دریا؛ هواست باشه خیلی زیاد نشه
تعداد اینا، باید کم باشه، شلوغ هم نشه. (۳) انگار اپدیت هم باگ داره — الان فایل .desktop رو اپدیت می‌کنه ولی دسکتاپ
شورتکات رو نه؛ و اون add to path هم باید اپدیت کنه فکر کنم تا به مشکل نخوره اجرای اونم».

### اپدیت: خلاصه‌یِ «چی تازه‌ست» + گزارشِ کاملِ یکپارچه‌سازی‌ها

- **خلاصه‌یِ تغییرات درِ پاپ‌آپ:** `UpdateDialog` حالا بینِ پرسش و خطِ مقصد یک کارتِ «تازه‌های این نسخه» می‌کشد —
  فهرستی کوتاه ازِ `t.update_notes()` (i18n، هر دو زبان): این نسخه — ماهی‌هایِ زنده‌تر، علفِ دریایی، به‌روزرسانیِ
  شورتکات و فرمان، پرفورمنس، رفعِ اشکال. یادداشت‌ها ازِ خودِ بیلدِ درِ حالِ اجرا می‌آیند (AppImageِ درِ اجرا همانِ
  نسخه‌یِ جدیدِ پیشنهاددهنده است)؛ هر نسخه این یک متد را کنارِ مدخلِ CHANGELOG خودش از نو می‌بُرد.
- **یادداشتِ انجامِ صادق:** گزارشِ میدانیِ «شورتکات آپدیت نمی‌شود» بررسی شد — جریان (گام‌های ۴ و ۵ درِ
  `perform_update_with`) شورتکاتِ دسکتاپ و رپرِ `~/.local/bin` را هر جا موجود باشند از قبل از نو می‌نوشت (شبیه‌سازیِ
  زنده درِ سندباکس همین را تأیید کرد: هر سه مقصد بعد ازِ ✓ دقیقاً به فایلِ جدید اشاره می‌کنند)؛ باگِ واقعی درِ
  **یادداشتِ انجام** بود که فقط «راه‌انداز .desktop از نو ساخته شد» را می‌گفت — خواننده‌اش گمان می‌کرد باقی جا مانده.
  یادداشتِ انجامِ v0.9.64 (`update_done_note` با پرچم‌هایِ `shortcut_refreshed`/`path_command_refreshed` ازِ
  `UpdateReport`) حالا هر یکپارچه‌سازیِ تازه‌شده را با نام می‌گوید: «راه‌انداز .desktop از نو ساخته شد، شورتکاتِ دسکتاپ
  از نو نوشته شد، فرمانِ sakura-netscope به فایلِ جدید اشاره می‌کند؛ نسخهٔ قدیمی به سطل زباله رفت.»

### اقیانوس: ماهیِ زنده + علفِ دریایی

- **ماهی‌ها دو دسته شدند** (`spawn_fish` → `spawn_crosser_fish` + `spawn_explorer_fish`):
  - **عبوری‌ها** همانِ گذرِ کاملِ تاریخی‌اند، ولی حالا **شیرجه و صعودِ وسطِ راه** دارند (جیترِ عمودیِ نقاطِ کنترل
    ±۱۴→±۳۸ پیکسل، بابینگِ قوی‌تر ۵–۱۶px)، **دم‌زنی** دارند (فلاترِ ±۵–۹ درجه — ماهی شنا می‌کند، غلت نمی‌زند) و
    **ایزینگِ Pulse** تازه درِ استخرشان است: e(t)=t−۰٫۳۰·sin(2πt)/2π — سرعت در هر گذر دو بار کم و زیاد می‌شود بدونِ
    ایست یا برگشت.
  - **کاوشگرها (~۳۵٪ ازِ ماهی‌ها)** — «یهو اصلاً بچرن ۱۸۰ درجه برگردن»: از یک لبه وارد می‌شوند، تا نقطه‌یِ دورِ خودشان
    (۵۵–۸۸٪ عرض) شنا می‌کنند، **چرخشِ واقعیِ ۱۸۰ درجه** را درِ چرخشِ پخته می‌بُرند (در اوجِ مسیر از عمودی می‌گذرند —
    دقیقاً بانکِ وسطِ گردش)، و رو به خانه تا ۴–۲۸٪ عرض برمی‌گردند؛ کنترل‌هایِ بزیه ازِ نقطه‌یِ برگشت فراتر می‌روند تا
    خمِ بیرون-برگرد-داخل شکل بگیرد؛ زمانِ گذر تا ۳۳٪ بلندتر.
- **علفِ دریایی** (`spawn_seaweed`، عضوِ سومِ خانواده): رشته‌ای ریشه‌دار درِ کفِ سطح — لنگرِ `petal-fall` رویِ
  x تصادفی و ۱–۸px بالایِ لبه‌یِ پایین می‌نشیند؛ **رقصِ آرام** همانِ قوسِ فلاتر است: ±۴–۹ درجه، ۲٫۲–۴٫۲ چرخه‌یِ کامل
  در هر عمر، حولِ **ریشه** (CSS: `transform-origin: 50% 100%` + کی‌فریم‌هایِ تازه‌یِ `petal-sway` با
  translate(-50%,-100%) — تیغه ازِ لنگر آویزان است و دورِ ریشه‌اش تاب می‌خورد). عمر ۲٫۴ برابرِ خانواده (~۲۰–۴۵s)،
  اندازه ۳۴–۸۸px («کوچیک و بزرگ»)، پرهامِ بی‌رنگ‌آمیزیِ سبزِ عمیق باِ تینتِ تم؛ `.sidebar-petal-seaweed::before/::after`
  دو تیغه‌یِ کوتاهِ کناری — هر بوته یک دسته است، نه یک چوبِ تنها.
- **«کم، نه شلوغ»:** کششِ علف ۸٪ ازِ قرعه‌هایِ غیرِ-ماهی و فقط با پرچمِ بودجه — سقفِ اختصاصیِ هر سطح: **۲ رشته رویِ
  جزیره‌یِ ۲۵۰px، ۴ رویِ پنلِ محتوایِ پهن** (`seaweed_cap`)؛ درِ سقف، قرعه به حباب برمی‌گردد تا کفِ دریا باغ بماند،
  نه جنگل. سهمِ ماهی همانِ ~۱۲٪ ماند؛ شلوغ‌تر نشد.
- باتریِ درون‌فایلی: `seaweed_roots_at_the_bottom_and_sways_in_place` (ریشه، عمر، سقف‌ها، پرچمِ بودجه) + ارتقایِ
  تستِ ماهی به دو دسته؛ قرارداد: `v0964_the_update_notes_the_living_ocean_and_the_reported_integrations`.

## 0.9.63 (سیستمِ به‌روزرسانیِ خودی) — گزارشِ میدانیِ پس ازِ v0.9.62

گزارشِ میدانیِ v0.9.63: «حالا اخرین چیز: سیستم اپدیت. الان اپ وقتی اجرا میشه برای اولین بار باید چک کنه ببینه کدوم نسخه اس
خودش؛ بعدش چک کنه ببینه قبلا نسخه ای قدیمی نصب شده با دکمه ی install. اگه نصب شده بود یدونه pop up درست کنه با دوتا
علامت تیک و ضربدر و توش بپرسه ایا اپدیت بشه یا نه. اگه نوشته بود اره اپ جدید رو جایگذین قبلی کنه توی جایی که نصب شده،
بعد فایل .desktop از اول بسازه باز؛ سیستم اپدیته دیگه باید خودشو دقیق اپدیت کنه. اپ قبلی هم میتونه پاک کنه مستقیم بزاره
توی پوشه ی trash. این اخرین چیزیه که تقریبا نیازه بعدش میریم سراغ tui» — پنج گام، ازِ چکِ نسخه تا سطل زباله.

### هسته: خدماتِ `updater` (خنثی نسبت بهِ فرانت‌اند)

- **چکِ نسخه‌ی خودی:** `services::updater::CURRENT_VERSION` همانِ SemVerِ یکتایِ محصول است؛ `running_app_image()`
  فایلِ AppImageِ در حالِ اجرا را ازِ `$APPIMAGE` می‌خواند — بدونِ AppImage در حالِ اجرا هیچ پیشنهادی هم نیست (اجرایِ
  پرتابیِ همانِ نسخه، یاِ نسخه‌هایِ برابر/جدیدترِ نصب‌شده، هرگز پاپ‌آپ نمی‌سازد؛ فقطِ «قدیمی‌ترِ» واقعی).
- **کشفِ نصبِ قدیمی:** `find_update_plan()` هر جایی را که دکمه‌ی Install می‌تواند ساخته باشد اسکن می‌کند — کپی‌هایِ
  `~/Applications` و `~/AppImages` (همانِ فیلترِ پاک‌ساز)، هدفِ `Exec=` درِ `~/.local/share/applications/
  sakura-netscope.desktop`، و هدفِ نقل‌قول‌شده داخلِ رپرِ `~/.local/bin/sakura-netscope`. نسخه‌ی هر فایل ازِ نامش
  (اولینِ `رقم.رقم(.رقم)`) خوانده می‌شود — `SakuraNetScope-0.9.61-x86_64` → `0.9.61`؛ نام‌هایِ بی‌نقطه (`x86_64`،
  `v0961`) هرگز نسخه نمی‌سازند. مقایسه عددی است، نه لغت‌نامه‌ای (`۰٫۹٫۹` ازِ `۰٫۹٫۱۰` قدیمی‌تر).
- **طرح:** هدف، قدیمی‌ترینِ-به‌جدیدترین یعنی تازه‌ترینِ نسخه‌ی قدیمی است؛ فایلِ جدید با نامِ کانونیِ
  `SakuraNetScope-<نسخه>-<معماری>.AppImage` در همانِ پوشه‌ی نصبِ قبلی می‌نشیند (نامِ حاملِ نسخه = به‌روزرسانیِ بعدی
  هم دوباره می‌تواند نسخه را ازِ نام بخواند). همه‌ی کپی‌هایِ قدیمی‌تر جارو می‌شوند تا اجرایِ بعدی دوباره پاپ‌آپ نسازد.

### اجرا: جایگذینیِ دقیق + سطل زباله

- `perform_update` پنج گام: (۱) کپیِ AppImageِ در حالِ اجرا بهِ مقصد (۰۷۵۵؛ اگر خودِ فایلِ در حالِ اجرا دقیقاً همانِ مقصد است،
  کپی رد می‌شود — «خودشو دقیق اپدیت کنه»)؛ (۲) انتقالِ همه‌ی کپی‌هایِ قدیمی بهِ سطل زباله‌یِ فریدسکتاپ — اول `gio trash`
  (ابزارِ خودِ دسکتاپ)، وگرنه پیاده‌سازیِ دستیِ مشخصات: `~/.local/share/Trash/files` + `info/<name>.trashinfo`
  (Path و DeletionDate؛ نامِ تکراری پسوندِ `.2` می‌گیرد، سبکِ gio) — هرگز حذفِ خاموشِ دائمی؛ (۳) بازسازیِ `‌.desktop`
  ازِ صفر برایِ فایلِ جدید (نوشتارگرِ مشترکِ `write_entry_files_at` — همانِ تابعِ نصب، این‌بار با مسیرهایِ صریح؛ آیکنِ
  مطلق هم تازه می‌شود)؛ (۴) میان‌بر دسکتاپ فقط وقتی هست، تازه می‌شود؛ (۵) رپرِ `~/.local/bin` فقط وقتی هست، بهِ فایلِ
  جدید چسبانده می‌شود. شکستِ سطل زباله فایل را جا می‌گذارد — اجرایِ بعدی صادقانه دوباره پیشنهاد می‌دهد.
- کلِ جریان درِ `$HOME`، بهترین-تلاش، و فقط لینوکس.

### رابط: پاپ‌آپِ تیک و ضربدر

- `UpdateDialog` (ui/components.rs) بالایِ همه‌ی صفحه‌ها سوار می‌شود: عنوان، پرسشِ یک‌جمله‌ای («نسخهٔ ۰٫۹٫۶۲ روی این
  سیستم نصب است؛ اجرای فعلی نسخهٔ ۰٫۹٫۶۳ است. نسخهٔ نصب‌شده به‌روزرسانی شود؟»)، خطِ مقصدِ مونواسپیس (dir=ltr)، و
  دو دکمه‌ی آیکونی: **✓ به‌روزرسانی** (سبز، نقشِ ok) و **✗ نه** (قرمز، نقشِ error). پس ازِ ✓: فازِ busy (دکمه‌ها
  خاموش، «در حال به‌روزرسانی…» باِ نبضِ زنده)، بعد یادداشتِ انجام («… راه‌انداز .desktop از نو ساخته شد و نسخهٔ قدیمی
  به سطل زباله رفت») یا یادداشتِ خطا؛ ✗ در آن فاز «بستن» است. ✗ در فازِ پیشنهاد فقط همینِ نشست را پنهان می‌کند —
  اجرایِ بعدی دوباره چک می‌کند (خواسته‌ی خودِ گزارش).
- کشفِ ساعتیِ درِ راه‌اندازی: یک هوکِ یک‌باره درِ App شل (دو اسکنِ پوشه + دو خواندنِ فایلِ کوچک، بی‌عوارض)؛ فقط وقتی
  نسخه‌ی قدیمی‌تری هست فاز ازِ Hidden بهِ Offer می‌رود.
- CSS: خانواده‌ی `.update-dialog` کنارِ `.install-dialog` — همانِ هندسه و انیمیشنِ ورود؛ دکمه‌هایِ آیکونی هم‌قدِ
  دکمه‌هایِ ۲۹pxاییِ v0.9.62؛ متریال‌هایِ Aero (شیشه + لبه) و Aqua (مینا + براق) همانِ رنگِ نقش‌ها را نگه می‌دارند.
- دکمه‌ی `gio` وقتی هست فقط برایِ خودِ سطل زباله به کار می‌رود؛ تست‌هایِ درون‌فایلیِ باتری با ریشه‌ی سطلِ موقتی
  کلِ جریان را ایزوله اجرا می‌کنند.

### تست‌ها

- هسته (updater.rs): `version_parsing_reads_the_first_dotted_run`، `versions_compare_numerically_not_lexicographically`
  (۰٫۹٫۹ < ۰٫۹٫۱۰، ۰٫۱۰٫۰ > ۰٫۹٫۶۲)، `the_canonical_name_carries_the_version_for_the_next_update`،
  `a_plan_targets_the_newest_older_copy_and_sweeps_every_older_one` (هدف = تازه‌ترینِ قدیمی؛ نسخه‌ی برابر و بی‌نسخه بیرون)،
  `no_older_copy_means_no_plan`، `trash_moves_the_file_and_writes_the_freedesktop_info` (Path/DeletionDate)،
  `trashing_the_same_name_twice_does_not_collide` (پسوندِ `.2`)، و دو ادغامِ کاملِ ایزوله:
  `the_update_replaces_the_old_install_and_rebuilds_every_integration` (کپیِ ۰۷۵۵ + جارویِ هر دو کپیِ قدیمی بهِ سطل +
  Exec/Icon از نو + میان‌بر و رپر تازه) و `the_update_never_invents_a_shortcut_or_command`.
- قراردادِ GUI: `v0963_the_self_update_popup_and_the_precise_replacement` نگه می‌دارد: ماژول و پنج نقطه‌ی کشف، فاز‌هایِ
  دیالوگ و دکمه‌هایِ ✓/✗، رشته‌هایِ هر دو زبان، CSS و متریال‌ها، مونتِ رویِ شل، و قاعده‌یِ «هیچ نوشتنِ خودکارِ دسکتاپ
  درِ راه‌اندازی» (نصب همچنان فقط باِ دکمه).

## 0.9.62 (اقیانوسِ ماهی‌دار + نام‌گذاریِ دوبارهٔ انیمیشن‌های پس‌زمینه + جابه‌جاییِ دکمه‌های SSH + دکمه‌های کوتاه‌تر) — گزارشِ میدانیِ پس ازِ v0.9.61

گزارشِ میدانیِ v0.9.62: «میتونی یه سری تغیرات برای انیمیشن های waterfall انجام بدی؟ برای bubble اسمشو عوض کن به ocean،
یه سری ماهی اضافه کن که شنا کنن به اضافه ی bubble های بیشتر مثلا ۱۵ درصد حباب بیشتر. برای انیمیشن چشمک هم تعداد چشمک
هارو بیشتر کن ۳۰ درصد؛ تعداد شهاب سنگ هارو هم ۱۰ درصد بیشتر کن؛ طول عمر شهاب سنگ هارو هم رندوم کن بین ۱ تا ۳
ثانیه. اسم انیمیشن های آبشاری هم عوض کن به یه چیز دیگه شبیه اینیمشن های پس زمینه؛ برای آبشار محتوا و آبشار ساید بار
هم همینکارو بکن یه اسم دیگه بنویس براش. توی صفحه ی ssh هم یه تغیر کوچیک دیگه هست: دکمه ی refresh رو بزار بغلِ
start ssh server نه وسط دوتا دکمه، کنار دکمه ی استارت؛ دکمه ی advanced setting هم بزار سمت راست دکمه ی connect in
new terminal. یه تغیر کوچیک دیگه هم که به نظرم خوب میشه: دکمه هایی که مثل start ssh server و enable start at boot
هستن یه کم خود دکمه‌شون رو کوچیک کنی عمودی — متن نیست، خود دکمه که داخلشون ان یکم بزرگه؛ برای همهٔ دکمه‌های
اینطوری ۱۵ درصد اندازه‌شون رو عمودی کم کن.» — چهار کار.

### خانوادهٔ اقیانوس: ماهی‌ها و حسابداریِ تراکم

- **تغییر نام:** خانوادهٔ Bubble حالا **Ocean** است (`WaterfallKind::Ocean`)؛ اسلاگِ ذخیره‌شده همان `"bubble"` می‌ماند —
  تنظیمِ نصبِ موجودِ کاربر همان خانواده‌ای را می‌گیرد که انتخاب کرده بود، بدونِ هیچ مهاجرتی. گزینهٔ دراپ‌داون هم
  «اقیانوس / Ocean» شد.
- **ماهی‌ها (~۱۲٪ از تولدها):** `spawn_fish` — ردیِ افقی که کلِ سطح را با لاینِ شناکردنِ خودش قطع می‌کند: از لبهٔ یک
  طرف وارد، از لبهٔ طرفِ دیگر خارج (کلیپِ midground هر دو انتها را مثلِ ترفندِ Y-منفیِ گلبرگ‌ها پنهان می‌کند)،
  رویِ بزیهٔ تقریباً مستقیم با بالاپایینِ ملایمِ عمودی (ریتمِ خودِ آب) و «دماغ» در جهتِ حرکت با چرخشِ ثابتِ پخته‌شدهٔ
  **۰° یا ۱۸۰°** — همان ترفندِ خودِ شهاب: سیلوئتِ ماهی بالا-پایین متقارن است، پس فلیپ به‌عنوانِ شنا به سمتِ مقابل
  خوانده می‌شود؛ بدونِ چرخشِ ناگهانی و بدونِ لرزش (ماهی غلت نمی‌زند). بدنهٔ CSS: بیضیِ رنگ‌گرفته از پالت + بالهٔ
  دُمِ چنگالی (clip-path) + نقطهٔ چشم — همه از همان `--fill/--glow/--size` زندهٔ پرواز.
- **+۱۵٪ حباب، +۳۰٪ چشمک، +۱۰٪ شهاب:** ضریبِ تراکمِ هر دو خانوادهٔ Ocean و Blink از ۱٫۱۰ به **۱٫۴۵** رفت (سقفِ
  Normal ‏۱۸→۲۶، Reduced ‏۶→۹، و کَدنسِ تولد با همان ۱٫۴۵ فشرده شد — شمارِ روی-صفحه گره‌خورده به کَدنس است نه سقف):
  بازویِ Ocean پس ازِ سهمِ ~۱۲٪ ماهی‌ها، حباب‌ها را دقیقاً +۱۵٪ رویِ شمارِ v0.9.55 می‌رساند؛ بازویِ Blink چشمک‌ها را
  +۳۰٪. سهمِ قرعهٔ شهاب ۲۲٪→**۲۴٪** (+۱۰٪ از قرعه‌ها) و طولِ عمرِ هر شهاب حالا **رندومِ ۱ تا ۳ ثانیه** است به جایِ
  ردِ زیر-ثانیه‌ای قدیمی — خطِ شهاب حالا کرُزِ خودش را دارد.

### نام‌گذاریِ دوباره: انیمیشنِ پس‌زمینه و backdrops

- دراپ‌داونِ انتخابِ خانواده: «انیمیشنِ آبشار / Waterfall animation» → **«انیمیشنِ پس‌زمینه / Background
  animation»** — همان انتخابِ ذخیره‌شده برای هر دو سطح (اسلاگ‌ها و `data-setting-id`ها دست‌نخورده؛ جست‌وجوی تنظیمات از
  همان برچسب‌ها تغذیه می‌شود).
- کلیدهای per-surface: «آبشارِ سایدبار» → **«پس‌زمینهٔ سایدبار / Sidebar backdrop»** و «آبشارِ محتوا» →
  **«پس‌زمینهٔ محتوا / Content backdrop»**؛ جمله‌های توضیح هم از «گل‌باران» (منحصر بهِ گلبرگ) به «انیمیشنِ شناور»
  (خنثی نسبت بهِ هر سه خانواده) تغییر کردند — هر دو زبان، هر پنج رشته.

### صفحهٔ SSH: مهاجرتِ دو دکمه به هدینگ‌ها

- **Refresh** از هدرِ صفحه به هدینگِ جزیرهٔ SSH server رفت — بغلِ خودِ دکمهٔ Start/Stop server با ترتیبِ
  [refresh, start, boot]: کنارِ دکمهٔ استارت، بیرونِ جفتِ سرور (نه «وسطِ دو تا دکمه»). هدرِ صفحه‌ی SSH با رفتنِ
  آخرین وظایفش بازنشسته شد — صفحه با جزیرهٔ سرور شروع می‌شود.
- **Advanced settings** به هدینگِ جزیرهٔ Connect رفت، در ترتیبِ DOM قبل ازِ دکمه — یعنی در ردیفِ RTL دقیقاً
  **سمتِ راستِ دکمهٔ connect in new terminal** (در LTR کنارِ چپش)؛ دیالوگ همان قبلی است، فقط دکمه جابه‌جا شد.

### دکمه‌های عملیاتی: ۱۵٪ کوتاه‌تر

- `.action-button` عمودیِ خودش را از ‏۳۴px به **۲۹px** (−۱۵٪) داد — متن و فونت دست‌نخورده، فقط بدنهٔ دکمه (گزارش:
  «متن نیست، دکمه‌ی که داخلشون ان یکم بزرگه»). هر سه متریال (Default/Aero/Aqua) و همهٔ دکمه‌های این خانواده — از
  start ssh server و enable at boot گرفته تا refresh و advanced و بقیه — هم‌قدِ کوتاه‌تر شدند؛ درِ خطر و حالت‌های
  disabled دست‌نخورده.

### تست‌ها

- واحد (petals): `bubbles_start_below_the_bottom_and_exit_above_the_top` بازنویسی شد — دو عضوِ خانواده (حباب / ماهی:
  عبورِ کامل، دماغِ ثابتِ ۰/۱۸۰، بدونِ sway افقی، اندازهٔ درشت‌تر)، slug-round-trip با Ocean؛
  `blink_stars_hold_their_point_and_meteors_streak_downhill` عمرِ ۱–۳ ثانیه؛
  `a_kind_switch_regenerates_the_population_under_the_new_look` ماهی را با دماغِ ثابت قفل می‌کند؛
  `the_ocean_and_blink_families_fly_the_v0962_density_report` (جانشینِ تستِ ۱۰٪) ضریبِ ۱٫۴۵ و سقفِ ۲۶ و کَدنسِ
  ~۴۵٪ را می‌گیرد. i18n: برچسب‌های جدیدِ EN/FA قفل شدند. Contract:
  `v0962_ocean_fish_the_backdrop_renames_and_the_ssh_heading_moves` (اسلاگ، ماهی، ۲۴٪، ۱–۳s، برچسب‌ها، ترتیبِ
  دکمه‌های SSH، ۲۹px) + به‌روزسازیِ تست‌هایِ تاریخیِ v0.9.48/54/55 برایِ نام‌ها و Ocean.

## 0.9.61 (پارکِ تبِ رهاشده + ثباتِ هندسیِ جزیره‌ها + کارتِ hover ابزارها) — گزارشِ میدانیِ پس ازِ v0.9.60

گزارشِ میدانیِ v0.9.61: «یه باگ جالبی پیدا کردم: توی داشبورد یه عالمه تست هر ثانیه انجام میشه، حتی وقتی توی
تبِ دیگه‌ای مثل setting هستم — هم بده برای پرفورمنس هم مصرف دیتا. اون تبی که هستیم فقط کار کنه؛ بعد از عوض
شدنِ تب یه تایمر مثلا ۳۰ ثانیه اجرا بشه و بعدش تبِ قبلی رو خاموش کنه. حواست باشه: برای پس‌زمینه‌هایی که
کاربر خودش اجراش کرده (صفحهٔ ssh، تستِ سرعت که کاربر زده) اعمال نشه — بیشتر برای تستِ میرورها و سرورهاست.
ضمنا جزیرهٔ vpn proxy providers رو گذاشتی «داخلِ» جزیرهٔ prefixes — قرار بود جزیرهٔ جدای بعد از prefixes
باشه؛ و یه سری دکمه باید رو‌به‌روی متنِ تیترِ جزیره‌ها برن: make prefix کنار prefixes، refresh health کنار
endpoint health، دو دکمهٔ working/all بالای جزیرهٔ سلامت، start ssh server و enable start at boot رو‌به‌روی
ssh server، connect in new terminal رو‌به‌روی connect، متنِ secure shell بالای refresh پاک بشه؛ توی هر چهار
جزیرهٔ network داشبورد دکمهٔ scanning/paused بغلِ متنِ عنوان باشه نه بغلِ دراپ‌داون؛ و توی صفحهٔ about برای
ابزارهای diagnosticsها hover بیاد: ابزار ping / کاربرد: … / اهمیت: زیاد / این ابزار برای … است.»

### پارکِ تبِ رهاشده (گراسِ ۳۰ ثانیه‌ای)

- **سیاست (`pages.rs`):** ثابتِ `PAGE_PARK_GRACE_SECS = 30` و `page_alive_within` — صفحه‌ای که آخرین بار
  (در کمتر از ۳۰ ثانیه) فعال بوده «زنده» است؛ هرگز باز‌نشده هرگز زنده نیست. ساعتِ پارک (`page_seen`) هر تیک،
  صفحهٔ فعال را علامت می‌زند؛ رهاشدنِ تب یعنی شمارشِ معکوسِ ۳۰ ثانیه از آخرین دیده‌شدنش، و برگشتنِ زودتر
  تایمر را بی‌دردسر ری‌ست می‌کند (هیچی معلق دیده نمی‌شود).
- **دروازه‌ها در زمان‌بند:** اسکنِ هدف‌ها فقط وقتی Dashboard یا Mirrors زنده‌اند (ردیف‌های میرور همان snapshot
  را می‌خوانند)؛ جمع‌آوریِ environment (IP عمومی و …) فقط وقتی Dashboard یا TrafficWatch زنده‌اند (تشخیصِ
  تونل به آن وصل است)؛ رفرشِ خودکارِ Traffic Watch از «فعال همین حالا» به «زنده با گراس» نرم شد. در برگشت،
  همان تیکِ اول cadence از سر گرفته می‌شود (پرچم‌های first_* فرصتِ ازدست‌رفته را جبران می‌کنند).
- **کارهای کاربر-آغاز دست‌نخورده‌اند — شمرده و قفل‌شده:** اجرای تستِ سرعت (تا پایانش)، رفرشِ سلامتِ سرورها،
  اقداماتِ سرورِ SSH، sessionِ measure usage و تستِ دستیِ میرورها همه در spawnهای خودشان اجرا می‌شوند و
  ساعتِ پارک هیچ‌وقت به آنها نمی‌رسد — دقیقاً استثنای گزارش. تستِ contract دقیقاً پنج دروازهٔ alive را
  قفل می‌کند (Dashboard×2، Mirrors، TrafficWatch×2) تا بعدها چیزی ناخواسته گیت نخورد.

### جزیرهٔ ارائه‌دهنده‌ها: جدا و زیرِ prefixes

- v0.9.60 پنل را به‌صورتِ sub-islandِ تودرتو داخلِ جزیرهٔ prefixes نشاند؛ گزارشِ این بار «نه داخلش — جزیرهٔ
  جدای بعد از prefixes» خواست. حالا `Island` بچهٔ مستقلی است با تیترِ خودش، بلافاصله بعد ازِ جزیرهٔ prefixes؛
  پوستهٔ `.traffic-sub-island` بازنشسته شد و ردیف‌ها داخلِ `.traffic-provider-list` (همان چیدمانِ LTR و
  همان دروازه‌های privacy و سقفِ ۳ خط) سوارند. دکمهٔ Make prefix همان جایگاه v0.9.56 خودش را نگاه داشت —
  رویِ هدینگ، رو‌به‌رویِ تیتر.

### الگویِ ثابت: دکمه‌ها رویِ هدینگ، رو‌به‌رویِ متن

- `Island` اسلاتِ `heading_after_title` گرفت — کنترلی که بغلِ خودِ تیتر می‌نشیند (هدینگ بهِ هیچ روشی نمی‌شکند
  که جزیره‌ها ناهم‌قد بشوند).
- **داشبورد، هر چهار جزیرهٔ network:** دکمهٔ scanning/paused حالا بغلِ متنِ عنوان است (heading_after_title)
  و دراپ‌داونِ پیشوند تنها مالکِ انتهای ردیف ماند — v0.9.44 دو کنترل را در `island-heading-actions` کنارِ هم
  می‌نشاند؛ حالا مطابقِ گزارش جدا شدند.
- **تستِ سرعت:** دکمهٔ Refresh health و چیپ‌های WORKING / ALL از ردیفِ داخلِ محتوا (`.endpoint-health-toolbar`
  بازنشسته) به هدینگِ جزیرهٔ Endpoint health رفتند — رو‌به‌رویِ تیتر، با wrapِ امن در عرض‌های خیلی کم.
- **SSH:** متنِ eyebrow «SECURE SHELL» بالای Refresh پاک شد (هدر فقط Refresh و Advanced settings دارد)؛
  دکمه‌های Start/Stop server و Enable/Disable boot از ردیفِ داخلِ جزیره به هدینگِ SSH server (کلاسِ
  `ssh-server-island`) و دکمهٔ Connect in new terminal به هدینگِ جزیرهٔ Connect منتقل شدند — فرم زیرشان
  دست‌نخورده، فقط جای دکمه عوض شد.

### کارتِ hover ابزارهایِ diagnostics

- هر ردیفِ ابزار در صفحهٔ About/Diagnostics `data-tip` چهار-خطی گرفت: «ابزار ping / کاربرد: بررسی اتصال ICMP /
  اهمیت: زیاد / داشبورد و مدیریتِ هدف‌ها با این ابزار بالا بودنِ هر سایت و سرور را می‌سنجد.» — اهمیت مستقیم از
  گروهِ نیازمندی می‌آید (Must→زیاد، Better→متوسط، Optional→کم) و خطِ آخر برایِ هر ۲۳ ابزار در هر دو زبان می‌گوید
  کدام بخشِ برنامه نیشش را می‌خواهد و چه می‌کند. حبابِ همان data-tip با overrideِ `.table-list.diag-tools`
  (pre-line، سقفِ عرض) چند-خطی شد — بقیهٔ تول‌تیپ‌هایِ برنامه تک‌خطی ماندند.

### تست‌ها

- واحد: `v0961_page_alive_inside_the_grace_and_parked_after_it` (گراسِ نیمه‌باز)،
  `v0961_tool_hover_card_names_the_need_and_the_importance` (چهار خط، اهمیت از گروه، هر دو زبان).
  Contract: `v0961_tab_parking_and_heading_consistency` (پنج دروازه، چهار جزیرهٔ pill-بغلِ-تیتر، حضورِ دکمه‌ها
  در هدینگ‌ها، حذف‌ها، کارتِ hover) + بازسازیِ تستِ v0.9.60 برایِ جزیرهٔ مستقل. تست‌هایِ تاریخیِ v0.9.58/59
  دیگر عددِ نسخه را سخت نمی‌گیرند (هر نسخه عددش را فقط تستِ خودش قفل می‌کند) و تستِ v0.9.45 خطِ زمان‌بند را
  به شکلِ جدیدش می‌خواند. صفر هشدار کامپایل در هر دو crate (دو doc-commentِ بی‌اثر i18n به کامنتِ معمولی و
  as_strِ petals با allow که جفتِ from_str بمانَد).

## 0.9.60 (جزیرهٔ زیرِ پیشوندها + Find همیشه در یک ردیف + پاک‌شدنِ فلشِ بی‌معنی + حسابداریِ usage مبتنی بر سوکت) — چهار گزارشِ میدانیِ Traffic Watch

گزارش میدانیِ v0.9.60: «خیلی خب انگار درست شد میتونه تشخیص بده چی به چی وصل شده خوبه. حالا بیا اون vpn
proxy providers رو بردار بزارش توی یه جزیره زیر جزیریه ی prefixes. بعدش بیا اون find که کنار دکمه‌های
all هست رو طوری بساز ایندفعه که توی هر اندازه‌ای کنار اون دکمه‌ها بمونه — الان اگه برنامه صفحه‌اش کوچیک
بشه اون توی یه خط بودن این ردیف به هم میریزه و find میره بالاتر. یه گلیچ هم داره: برای پروسس‌هایی که دراپ
داون دارن یه فلش گذاشتی جلوشون که به کره اشاره میکنه و بی‌معنیه — فقط از پروسسِ اصلی برش دار، نه ردیف‌های
داخلِ دراپ‌داون. بعدش measure usage بعد اپدیت درست کار نمیکنه — هم کدش رو اپدیت کن هم منطق نمایش‌ش رو:
از این به بعد فقط پروسس‌های اصلی این value رو نشون بده، ولی استفاده‌ی sub process‌ها / ردیف‌های داخلِ
دراپ‌داون رو هم جمع کن و به همین value اضافه کن» — چهار کار؛ تشخیصِ چی به چی وصل شده دست‌نخورده ماند.

### جزیرهٔ زیرِ جزیرهٔ prefixes

- پنلِ «تأمین‌کنندگانِ وی‌پی‌ان و پراکسی» (خلاصهٔ v0.9.57) از بالای جدولِ اتصالات برداشته شد و به‌صورتِ
  **SUB-ISLAND** (کارتِ حاشیه‌دار با تیترِ خودش: `.traffic-sub-island`) در پایینِ جزیرهٔ جست‌وجوی پیشوند
  نشست — همون سه خطِ «چه هست / inbound / چه کسانی سوارش هستند و خروجیش کجاست»، همان دروازهٔ privacy و
  همان سقفِ سه خطِ پرکارترین اول؛ فقط جای‌گذاری‌اش عوض شد («زدن به چشمِ جدول» گزارش شده بود).

### Find در هر اندازه‌ای کنار دکمه‌ها

- ردیفِ ابزار، `flex-wrap: nowrap` شد و جعبه‌ی Find تا کفِ ۶۴px جمع می‌شود؛ چیپ‌ها داخلِ ظرفِ خودشان
  می‌شکنند. روتِ ستونیِ ۷۲۰px (که Find را «یک خط بالا می‌برد») بازنشسته شد — در هر عرضی، Find در همان
  ردیفِ دکمه‌های ALL / PROXY / TUN / BYPASS / DIRECT می‌ماند.

### فلشِ بی‌معنی از سرِ ردیف‌های دراپ‌داون

- سرِ گروهِ چند-اتصالی دیگر «→ کره» ندارد (گروهِ چند-اتصالی «یک» مقصد ندارد؛ فلشِش بی‌معنی بود). ردیفِ
  تک‌اتصالی و ردیف‌های داخلِ دراپ‌داون فلشِ خودشان را نگه می‌دارند.

### حسابداریِ usage مبتنی بر سوکت (کد + نمایش)

- **کد:** نمونه‌برداری حالا PER SOCKET کلید می‌شود — سه‌گانهٔ (process · local · peer) که ss روی ردیفِ
  سوکت چاپ می‌کند — و گام‌ها موقعِ تیک‌های یک‌ثانیه‌ای به‌ازایِ هر سوکت حساب می‌شوند، بعد به‌ازایِ نامِ
  فرایند تجمیع می‌شوند. شمارنده‌هایِ هسته برایِ هر سوکت a monotonic‌اند تا لحظه‌ی بسته‌شدن، پس:
  (الف) فرایندی که سوکت‌هایش را عوض می‌کند (پنج‌هزار بایتی بسته، تازه‌ای از صفر بالا می‌آید — موتورِ
  وی‌پی‌ان، مرورگر) دیگر گرسنه نمی‌ماند — نسخهٔ v0.9.56 کلیدِ «نام» را مقایسه می‌کرد و سایهٔ کلِ سقوط‌یافته،
  رشدِ سوکتِ تازه را تا ابد می‌بلعید؛ (ب) یک لحظه‌ی دید‌نشستنِ یک سوکت دیگر «کل تاریخچهٔ فرایند» را
  دوباره نمی‌شمارد — قانونِ قدیمیِ «غایب از نمونهٔ قبل = کلِ مقدارِ فعلی» رویِ کلیدِ نام، بعد از هر غفلت
  کلِ جاری را اضافه می‌کرد؛ (ج) نمونهٔ شروعِ session همهٔ سوکت‌های از‌پیش‌موجود را seed می‌کند، پس بایت‌های
  تاریخیِ سوکتِ قدیمی هرگز دوباره شمرده نمی‌شوند. آزمون‌هایِ واحد برایِ هر سه رگرسیون.
- **نمایش:** چیپِ usage فقط رویِ ردیفِ اصلی می‌نشیند (هرگز زیرردیف) و مقدارش «کلِ session آن فرایند» است —
  زیرِ حسابداریِ per-socket، هر سوکتِ آن فرایند (هر زیرردیفِ دراپ‌داون، هر PID هم‌نام) در همان یک عدد جمع
  می‌شود؛ یعنی «جمعِ استفاده‌ی sub process‌ها + خودِ فرایند» دقیقاً همان چیپی است که ردیفِ اصلی نشان می‌دهد.

## 0.9.59 (ادغامِ دو شاخهٔ گمشده + مسیریابیِ سیاست‌یافته + انتسابِ امتیازدار) — چرا TUN هنوز دیده نمی‌شد: روت‌های جدول‌های غیرِ اصلی؛ چرا PROXY در تولید واقعی کور بود: پرچمِ `-a`؛ چرا ردیف‌های عجیب: TIME-WAIT و سوکت‌های بدونِ مالک

گزارش میدانیِ v0.9.59: «احساس میکنم برگشتی به چندتا نسخه ی قبلی و اونو داری ادیت میکنی مگه نه؟الان داری کدوم
نسخه رو ادیت میکنی و چه نسخه هایی توی حافظه ات داری؟» — حق با شما بود: دو درختِ موازیِ v0.9.58 از دو پایهٔ
متفاوت (یکی روی v0.9.57، یکی روی zipِ v0.9.55) ساخته شده بودند و هر کدام fixهایِ دیگری را نداشتند؛ همین
بود که پریفیکسِ v0.9.56/57 و قابلیت‌های v0.9.57 «حذف شده» دیده می‌شدند. این نسخه ONE TREE است: ادغامِ کاملِ
هر دو شاخه + سه ریشه که در هیچ‌کدام نبود.

- **مسیریابیِ سیاست‌یافته (ریشهٔ «TUN هنوز دیده نمی‌شود»):** کلاینت‌هایی مثل Throne در حالتِ TUN ترافیک را با
  fwmark و جدول‌های روتِ غیرِ اصلی هدایت می‌کنند؛ هر دو سیگنالِ per-socket نسخه‌ی v0.9.57 (آدرسِ سورسِ سوکت و
  `ip route get` مقصد) فقط جدولِ MAIN را می‌بینند، پس هر ردیف «wlan0/BYPASS» جواب می‌داد در حالی که داشبورد می‌گفت
  «routing». حالا `ip route show table all` (هر دو خانواده) داخلِ topology پروب می‌شود؛ مقصدی که داخلِ پریفیکسِ
  روتِ TUN از «هر» جدولی بیفتد TUN خوانده می‌شود (بلندترین پریفیکسِ منطبق برنده)، و هم‌خانه‌هایِ LAN روی
  مسیرِ فیزیکیِ خودشان می‌مانند (هیچ VPNی شبکهٔ محلی را روت نمی‌کند) — fake-IP همان TUN می‌ماند.
- **پرچمِ `-a` (ریشهٔ «پروکسی در تولید واقعی هیچ‌کاری نمی‌کرد»):** `ss` بدونِ `-a` ردیف‌های LISTEN را پنهان
  می‌کند؛ کلِ پایپ‌لاینِ listener (کشفِ رله، انتسابِ PROXY، حذفِ پایِ تکراری) روی جدولِ خالی اجرا می‌شد در حالی
  که تست‌هایِ واحد LISTENها را دستی تزریق می‌کردند و سبز می‌ماندند. پرچم‌ها حالا در یک ثابتِ `SS_ARGUMENTS`
  هستند و تستِ قراردادی رویش گار می‌گذارد.
- **انتسابِ امتیازدار (ریشهٔ «یه سری پروسس عجیب»):** `ss -p` فقط سوکت‌های هم‌کاربر را اسم‌گذاری می‌کند؛ کلاینتِ
  VPN که root اجرا شده (TUN به root یا CAP_NET_ADMIN نیاز دارد) در جدول «unknown» است. اسکنِ bounded از
  `/proc/<pid>/comm` (برای همه قابلِ خواندن) موتورهایِ کاندید را اسم می‌برد؛ inboundِ پروکسیِ بی‌نام اسمِ موتورِ
  منتسب را می‌گیرد (یا اسمِ خودِ اینترفیسِ تونل: brave → throne-tun)، پای‌هایِ پذیرفته‌شدهٔ بی‌نام حذف می‌شوند و
  گرافِ تأمین‌کننده می‌گوید تونل را چه کسی در دست دارد. TIME-WAITها (دفترِ حسابِ هسته، بی‌مالکِ همیشگی) از کلِ
  جدول حذف شدند.
- **فالبکِ روتِ پیش‌فرض:** وقتی `ip route get` به مقصدِ پروب جوابی ندارد، `route show default` با کمترینِ metric
  جواب می‌دهد (روتِ تونلِ full-tunnel با metricِ کمتر از LAN برنده می‌شود)؛ پارسرِ `dev` مشترک شد و تست گرفت.
- **پریفیکس‌ها:** سیستمِ پریفیکسِ v0.9.56/57 — چه اندازه‌گیریِ آدرس‌های اینترفیس و چه UI ساختاریافتهٔ جزیرهٔ
  پیشوندها — بایت‌به‌بایت همان است؛ فقط `parse_policy_routes` (جدید) از همان `prefix_contains` مشترک استفاده
  می‌کند.

## 0.9.58 (رلهِ مبتنی بر شاهد) — ریشهٔ واقعیِ «هیچ ردیفِ TUN دیده نمی‌شود»؛ سیلِ UPSTREAM زیرِ `unknown`؛ آدرس‌های IPv4-mapped؛ پریفیکس‌ها دست‌نخورده

گزارش میدانیِ v0.9.58: «خیلی خب انگار الان پروکسی کار میکنه یکم باگیه ولی کار میکنه ولی tun نه. توی عکس هم بهت
نشون دادم یه سری پروسس هستن که عجیبه دیده میشه. انگار باگیه ولی تو مسیر درستی هستیم حالا چک کن ببین چرا هنوز
tun رو درست تشخیص نمیده. بعدش به کد پروکسی دوباره نگاه کن ببین چرا کار نمیکنه. … خیلی از قابلیت هایی که تو
اپدیت اخر بودن حذف شدن یا برگشتن با حالت قبلی مثلا اون prefix که درست کرده بودی الان برگشته به اپدیت های
قبلی» — سه کار + یک راستی‌آزمایی.

### ریشهٔ واقعیِ «TUN هنوز دیده نمی‌شود» — آزمونِ رله

- تشخیصِ per-socket خودِ v0.9.57 **درست کار می‌کرد**؛ چیزی که خروجی را می‌بلعید، برچسبِ UPSTREAM بود: آزمونِ
  «رله» = «فرایندی که شنونده دارد و به بیرون هم وصل می‌شود» با **«هر سوکتِ خروجیِ دلخواه»** پیاده شده بود. پس
  خودِ مانیتور (بایندِ UDP مسیرِ اسکن + سوکت‌های اسکنِ سوار بر تونل)، kdeconnectd (شنوندهٔ ۱۷۱۶ + پایش تلفن)، و
  **هر دیمونِ root زیرِ تجمیعِ بی‌نامِ `unknown`** هم «تأمین‌کنندهٔ پروکسی» خوانده می‌شدند — و برچسبِ UPSTREAM دقیقاً
  همان ردیف‌های TUN را می‌بلعید که طبقه‌بندیِ per-socket تازه آشکارشان کرده بود؛ آن‌وقت دویست ردیفِ `unknown`
  با UPSTREAM PROXY سیل می‌زد (همان «یه سری پروسس هستن که عجیبه دیده میشه»).
- آزمون حالا **مبتنی بر شاهد** است: رله یعنی (الف) پورتِ ورودیِ پراکسیِ شناخته‌شده / پورتِ خودِ پروکسیِ سیستم /
  نامِ موتورِ شناخته‌شده / نگه‌دارندهٔ fd تونل — یا (ب) **رفتار**: «اپِ دیگریِ محلی همین الان به یکی از پورت‌های
  شنونده‌اش وصل شده» **همزمان** با «فرایند به همتای غیرِمحلی وصل است». شنوندهٔ ساده با ترافیکِ خروجی «مشتری» است،
  نه «تأمین‌کننده». خانوادهٔ DNS (۵۳ / ۵۳۵۳ / ۵۳۵۵) از مسیرِ رفتاری معاف است: رزیلورِ هر ماشینِ به‌خودی‌خود پرسش‌های
  محلی را می‌گیرد و به بالا می‌فرستد — این نمی‌تواند «تأمین‌کنندهٔ پروکسی» خوانده شود؛ ردیف‌های رزیلورِ اپ‌ها
  LOCAL می‌مانند با رزیلور به‌عنوانِ مقصدِ پیکان.
- تجمیعِ بی‌نامِ `unknown` (هر سوکتی که جدولِ بدونِ دسترسیِ کامل نمی‌تواند نام‌دار کند — دیمون‌های root **و**
  هستهٔ root-run وی‌پی‌ان با هم) **هرگز** برچسبِ UPSTREAM نمی‌گیرد: ردیف‌هایش طبقه‌بندیِ per-socket خودشان را
  نگه می‌دارند (خروجیِ fwmark-شدهٔ موتور = BYPASS رویِ دستگاهِ فیزیکی؛ سوکت‌های rootِ سوار بر تونل = TUN)، و
  گرافِ تأمین‌کنندگان همچنان ورودی و مشتریانش را نام می‌برد («چه پراکسی/ایپی‌ای بی‌نام داده و چه اپ‌هایی
  سوارندش»).

### تطبیقِ آدرس‌ها

- همتاهای `::ffff:a.b.c.d` (ردیف‌های `[::ffff:10.225.95.32]:44808` سوکت‌های دو-پشته) به IPv4ِ ساده نرمال می‌شوند —
  تا مجموعهٔ آدرس‌های خودِ ماشین، بازهٔ فیک-آی‌پی و پیشوندهای توپولوژی همه همان آدرسِ واقعی را ببینند.
- کلِّ بازهٔ 127.0.0.0/8 (نه فقط دو لفظِ 127.0.0.1 و ::1) لوک‌بک خوانده می‌شود: ردیف‌های 127.0.0.53 و
  127.0.0.2 LOCAL می‌مانند، نه اینکه از fallbackهای دستگاه به DIRECT (lo) یا UNKNOWN نشت کنند.
- سقفِ پرس‌وجویِ مسیر حالا «۹۶ همتای یکتا» را می‌شمارد (قبلاً take-96 پیش ازِ حذفِ تکراری‌ها بود و صد ردیفِ
  هم‌مقصدِ شلوغ کلِ بودجه را می‌خورد).

### «پریفیکس‌ها برگشته‌اند» — درختِ کد نه؛ باینریِ کهنه

- بررسیِ درختِ v0.9.57 نشان داد کاوشگرِ ساخت‌ویرایشِ پریفیکس (نام/آدرس/پورت/نوع/نماد + هشت گلیف) **کاملاً
  حاضر** است و v0.9.55 اصلاً نداشتشان — «برگشتن به اپدیت‌های قبلی» یعنی AppImageِ کهنه‌ای هنوز اجرا می‌شده.
  این نسخه شماره‌اش به 0.9.58 خورد تا در صفحهٔ About (GUI) و About/Diag (TUI) از باینریِ در حالِ اجرا
  خوانده شود؛ تستِ قراردادیِ جدید هم قطعه‌های کاوشگر را قفل می‌کند تا هیچ آپدیتی نتواند بی‌صدا حذفشان کند.
  خودِ سیستمِ پریفیکس (مدل/ماندگاری/رابط) یک‌کلمه دست نخورده — طبقِ گزارشِ قبلی: «خوب شده نیازی به تغیر نداره».

### پیمایشِ قواعد

- تست‌ها: سه تستِ جدید در هسته (شنوندهٔ ساده با سوکتِ خروجی رله نیست — ردیف‌های TUN مانیتور زنده می‌مانند و
  kdeconnectd BYPASS می‌خواند؛ تجمیعِ root هرگز سیلِ UPSTREAM نمی‌زند و گرافِ تأمین‌کننده ورودی/مشتریانش را
  نگه می‌دارد؛ ردیف‌های DNSِ محلی LOCAL سرویس‌اند نه PROXY) + بازنویسیِ تستِ رزیلور + تستِ قراردادیِ v0.9.58
  در gui_contracts (شاهد-محوریِ رله، معافیتِ `unknown`، نرمال‌سازی، بقایِ بایت‌به‌بایتِ UI پریفیکس، و شمارهٔ
  نسخه).

## 0.9.57 (طبقه‌بندیِ per-socket و گرافِ تأمین‌کنندگان) — سه سیگنالِ جدید برای هر سوکت؛ فیک-آی‌پی؛ گرافِ «چه اپی چه می‌دهد و چه اپ‌هایی وصل شده‌اند»؛ کشِ پروکسیِ سیستم

گزارش میدانیِ v0.9.57: «الان من با throne qt سیستم رو tun کردم ولی توی برنامه همه ی پروسس هارو نوشته
bypass در صورتی که خیلی از اپ ها دارن از tun استفاده میکنن. پروکسی هم نشون نمیده کدوم اپ ها از
پروکسی دارن استفاده میکنن؛ مینویسه direct در صورتی که brave مثلا وصله به یه ایپی که یه اپ دیگه
مثلا فیلتر شکن داده بهش. هنوز اشتباه محاسبه میکنه. ولی سیستم ساخت پریفیکس خوب شده نیازی به تغیر
نداره. یکم رو بک اند و محاسبه اش کار کن درست در بیاره. باید بتونه تشخیص بده که کدوم اپ به tun وصله
کدوم اپ به پروکسی وصله و چیکار میکنه اینارو باید در بیاره. باید یه تشصیخ دیگه هم بده که کدوم اپ به
کدوم وصل شده نه دقیق ولی باید بدونه مثلا پروکسی یا ای پی که یه اپ داده مثلا throne qt چیه و کدوم
اپ ها وصل شدن بهش این رو دقیق باید در بیاری. فقط هم برای throne qt نباید باشه هر وی پی انی رو باید
بشناسه یه جوری باید گلوبال تور باشه که به مشکل نخوره.» — چهار کار (پیشوندها دست‌نخورده).

### ریشهٔ واقعیِ «همه‌ی ردیف‌ها bypass / direct»

- تنها سیگنالِ per-مقصدِ v0.9.56 پرس‌وجویِ `ip route get` برای **۶۴ همتای یکتای اول** بود. در حالتِ TUN
  با فیک-آی‌پی هر سوکت یک مقصدِ سینتتیکِ یکتا دارد، پس هر ردیفِ بعد از سقف بدون هیچ دستگاهی جا
  می‌ماند و پرچمِ «تونل فعال» رویش BYPASS می‌زد (وقتی پرچم کهنه بود DIRECT) — دقیقاً گزارشِ
  «همه ی پروسس هارو نوشته bypass». سه سیگنالِ ارزان‌تر، به‌ترتیب، حالا هر ردیف را جای‌گذاری
  می‌کنند:
  1. **آدرسِ محلیِ خودِ سوکت** (جدید): هسته، آدرسِ مبدأِ سوکت را از مسیری برمی‌گزیند که در زمانِ
     اتصال برایش انتخاب کرده — پس مبدأی که داخلِ پیشوندهای یک اینترفیسِ تونل است، **به‌ساختِ خودِ
     تونل‌شده** است؛ حتی زیرِ مسیریابیِ سیاستی (fwmark / جدول‌های غیرِ main) که پرس‌وجویِ سادهٔ
     `ip route get` بازتولیدش نمی‌کند. توپولوژیِ اینترفیس‌ها یک بار در هر ۱۰ ثانیه از `ip -o addr`
     خوانده می‌شود (نامِ دلخواه + sysfs tun_flags از v0.9.56 بر جای خود).
  2. پرس‌وجویِ مسیرِ مقصد — حالا فقط برای سوکت‌هایی که (۱) نتوانست جای‌گذاری‌شان کند (سقف از ۶۴ به
     ۹۶ خورد ولی تقاضا کسری از آن است).
  3. **دستگاهِ مسیرِ پیش‌فرض** (`ip route get 1.1.1.1` و دوقلوی v6 — از قواعدِ policy-routing
     می‌گذرد) به‌عنوانِ واپسین پشتیبان: سوکتی که جای‌گذاری نشد روی ماشینی که مسیرِ پیش‌فردش خودِ تونل
     است، TUN خوانده می‌شود نه BYPASS.
- سیگنالِ «تونل در بازی» هم تقویت شد: پرچمِ محیط + توپولوژی + هر مسیرِ تونلی — سوکتِ روی
  اینترفیسِ فیزیکی روی ماشینی که تونل دارد، BYPASS خوانده می‌شود حتی اگر پرچمِ کهنهٔ محیط هنوز
  به‌روز نشده باشد (باید DIRECT می‌خواند).

### فیک-آی‌پی: «brave وصله به یه ایپی که یه اپ دیگه داده»

- مقاصدِ بازهٔ 198.18.0.0/15 (استخرِ fake-IP سینگ‌باکس/مایهومو/کلش) تا وقتی تونلی در بازی است
  به‌ساختِ TUN خوانده می‌شوند — هرچه جدولِ مسیر برای این بازهٔ سینتتیک جواب بدهد. ردیف پرچمِ
  `fake_ip` می‌گیرد و جزئیات، سازوکار را نام می‌برد («مقصدِ فیک-آی‌پی — ساختهٔ DNS تونل») به جایِ
  وانمودکردن که خودِ اپ آن آدرس را انتخاب کرده است. بدونِ تونل، همان رأیتِ مسیر می‌ماند — هرگز
  حدس.

### گرافِ تأمین‌کنندگان: «چه اپی چه می‌دهد و چه اپ‌هایی وصل شده‌اند»

- `TrafficSnapshot.providers` (جدید): یک مدخل به‌ازایِ هر اپِ محلی که ترافیکِ اپ‌های دیگر را
  می‌کشد — مالکِ شنوندهٔ رله + نگه‌دارندهٔ fd تونل + مالکِ پورتِ پروکسیِ سیستم، **با هر نامی**
  (هیچ‌چیز به throne قفل نیست؛ v0.9.56 زنده است). هر مدخل: نوع (TUN / SOCKS5 / HTTP /
  HTTP+SOCKS / UNKNOWN)، ورودی که مشتری‌ها به آن وصل می‌شوند (اینترفیسِ تونل + endpointهای
  شنونده — «tun0 · 127.0.0.1:2080»)، اپ‌های سوارش (مشتری‌های پراکسی + سوارکنندگانِ تونل، زنجیره‌ها
  هم) و خروجیِ بالادستش. پرکارترین تأمین‌کننده اول می‌نشیند.
- UI: صفحهٔ Traffic در GUI ردیفِ «VPN / PROXY PROVIDERS» را بالای جدول می‌کشد و در TUI همان
  خلاصه در سرِ جزیرهٔ Info؛ هر دو در حالتِ حریمِ خصوصی پنهان می‌شوند. جزئیاتِ ردیفِ فیک-آی‌پی هم
  در دیالوگ/جزیره آمد.

### کشِ پروکسیِ سیستم

- `system_proxy_endpoint` حالا ۱۰ ثانیه کش می‌شود — v0.9.56 آن را هر رفرشِ Traffic صدا می‌زد و
  هر ثانیه دستهٔ gsettings می‌زد.

### پیمایشِ قواعد

- `prefix`ها (ساخت/ویرایش/جستجو) دست‌نخورده ماند — طبقِ گزارش: «خوب شده نیازی به تغیر نداره».
- تست‌ها: ۵ تستِ جدید در هسته (توپولوژی از خطوطِ واقعیِ `ip -o addr`؛ سناریوی دقیقِ گزارشِ میدانی —
  TUN بدونِ هیچ پرس‌وجوی مسیر؛ فیک-آی‌پی با و بی‌تونل؛ پشتیبانِ مسیرِ پیش‌فرض؛ گرافِ
  تأمین‌کنندگان) + یک تستِ رندرِ TUI برای بلوکِ تأمین‌کنندگان و ردیفِ فیک-آی‌پی؛ ۱۱ فراخوانِ
  آزمون به امضایِ جدید (`.rows` + توپولوژی) مهاجرت کردند.

## 0.9.56 (شش اصلاحِ میدانی) — جوهرِ روشنِ کنترل‌های نرمال در light؛ داکِ کنترلِ پنجره در setup؛ تشخیصِ پروکسیِ سیستم و TUNِ قانون‌مند؛ جزیرهٔ ساختاریافتهٔ پیشوندها؛ جابه‌جاییِ دکمهٔ رفرش؛ و سنجشِ مصرفِ گام‌به‌گام

گزارش میدانیِ v0.9.56: «خیلی خب پس بر میگردیم به باگ فیکس ها و پالیش بیشتر همین اپ الانمون.
اولین فیکس که باید انجام بشه سبک کنترل نرمال رنگ دکمه هاش توی light مود تیره تره این باید درست بشه.
یه چیزی هم که کمه توی صفحه ی setup دکمه های کنترل ان — الان نمیشه پنجره رو مکسیمایز کرد یا مینیمایز
کرد توی setup یا بست پنجره رو. چیزی که باید بعدش درست کنی و پالیش کنی باگ پیدا کردن توی بخش trafick
عه — فکر کنم نمیتونه دقیق بفهمه سیستم از پروکسی استفاده میکنه یا نه مخصوصا نمیتونه تشخصیص بده tun
فعاله برای اینترنت یا نه. بخش prefix search هم به prefixes تغیر اسم بده و … یکمم ساخت پریفیکس رو بهتر
کن — به جای یه باکس که توش تایپ کنی ip رو بیا یه بخش کامل درست کنه که جدا جدا بپرسه چی باشه برای ساخت
هر پریفیکس … برای پورت و ادرس هم همینطوره اگه فقط پورت داده شد باید تمام پورسس هایی که پورتشون با اون
یکیه هم نشون بده … برای ایکون هم بین ۸ تا ایکون از قبل انتخواب شده میشه انتخواب کرد ایکون هام از فونت
بگیر که نیاز به تولید عکس نباشه. بعد اینکه پریفیکس ساخته شد به جای دکمه ی بستن که الان هست یدونه
دکمه ی مداد بزاری با زدن اون دکمه ی مداد میشه پریفیکس رو ادیت کرد و دکمه ی خذف اون پریفیکس هم توی این
صفحه ی جدید باید بزاری. یه تغیر کوچیک دیگه هم هست — وقتی auto refresh خاموشه دکمه ی refrsh رو نشون میده
که خوبه ولی میاد جاشو وسط دوتا دکمه ی auto refrsh off و mesure usage میزاره که این بده به جاش باید
بیاد سمت چپ auto refresh؛ به نظرم به جای auto refresh off یا on هم بیا خود دکمه رو رنگشو عوض کن.
منطق mesure usage هم انگار درست نیست بعد اپدیت درست انجام نمیشه» — شش کار.

### جوهرِ روشنِ کنترل‌های نرمال در light

- ریشهٔ برنامه حالا صفتِ canonical ‏`data-appearance` را هم حمل می‌کند (در کنارِ `data-material`)؛
  در نمایِ light، سه فلوrette ✿ خانوادهٔ نرمالِ کنترل‌ِ پنجره جوهرِ روشن‌تری می‌گیرند —
  ترکیب ۴۵٪ توکنِ معناییِ تم با پالتِ ثابتِ زندهٔ traffic (قرمز/سبز/زرد). ریشهٔ مشکل: resolverِ
  تم، توکن‌های ok/warn/error را برای کنتراستِ متنی ۴.5:1 روی سطوحِ روشن تیره می‌کند و سه گلِ
  کنترل روی جزیرهٔ روشن سنگین و تیره خوانده می‌شدند (گزارش: «رنگ دکمه هاش توی light مود تیره
  تره»). خانواده‌های classic و traffic دست نمی‌خورند؛ نمایِ dark همان جوهرِ توکنِ همیشگی.

### داکِ کنترلِ پنجره در setup

- صفحهٔ setup همان داکِ کنترلِ پنجرهٔ پوستهٔ محصول را میزبانی می‌کند — بیشینه/کمینه/بستن روی
  جزیرهٔ نیازمندی‌ها با همان خانوادهٔ کنترلِ ذخیره‌شده و همان متریال، لنگرشده به گوشهٔ جزیره
  (`.requirements-screen .island { position: relative }` + پدینگِ heading برای پاک‌شدن از داک) و
  مثلِ همیشه دوبرابرِ دستگیرهٔ درگ (گزارش: «الان نمیشه پنجره رو مکسیمایز کرد یا مینیمایز کرد توی
  setup یا بست پنجره رو»).

### تشخیصِ پروکسیِ سیستم و TUNِ قانون‌مند

- طبقه‌بندِ Traffic حالا پروکسیِ سطحِ سیستم‌عامل را هم می‌شناسد: endpointِ پروکسیِ GNOME/KDE/
  متغیرهای نشست (`system_proxy_endpoint`) هم به‌عنوانِ endpointِ طبقه‌بندی می‌آید — ردیف‌های
  برنامه‌ها به آن PROXY خوانده می‌شوند هرچه نامِ موتورِ محلی یا پورتش بی‌قرار باشد، و شنوندهٔ
  روی پورتِ سیستم بدونِ هیچ اثرِ نام/پورت، relay است (گزارش: «نمیتونه دقیق بفهمه سیستم از
  پروکسی استفاده میکنه یا نه»).
- رابطِ تونل دو سیگنالِ تازه گرفت: زیررشتهٔ نام (mytun0، vpn0، gretap…) و بررسیِ authoritATIVE ‏
  sysfs — هر دستگاهِ TUN/TAP هسته‌ای با هر نامی `/sys/class/net/<نام>/tun_flags` دارد. و محیط:
  اسکنِ `ip route show table all` — تونل‌های fwmark/ip-rule که مسیرِ defaultشان در جدولِ غیرِ main
  نشسته و `ip route get` هرگز به آن نگاه نمی‌کرد، حالا «routing traffic» خوانده می‌شوند (گزارش:
  «مخصوصا نمیتونه تشخصیص بده tun فعاله برای اینترنت یا نه»).

### جزیرهٔ ساختاریافتهٔ پیشوندها

- «جست‌وجوی پیشوند» شد «پیشوندها»؛ باکسِ تایپ و متنِ «پیشوندهای ذخیره‌شده» حذف شدند و روی
  به‌رویِ عنوان، دکمهٔ «ساخت پیشوند» نشست. پنجرهٔ ساخت، پنج تکه را جدا جدا می‌پرسد: نام، آدرس،
  پورت، نوع (all/socks/http/https) و نماد — هشت گلیفِ فونتیِ ازپیش‌گزیده (✿ ● ♞ ⚓ ☂ ✈ ❄ ★،
  بدونِ هیچ تولیدِ تصویر) که کنارِ نامِ چیپ می‌نشیند. منطقِ جستجو در مدل مشترک
  (`TrafficPrefix::matches_connection`): نوعِ all در همهٔ پروسس‌ها دنبالِ پورت و آدرس می‌گردد؛
  socks/http/https سوارِ ردیف‌های همان خانوادهٔ پروکسی می‌شوند؛ آدرسِ خالی wildcard است و پورتِ
  خالی wildcard — «اگه فقط پورت داده شد باید تمام پروسس هایی که پورتشون با اون یکیه هم نشون بده»
  (پورتِ هر دو سویِ سوکت — پایِ مصرف‌کننده و پایِ شنونده). مدادِ ویرایش جایِ ضربدر را گرفت و
  حذفِ پیشوند داخلِ همان پنجرهٔ جدید نشست؛ فایلِ traffic_prefixes.json ساختاریافته شد و
  فهرستِ رشته‌ایِ قدیمی به‌طورِ شفاف مهاجرت می‌کند (host:port می‌شکافد، رقمی تنها پورت است،
  نامِ پروسس همان تطابقِ همیشگیِ خود را دارد).

### جفت‌شدنِ رفرش با toggle و رنگِ حالت

- دکمهٔ رفرشِ دستی، وقتی نمونه‌گیریِ خودکار خاموش است، به چپِ toggle می‌نشیند (نه وسطِ دو
  دکمه) و toggle برچسبِ ثابتِ «رفرش خودکار» را حمل می‌کند و حالتش را با رنگش می‌گوید — روشن=
  سبزِ روشن، خاموش=muted — با tooltipِ on/off روی hover (گزارش: «به جای auto refresh off یا on
  بیا خود دکمه رو رنگشو عوض کن»).

### سنجشِ مصرفِ گام‌به‌گام

- نشستِ سنجش، تفاضلِ ثابتِ baseline را کنار گذاشت و به انباشتِ گام‌به‌گامِ نمونه‌ها آمد
  (`usage_increments` + `usage_session_accumulate`): نمونه‌بردارِ خودِ previous را نگه می‌دارد و
  هر تیک فقط رشدِ از همان تیکِ قبل را می‌شمارَد — پروسسی که سوکت‌هایش را عوض کند (شمارنده از
  جدولِ سوکت‌ها می‌رود) دیگر تا ابد صفر نمی‌ماند و از لحظهٔ رشدِ سوکتِ تازه به حساب می‌آید؛
  GUI و TUI هردو همین پا را می‌روند. و سقفِ ۶۰۰ خطیِ پارسِ `ss` برداشته شد — روی سیستمِ
  پرمخاطبِ پروکسی، جدولِ سوکت‌ها هزاران خط است و پنجرهٔ متغیرِ ۶۰۰ خطی، مقایسهٔ دو مجموعهٔ
  سوکتِ متفاوت را می‌داد (گزارش: «منطق mesure usage هم انگار درست نیست بعد اپدیت درست
  انجام نمیشه»). تیک‌های حذف‌شده همچنان پذیرفته‌اند (سوکتِ بسته‌شده، بایت‌های بینِ دو نمونه را
  با خود می‌برد — محدودیتِ ذاتیِ روشِ جدولِ سوکت).

## 0.9.55 (تراکمِ خانواده‌ها + ریتمِ جزیره‌ها + پریستِ متریال + رنگِ علائمِ کلاسیک) — حباب‌ها و چشمک‌ها/شهاب‌ها حدود ۱۰٪ پرتعداد‌تر شدند (سقفِ جمعیت ۱۸→۲۰ و کَدَنسِ تولد ~۱۰٪ تنگ‌تر، فقط برای این دو خانواده؛ گلبرگ دست‌نخورده)؛ ریتمِ کنترل‌ها در هر جزیرهٔ تنظیمات یکی شد — اول دراپ‌داون‌ها، بعد اسلایدرها، بعد دکمه‌ها/سوییچ‌ها — و دراپ‌داونِ «انیمیشنِ آبشار» بالای سوییچ‌های جزیرهٔ انیمیشن نشست؛ دراپ‌داونِ «تراکمِ UI» و اسلایدرِ «مقیاسِ رابط» به جزیرهٔ «فونت و زبان» رفتند و جایِ جزیرهٔ انیمیشن با فونت و زبان عوض شد (موضوع و سطح → انیمیشن → فونت و زبان)؛ انتخابِ متریال حالا یک «قابلیتِ جدی» است — پریست‌نویسِ سه‌گانه: پیش‌فرض → گلبرگ + نرمال، آئرو → حباب + کلاسیک، آکوا → چشمک + ترافیک‌لایت (در تنظیمات و صفحهٔ setup، یک‌بار در لحظهٔ انتخاب؛ بعدش دو ردیفِ همراه آزاد و قابلِ تنظیمِ مجددند)؛ و سه علامتِ ×/–/□ خانوادهٔ کلاسیک در هر سه متریال رنگِ معنایی‌شان را گرفتند (قرمز/سبز/زرد — قبلاً فقط در آکوا)

گزارش میدانیِ v0.9.55: «یکم فقط به نظرم تراکم و تعداد bubble هارو زیاد کنی و یکم
تعداد چشمک ها و شهاب سنگ هارو بیشتر کنی بهتر میشه الان چون تعدادشون کمه دیده
نمیشن خیلی / هواست باشه خیلی تعداد زیاد نکنی که شلوغ بشه در حد ۱۰ درصد اینا
بیشتر بشه تعدادشون کافیه شایدم کمتر / توی تنظیمات به ترتیب اینطوری باید باشه
توی هر جزیریه dropdown slider button / دراپ دون تراکم ui و مقیاس رابط رو ببر
توی جزیریه ی فونت و زبان / جای جزیره ی انیمیشن رو با فونت و زبون عوض کن /
یه قابلیت جدی به سبک متریال اضافه کن — وقتی متریال پیش‌فرض بود انیمیشن گلبرگ و
کنترل نرمال؛ آئرو → حباب و کلاسیک؛ آکوا → چشمک و ترافیک‌لایت / وقتی متریال
اکوا و کنترل کلاسیکه علامت‌ها رنگی‌ان ولی توی آئرو و پیش‌فرض اینطوری نیست —
بیا اون دوتارو هم رنگی کن» — شش کار.

### تراکمِ خانواده‌های حباب و چشمک — حدودِ ۱۰٪، نه بیشتر

- `WaterfallKind::population_factor()` در petals.rs: عاملِ خانواده در سقفِ
  جمعیت و در کَدَنسِ تولد هردو اعمال می‌شود — گلبرگ ۱٫۰ (بیت‌به‌بایتِ
  سابق)، حباب و چشمک ۱٫۱۰: سقفِ جزیره در نرمال ۱۸→۲۰ و در کاهش‌یافته
  ۶→۷، و هر بازکشیده‌شدنِ فاصلهٔ تولد بر ۱٫۱۰ تقسیم می‌شود (تنگ‌تر).
  نکتهٔ مهندسی: شمارِ روی‌صفحه‌ی یک خانواده «نرخ × عمر» است نه سقف‌محور؛
  عمرِ ستارهٔ چشمک فقط ~۱٫۴–۲٫۵ ثانیه است، پس تنگ‌ترشدنِ کَدَنس همان
  چیزی است که واقعاً چشمک‌ها و شهاب‌های بیشتر («هر از گاهی» ~۲۲٪ از
  تولدها) را می‌سازد — و برای حباب‌های بلندعمر (۸٫۵–۱۵ ثانیه) سقفِ
  بالاتر همان اطمینانِ «هرگز شلوغ نمی‌شود» را نگه می‌دارد. تستِ
  the_bubble_and_blink_families_fly_about_ten_percent_denser هر دو
  را می‌سنجد: بیشتر از گلبرگِ هم‌بذر، هرگز بیش از یک‌چهارم.

### ریتمِ واحدِ جزیره‌ها — dropdown → slider → button

- جزیرهٔ «موضوع و سطح»: حالا فقط چهار دراپ‌داون (موضوع / حالت / سبک
  متریال / سبک کنترل) — ردیفِ تراکم و اسلایدرِ مقیاس رفتند.
- جزیرهٔ «انیمیشن‌ها»: دراپ‌داونِ شدت و دراپ‌داونِ انیمیشنِ آبشار در
  سرِ جزیره، بعد سه سوییچ (کاهش‌حرکت / آبشارِ سایدبار / آبشارِ محتوا) —
  دراپ‌داونِ خانواده از انتهای جزیره به بالای سوییچ‌ها آمد.
- جزیرهٔ «فونت و زبان» (عنوانِ انگلیسیِ Typography → «Font & language»
  تا با «فونت و زبان»ِ فارسی یک‌معنا شود): زبان و تراکمِ UI (دراپ‌داون‌ها)
  و بعد سه اسلایدر — اندازهٔ فونت، ارتفاعِ خط، مقیاسِ رابط.
- ترتیبِ جزیره‌ها: موضوع و سطح → انیمیشن → فونت و زبان (جابه‌جاییِ
  خواسته‌شده). ردیفِ جست‌وجوی تنظیمات با همان data-setting-id کار می‌کند.

### پریستِ متریال — سه‌گانه‌ی هم‌نگش

- `Settings::apply_material_preset()` در مدل: انتخابِ متریال سه فیلد را
  با هم می‌نویسد — پیش‌فرض: گلبرگ + نرمال / آئرو: حباب + کلاسیک / آکوا:
  چشمک + ترافیک‌لایت — هم در دراپ‌داونِ تنظیمات و هم در دراپ‌داونِ
  ستاپ (همان نویسندهٔ live_preference). یک‌بار در لحظهٔ انتخاب می‌نویسد
  (مثل نویسندهٔ پریستِ نردبانِ شدت) و بعدش دو ردیفِ همراه آزادند؛
  validate() هرگز سه‌گانه را به‌زور برنمی‌گرداند تا واگراییِ عمدی تا
  انتخابِ بعدیِ متریال بماند. تستِ
  v0955_material_preset_restyles_the_waterfall_and_the_controls.

### رنگِ علائمِ کلاسیک — در هر سه متریال

- قانونِ رنگِ v0.9.54 (فقط `[data-material="aqua"]`) بی‌دامنه شد:
  `.window-controls-row.style-classic .window-control.close/.maximise/
  .minimise` در انتهای main.css، بعد از بلوک‌های کلاسیکِ هر سه متریال —
  قرمزِ error / سبزِ ok / زردِ warn برای × / مربعِ CSS (که با currentColor
  سبز می‌شود) / –؛ در آئرو و پیش‌فرض هم که قبلاً جوهریِ خنثی بودند.
  حالت‌های hover هر متریال با همان قواعدِ اختصاصیِ قبلی‌شان می‌مانند.

## 0.9.54 (دراپ‌داونِ انیمیشنِ آبشار + شفافیتِ ثابتِ ۵۰٪) — آبشار حالا سه خانوادهٔ انیمیشن دارد که دراپ‌داونِ «انیمیشنِ آبشار» در جزیرهٔ انیمیشن‌های تنظیمات یکی را برای هردو سطحِ آبشار برمی‌گزیند: «گلبرگ» همانِ گل‌بارانِ تاریخی است؛ «حباب» از لبهٔ پایین صفحه جدا می‌شود و شیشه‌ای و براق تا بالای صفحه بالا می‌رود؛ «چشمک» ستاره‌هایی است که در جایِ تصادفیِ صفحه روشن و خاموش می‌شوند و هر از گاهی یک شهابِ مورب زیرِ یک ثانیه‌ای می‌گذرد — هر سه خانواده همان قراردادِ وِی‌پوینتیِ پخته‌شده را می‌پروازند (کی‌فریمِ `petal-fall`/`petal-spin` روی کامپوزیتور، صفر نوشتنِ فریمی) و فقط پارامترهای تولد و کلاسِ رندر فرق دارند؛ اسلایدرِ شفافیت از تنظیمات پاک شد و به‌جایش آئرو و آکوا هردو با ۵۰ درصدِ ثابت رندر می‌شوند

گزارش میدانیِ v0.9.54: «برای انیمیشن های waterfall هم یه dropdown بزار که
بشه بین انیمیشن های مختلف انتخاب کرد — یکی flower که همون انیمیشنی که الان
داره؛ یکی bubble باشه که حباب از پایین صفحه رو به بالا میاد؛ یکی هم blink
باشه که random عین ستاره و شهاب سنگ روشن و خاموش بشه یه سری چیزا جاهای
مختلف صفحه به صورت random / بعد اینا یه کاری کن اون اسلاید شفافیت توی
تنظیمات رو پاکش کن به جاش برای aqua و aero جفتشون ۵۰ درصد اعمال کن
شفافیتشو به نظرم بهتر میشه» — دو کار.

### دراپ‌داونِ انیمیشنِ آبشار — سه خانواده، یک پرواز

- تنظیمِ تازهٔ `waterfall_animation` («flower» / «bubble» / «blink»،
  پیش‌فرضِ گلبرگ، مجازفهرست در `validate`) یک انتخاب برای هردو سطحِ آبشار
  است — سایدبار و محتوا و صفحهٔ setup یکی‌اند؛ `PetalControl` فیلدِ `kind`
  گرفت و `set_kind` با عوض‌شدنِ خانواده جمعیتِ در حالِ پرواز را پاک می‌کند
  (حبابِ نیمه‌بالا گلبرگِ در حالِ افت نیست)، پوستهٔ رندر هم با آینهٔ
  `rendered_kind` حتی موقعِ توقفْ تغییر را می‌گیرد.
- `WaterfallKind` + `spawn_waterfall` (موزع) + `spawn_bubble` + `spawn_blink`
  در petals.rs: حباب درست زیرِ لبهٔ پایین متولد می‌شود (نوارِ نامرئیِ
  آینه‌شده)، مسیرِ بزیه‌ایِ خودش را با تابِ آرامِ جانبی بالا می‌رود و بالای
  لبهٔ بالا خارج می‌شود؛ چشمک نقطه‌ای تصادفی را برای عمرِ کوتاه (~۱٫۴–۲٫۵
  ثانیه در نرمال، ششمِ عمرِ گلبرگ) نگه می‌دارد و همان قوسِ شفافیتِ گلبرگ
  خودش «روشن/خاموش» می‌شود؛ ~۲۲٪ از تولدها شهاب می‌شوند — رگه‌ای مورب و
  زیرثانیه‌ای در نیمهٔ بالایی که چرخشِ ثابتِ پخته‌شده‌اش دُمِ گرادیانی CSS
  را دقیقاً روبه‌رویِ جهتِ حرکت می‌نشاند (سرِ روشن جلو، دُمِ دودی عقب).
- رندر: spanها حالا `kind` + `meteor` حمل می‌کنند و اجزایِ `PetalBody`
  خانواده را نقاشی می‌کنند — گلبرگ همان گلیفِ تاریخیِ ✿ (بایت‌به‌بایت)،
  حبابِ شیشه‌ای (گرادیانِ شعاعیِ سفیدِ براق + رینگِ رنگِ پالت)، ستارهٔ
  نقطه‌ای با هاله، و رگهٔ شهاب؛ کلاسِ بیرونی همان `.sidebar-petal` تاریخی
  است و هیچ کی‌فریمِ خانواده‌ای جدیدی وجود ندارد — فقط بدنه‌ها در main.css
  آراسته شدند (`petal-bubble` / `petal-star` / `petal-meteor`).
- تست: v0954_waterfall_animation_families_and_the_fixed_half_material_transparency
  + سه تستِ درون‌فایلی در petals.rs (تولدِ حباب، ستاره/شهابِ چشمک،
  تعویضِ خانواده).

### شفافیتِ ثابتِ ۵۰٪

- اسلایدرِ Transparency (v0.9.49) کامل بازنشسته شد: فیلد از Settings رفت،
  ردیف و disabled-note و `range-disabled-note` از صفحه و CSS رفتند، برچسب‌ها
  (EN/FA) و ردیفِ جست‌وجو رفتند؛ فایلِ ذخیرهٔ v0.9.53 با کلیدِ مرده بی‌درد
  لود می‌شود و `validate` آن را پاک می‌کند.
- به‌جایش `MATERIAL_TRANSPARENCY_PERCENT = 50` در theme/material.rs — هردو
  پوسته (اصلی و setup) آئرو و آکوا را با همان ۵۰ درصدِ ثابت resolve
  می‌کنند؛ رزولور پارامترش را برای تست‌های موتور نگه داشت.

# Changelog

## 0.9.53 (لایب‌های تویِ اپ + پروازِ CSS + سه فیکسِ داک) — سه لایبِ گمشدهٔ v0.9.42 (libxdo/libssl/libcrypto) حالا داخلِ AppImage سوار می‌شوند تا دوستِ mint X11 بدون بستهٔ اضافه اجرایش کند؛ فیزیکِ آبشار حذف شد و پروازِ گلبرگ‌ها به کی‌فریم‌های CSS (کامپوزیتور، بدون هیچ نوشتنِ درون‌خطیِ فریمی — رفعِ لگِ ۵-۱۰ فریمی) رفت؛ دایرهٔ ژله‌ایِ normal در aqua بزرگ‌تر و وسط‌چین شد، علامتِ مکسیمایزِ classic به مربعِ CSS (وسط‌چینِ مستقل از فونت و یک پله کوچک‌تر) رسید و سه علامتِ classic در aquا رنگ گرفتند

گزارش میدانیِ v0.9.53: «./SakuraNetScope-0.9.42…AppImage --appimage-extract و ldd | grep
not found میگه libxdo.so.4 و libssl.so.4 و libcrypto.so.4 — اینارو هم باید به برنامه
اضافه کنیم دوستم که روی mint x11 عه نمیتونه استفاده کنه / دومین چیز انیمیشن
آبشاریه که الان هست خیلی لگیه انگار ۵ اف پی اس ۱۰ اف پی اسه کلا انیمیشن —
انیمیشن رو درست کردی فیزیک رو ازش پاک کن هم تو تنظیمات هم تو کد به درد
نمیخوره فیزیک الکی سنگین میکنه / دکمه‌های کنترل وقتی متریال aqua عه خوب نیست —
وقتی دکمه‌ها نرماله انگار توی یه دایره‌ی شیشه‌ای رفتن که این درسته ولی دکمه‌ها
یکم به سمت چپن که طرحشون درست در نمیاد انگار اون دایره یکم کوچیه براشون یکم
بزرگ‌تر کن جاشونو هم تنظیم کن که قشنگ وسط چین بشن / دومین مشکل کلاسیکه — علامتِ
مکسیمایز درست وسط دکمش نیست یکم بالاتره اندازه‌ش هم یکم باید کوچیک‌تر بشه /
توی aqua هم هر سه تا دکمه علامتشون رنگ نمیگیره» — پنج کار.

### لایب‌های گمشده — سواریِ libxdo و libssl و libcrypto داخلِ AppImage

- گزارشِ ldd رویِ squashfs بیرون‌کشیده در mint: سه برگِ گمشدهٔ `libxdo.so.4` و
  `libssl.so.4` و `libcrypto.so.4`. libssl/libcrypto از tungstenite (حملِ
  websocket خودِ dioxus desktop از native-tls) واردِ باینریِ GUI می‌شود و
  SONAME ای که ماشینِ ساخت می‌سازد (آنجا .so.4، این‌جا .so.3) باید با اپ
  سفر کند وگرنه ماشینِ دوستِ mint دقیقاً مثلِ پروندهٔ libxdo موقعِ اجرا می‌میرد.
- لیستِ مجازِ بسته‌بندی (`BUNDLE_LIB_PATTERNS`) رشد کرد: libxdo + libssl +
  libcrypto + libz، و کپی‌کردن حالا «یک عمق بازگشتی» هم قدم می‌زند — لایب‌های
  خودِ بسته‌های سوارشده که در لیستِ مجازند (libcrypto ← libz) هم سوار می‌شوند
  تا بسته در سطحِ برگِ خودش کامل باشد. ldd حالا در مسیرِ /usr/lib باینری‌ها و
  بعد بسته‌ها را می‌پیماید و هر برگِ مجاز را با `cp -L` یک‌بار در AppDir/usr/lib
  می‌گذارد؛ AppRun همان پوشه را جلوی LD_LIBRARY_PATH می‌گذارد. لایب‌های
  سنگینِ پلتفرم (gtk/webkit) همچنان از سیستمِ مقصد می‌آیند.

### باگِ لگِ آبشار — فیزیک پاک شد، پرواز CSS شد

- ریشه: هر تیکِ ~۳۳ms یک دستهٔ websocket از نوشتن‌های style درون‌خطیِ ~۴۷ گلبرگ
  می‌فرستاد و v0.9.51 فقط نصفش کرده بود (۱۵Hz). حالا خودِ پرواز رفت روی
  کامپوزیتور: کلِ مسیرِ هر گلبرگ (که از v0.9.41 در لحظهٔ تولد کامل و تغییرناپذیر
  ساخته می‌شد) یک‌بار در یازده وِی‌پوینت (هر ۱۰٪ پرواز: مکان/چرخش/مقیاس/شفافیت
  از همان محاسباتِ قبلیِ `sample`) به متغیرهای CSS تبدیل می‌شود
  (`petal_css`) و دو کی‌فریمِ مشترکِ `petal-fall` و `petal-spin` بین‌شان
  میان‌یابی می‌کنند. صفر نوشتنِ فریمی، صفر جریانِ IPC فریمی — و
  نیم‌ریتمِ v0.9.51 و کلِ فیزیکِ v0.9.46 با آن رفتند.
- فیزیک حذفِ کامل: `PetalSwing` (فنرِ میرا per-گلبرگ)، پولِ `outer_position`
  پنجره هر تیک، `petal_physics` در Settings/دراپ‌داون‌ها/جست‌وجو/i18n — همه
  رفتند. فایلِ ذخیره‌شدهٔ v0.9.52 با کلیدِ مرده بی‌درد لود می‌شود و `validate`
  کلید را پاک می‌کند تا اولین سیو خودش را درمان کند.
- لوپِ Rust حالا فقط زمان‌بند است: حالا آسمان خالی ~۱۲۰ms می‌خوابد و وقتی گلبرگی در پرواز است هر ~۱۶ms بیدار می‌شود (اسپاون، جریمِ انقضا، پایشِ کنترل/پنجره) و لیستِ spanها را «فقط وقتیِ جمعیت عوض شود» بازمی‌نویسد (تولد، جریم، پاک‌سازیِ off-screen ۶۰۰ms، بازگشت) — چند نوشتنِ دام در ثانیه، نه در فریم، و هیچ جریانِ IPC فریمی باقی نمانده.
- پمپِ رندر: ویندوی desktop فقط وقتی رنگ می‌زند که حلقهٔ tao بیدار باشد و صفحه دلیلِ «به‌روزرسانی رندر» بخواهد — اندازه‌گیریِ همین‌جا نشان داد بدونِ پمپ، پروازِ آمادهٔ کامپوزیتور در ویندوی بی‌کار با ~۴Hz رنگ می‌شد. دو مکانیزم اضافه شد: درخواستِ redraw پنجره در هر تیکِ ~۱۶ms (بدون IPC و بدون نوشتنِ دام — dioxus آن را نادیده می‌گیرد اما حلقه را بیدار نگه می‌دارد) و «پمپِ CSS»: یک نقطهٔ ۱px نامرئی رویِ flock با انیمیشنِ بی‌نهایتِ ۱۶ms که ساعتِ رندرِ WebKit را واجدِ تیک‌زدنِ هر فریم می‌کند، فقط وقتی گلبرگی در پرواز است. با حرکتِ موس/ورودی (تعاملِ واقعیِ کاربر) نرخِ کامل اندازه‌گیری شد؛ رویِ میزِ واقعیِ با کامپوزیتور، مسیرِ کامپوزیتور WebKit خودش نرخِ نمایش را می‌راند.
- گلبرگِ نیمه‌پروازِ بازمنتشرشده با `--age` منفی (دیلِ منفیِ انیمیشن) دقیقاً همان‌جا که ایستاد از سر می‌گیرد، و پاوزِ سطح (پنجرهٔ مخفی/جزیرهٔ خارج از صفحه) ساعتِ CSS را هم با `--petal-play-state` فریز می‌کند.

### سه فیکسِ داکِ کنترل

- **aqua × normal**: دایرهٔ ژله‌ای از ۲۱px به ۲۴px بزرگ شد (جوهریِ ✿ ~۱۳px در
  ۲۱px لبِ لبه بود — «دایره یکم کوچیه براشون») و علامت یک نیم‌پیکسل جفتِ
  چپ‌گراییِ اپتیکیِ گزارششده به راست آمد. default و aero دست‌نخورده.
- **classic × maximise**: علامتِ متنیِ U+25A1 بازنشسته شد — جای‌گیریِ اپتیکی‌اش
  با فونتِ fallback می‌چرخد (DejaVu پایین می‌کشد، فونت‌های baseline-to-cap
  بالا — همان «یه‌کم بالاتره» که دیده شد). حالا مربع را خودِ CSS می‌کشد
  (`.glyph-mark-square::after` با بُردِ ۱.5px روی اسپنِ وسط‌چینِ علامت):
  وسط‌چینِ هندسی در هر فونتی، و یک پله کوچک‌تر (~۸.6px در مقیاسِ ۱۱px).
- **aqua × classic**: سه علامت رنگ گرفتند — close با `--error`، maximise با
  `--ok`، minimise با `--warn` (مثلِ جوهریِ ✿ خانوادهٔ normal)، به‌جایِ جوهرِ
  خنثای `--text` رویِ ژله.
- تست قراردادیِ تازه: v0953_bundled_tls_css_flight_bigger_gel_circles_and_the_classic_square؛
  v0940/v0941/v0943/v0945/v0946/v0949/v0951 همگام با واقعیتِ تازه بازنویسی شدند
  (فلشِ نیم‌ریتم رفت، کی‌فریم‌ها و `--age` و `petal-flock` قفل شدند).

# Changelog

## 0.9.52 (موجودیتِ ساختِ خود-پیرایش) — باگِ ۵۰ گیگیِ SakuraDevInv ریشه‌یابی و رفع شد: ورودیِ ساخت حالا «درگاهِ نسل» دارد (نسلِ نسخه/ابزار/قفل را ضبط می‌کند و نسل‌های یتیم را جراحی می‌کند)، پوشهٔ staging دیگر در /tmp نشت نمی‌کند، پیش‌پروازِ دیسک و گزارشِ بودجهٔ موجودیت آمد

گزارش میدانیِ v0.9.52: «build.sh الان فایل های کامپایل رو میریزه توی
یه مسیری به اسم sakuradevinv که درسته ولی نمیدونم چه اتفاقای میوفته
انگار هر بار که کامپایل میکنی فایل هارو کپی میکنه برای ساخت اپ لایبری
ها یا کریت هاشو برای همین یهو بعد ۱۰ بار کامپایل میبینی ۵۰ گیگ جا
گرفته این مشکل رو درست کن» — یک کار، ریشه‌ای.

### ریشه‌یابیِ واقعی — اندازه‌گیری رویِ workspace آزمایشی

- **قانونِ رشد پیدا شد**: با cargo 1.100 رویِ یک workspace آزمایشی
  اندازه‌گیری شد — بازسازیِ «همان نسخه + همان قفل» هنرش را درجا
  جایگزین می‌کند (رشدِ ≈۰)؛ اما هر «بامپِ نسخه» و هر رانشِ Cargo.lock
  نسلِ قبلیِ هنرش را یتیم می‌کند: هش‌های تازه می‌آیند، فایل‌های قدیمی
  هرگز بیرون نمی‌روند و cargo هیچ چیز را جمع نمی‌کند. ده نسخهٔ
  تحویلی یعنی ده نسلِ روی‌هم‌ریخته — همینِ «هر بار فایل‌ها را کپی
  می‌کند» که در گزارشِ میدانی دیده شد.
- **نشتیِ دوم**: stagingِ AppImage با `mktemp -d` در /tmp ساخته می‌شد و
  هرگز پاک نمی‌شد — هر build یک AppDirِ کامل (سه باینری + لایب‌ها) را
  برای همیشه در /tmp می‌گذاشت.

### درگاهِ نسل — موجودیتِ ساختِ خود-پیرایش

- **نشانهٔ نسل** در inventory ضبط می‌شود (نسخهٔ workspace · شناسهٔ rustc
  · sha256ِ Cargo.lock، در `target/.sakura-generation` + اسنپ‌شاتِ قفل).
  تا وقتی می‌خواند برسد: buildِ بعدی کاملاً incremental می‌ماند.
- **نسل عوض شد؟ جراحی**: بامپِ نسخه → `cargo clean --workspace` (همهٔ
  نسل‌های هنرشِ چهار crateِ خودمان می‌روند، کشِ کامپایلِ dependencyها
  می‌ماند — buildِ بعدی فقط چهار crate را دوباره می‌سازد)؛ رانشِ قفل →
  snapshotِ قبلی با قفلِ تازه diff می‌شود و فقط packageهایی که
  نسخه‌شان عوض شد یا آمدند/رفتند پاک می‌شوند (`cargo clean -p` به‌ازایِ
  هرکدام؛ سقوط رویِ حذفِ مستقیمِ build-dirها). روستِ عوض شد یا اولین
  اجرای این نسخه → یک بار `cargo clean` کامل (کلِ آن ۵۰ گیگِ موجود
  یک‌جا پس گرفته می‌شود) و دیگر هرگز تا ابزار عوض نشود.
- **stagingِ ثابت**: پوشهٔ `appimage-staging` داخلِ خودِ inventory —
  قبلِ assembly پاک، و `trap` رویِ EXIT (موفق یا خطا) پاکش می‌کند؛
  دیگر هیچ نشتی در /tmp نیست.
- **پیش‌پروازِ دیسک**: قبلِ build فضای آزادِ filesystemِ inventory
  چک می‌شود (زیرِ ۵ گیگ هشدارِ بلند — همان جایی که «ld: bus error»ِ
  کمبودِ دیسک از آنجا می‌آید) و در پایانِ هر build «گزارشِ بودجهٔ
  موجودیت» اندازهٔ cargo/target/appimagetool را نشان می‌دهد (آستانهٔ
  `SAKURA_DEV_INV_MAX_GB`، پیش‌فرض ۱۲ گیگ).
- **`./build.sh --prune-inventory`**: دکمهٔ دستی — کلِ کشِ کامپایل را
  پاک می‌کند (کشِ دانلودِ crateها می‌ماند) و می‌رود؛ buildِ بعدی یک بار
  کامل می‌سازد.
- تستِ قراردادیِ تازه: v0952_bounded_dev_inventory (درگاهِ نسل، جراحی،
  trapِ staging، نبودِ mktemp، بودجه، preflight).

# Changelog

## 0.9.51 (رفعِ RAM + سه خانوادهٔ کنترل + ستاپِ متریالی) — باگِ رمِ نسخه‌های اخیر ریشه‌یابی و رفع شد (دوقدمِ فلاشِ DOMِ گلبرگ‌ها + باریک‌شدنِ سایه‌ها و بلورهایِ Aero)؛ سبک کنترل‌ها سه خانوادهٔ normal / classic / traffic light شد که هر متریال هرکدام را بازنقاشی می‌کند (فیکسِ اندازهٔ علامت‌های × و – در کلاسیک)؛ صفحاتِ install و uninstall و setup متریال پوشیدند، صفحهٔ setup دراپ‌داونِ Style و آبشارِ گلبرگ گرفت

گزارش میدانیِ v0.9.51: «بعد اپدیت های اخر به شدت میزان ram usage
رفته بالا این خیلی مهمه چک کنی یهو از ۱۰۰ مگه رفته رو یه گیگ / قرار بود
توی contorl style سه حالت normal / classic / trafic light داشته باشیم
بعد بر اساس متریال هر کدوم از اینا عوض بشه مثلا نرمال اگه بود و استایل
aqua بود یه استایل دکمه ی براق بگیره در واقع style حالت دکمه رو عوض
میکنه نه خودشو / یه مشکل ریزی هم حالت کلاسیک یا دکمه های ویندوز ۷ طور
دارن علامت داخلشون برای دکمه های بستن و مینیمایز کوچیکه ولی برای دکمه ی
مکسیمایز بزرگه اندازه علامت داخل دکمه های بستن و مینیمایز رو بزرگ تر کن /
بیا صفحه ی install و uninstall هم با این استایل ها یکی کن صفحه ی setup هم
یکی کن بغل دراپ دون ها بیا style هم بزار به عنوان دراپ دون که بشه از تو
ستاپ انتخواب کرد انیمیشن waterfall هم اضافه کن به setup» — پنج کار.

### باگِ رم — ریشه‌یابیِ واقعی، دو پوشِ هم‌زمان

- **اندازه‌گیریِ میدانیِ خودِ من**: هر دو نسخهٔ v0.9.47 و v0.9.50 زیرِ
  Xvfb/WebKitGTK راه‌اندازی و RSSِ هر سه پروسه (اصلی / Web / Network) در
  ۵ دقیقه نمونه‌برداری شد. نتیجه: پروسهٔ Web در هر دو نسخه با گلبرگ‌هایِ
  روشن پیوسته رشد می‌کند (روندِ v0.9.47 هم مثبت بود — ۰٫۳MB/s)؛ نسخه‌های
  اخیر فقط آن را تشدید کرده بودند. عاملِ رشد، جریانِ ویرایش‌هایِ هر-فریم
  است: هر تیکِ ~۳۳ میلی‌ثانیه‌ای یک دستهٔ websocket از نوشتنِ styleهایِ
  درون‌خطیِ ~۴۷ گلبرگ به Web می‌فرستد و JSC/WebCore پشته‌ای از اختصاصِ
  ~۱-۳MB در هر ثانیه می‌سازد که GC پا نمی‌کند — یک نشستِ طولانی یعنی
  صدها مگابایتِ رانده.
- **دوقدمِ فلاشِ DOM**: مدلِ گلبرگ‌ها کادنسِ کاملِ فیزیکِ ~۳۰Hz خود را
  نگه می‌دارد اما سیگنالِ frames — تنها چیزی که رندر می‌شود — حالا هر
  تیکِ دیگر (~۱۵Hz از نوشتن‌های DOM) فلاش می‌شود؛ چشمِ آرامِ گلبرگ‌ها
  تفاوتی نمی‌بیند ولی جریانِ ویرایش نصف می‌شود و GC بالاخره پا می‌گیرد:
  اندازه‌گیریِ تکراری — رشدِ پروسهٔ Web از +۷۶MB در ۵ دقیقه به ~+۱۱MB
  رسید و پس از ~۹۰ ثانیه به‌طورِ پایدار مسطح ماند.
- **باریک‌شدنِ بارِ GPU**: دامنِ سایهٔ نرمِ جزیره (۵ لایه تا
  blur ۸۸px) به ۵ لایهٔ بهره‌تر (تا ۶۴px) باریک شد — همانِ نرمیِ خوانا
  با گستره‌هایِ اختصاصِ نصفه؛ بلورهایِ backdropِ Aero نیز saturate را
  کاملاً کنار گذاشتند (نصفِ پاس‌های فیلتر) و شعاع‌هایشان نرم شد
  (۱۸/۱۲/۲۴/۲۲px ← ۱۲/۱۰/۱۴/۱۴px). لایهٔ پس‌زمینهٔ جزیرهٔ سایدبار نیز
  با will-change یک‌بار نقاشی می‌شود (composited) تا سایه‌ی گرانش و
  فیلترِ Aero با هرِ آسیبِ گلبرگ دوباره نقاشی نشوند. این‌ها هزینهٔ
  مسیرِ GPU/ترکیبِ ماشینِ واقعیِ کاربر را (جایی که عددِ ~۱ گیگ دیده
  می‌شد) مستقیم می‌کاهند.
- تستِ قراردادیِ تازه: v0951_ram_controls_families_setup_and_install_material
  (کادنسِ فلاش، نبودِ saturate، نبودِ ۸۸px، will-change).

### سه خانوادهٔ کنترل — تنظیم گویا، متریالِ نقاش

- **سبک کنترل‌ها** حالا سه خانوادهٔ ذخیره‌شده دارد — **normal** (همان
  ✿ ساکورایی)، **classic** (دکمه‌های کپشنیِ ویندوزی با نشان‌های ×/–/□)
  و **traffic light** (خانوادهٔ ترافیک‌لایتِ مک). خانواده‌های قدیمی روی
  جانشین‌هایشان می‌نشینند: flower←normal، mac←traffic؛ بقیهٔ مقادیرِ
  بازنشسته و مقدارهای ناشناخته روی normal. اسکیمای 8 ماند.
- **متریال دیگر خانواده را جابه‌جا نمی‌کند — بازنقاشی می‌کند** (واقعهٔ
  v0.9.50 که Aero را ویندوزی و Aqua را مک می‌کرد بازنشسته شد): نقاشیِ
  هر خانواده تحت هر متریال در CSS نوشته شد —
  Default×normal: ✿ ماندگاهِ خود؛ Default×classic: صفحهٔ آرامِ Win7-گونه
  با نشان‌ها در inkِ تم؛ Default×traffic: همان نقاشیِ v0.9.45؛
  Aero×classic: شیشهٔ کپشنیِ ویندوزی (گرادیانِ aero + ریمِ نورانی، hover
  با درخششِ Primary و Close با شیشهٔ قرمز)؛ Aero×normal: بشقاب‌هایِ
  شیشه‌ایِ نیمه‌شفاف با ✿؛ Aero×traffic: نقطه‌هایِ رنگیِ ثابت با ریمِ
  شیشه؛ Aqua×classic: پلکانِ ژلِ پنج‌پله‌ای + اسپکولارِ خیس روی نشان‌هایِ
  ×/–/□؛ Aqua×normal: کپسول‌هایِ ژلِ براقِ تینت‌دار از توکن‌هایِ error/
  ok/warn با ✿ سرِرنگ (نمونهٔ خودِ گزارش: نرمال + آکوا = دکمهٔ براق)؛
  Aqua×traffic: همانِ حباب‌هایِ ژلیِ محبوبِ v0.9.50 بایت‌به‌بایت.
- **فیکسِ اندازهٔ علامت‌ها در کلاسیک** (گزارش: «علامت داخلشون برای
  بستن و مینیمایز کوچیکه ولی برای مکسیمایز بزرگه»): × و – حالا با
  ۱۵px می‌خوانند و □ (که جعبهٔ em خود را پر می‌کند و در هر اندازه‌ای
  بزرگتر می‌خواند) با ۱۲px می‌ماند — هر سه نشان هم‌وزنِ چشمی شدند؛
  اندازهٔ خودِ دکمه‌ها و شکلِ dock بیت‌به‌بیت ثابت ماند.
- ردیفِ تنظیماتِ «سبک کنترل‌ها» زنده و دست‌نخورده ماند — حالا با سه
  گزینهٔ ترجمه‌شده (نرمال / کلاسیک / ترافیک لایت).

### Install / Uninstall / Setup — متریالِ یکدست

- **دیالوگِ Install** (صفحهٔ About و ستاپ) و **صفحهٔ Uninstall** حالا از
  همان زبانِ متریال پیروی می‌کنند: کارتِ دیالوگ شیشهٔ Aero یا مینایِ Aqua
  را می‌پوشد (ریمِ نورانی / پلکانی + براقِ بالا)، چهره‌هایِ چک‌باکس و
  رادیو توکارِ متریال می‌شوند و حالتِ checked سطحِ primary متریال
  (شیشه / مینایِ براق) را می‌گیرد؛ چک‌مربع‌هایِ Uninstall همان خوانش را
  می‌گیرند. هندسه، ناحیه‌هایِ کلیک و انیمیشن‌ها بیت‌به‌بیت ماندند.
- **صفحهٔ Setup** متریالِ کامل پوشید (از v0.9.49 ریشهٔ data-material را
  داشت؛ حالا همهٔ سطح‌هایش یکدست‌اند) و دو چیزِ تازه:
  - **دراپ‌داونِ Style** در کنارِ Language / Theme / Default interface —
    همان سه گزینهٔ متریال (Default / Aero / Aqua)، با همان نویسندهٔ
    تنظیماتِ زنده: انتخابش همین صفحه را در جا باز-تم می‌کند و برای
    اجرایِ بعدی ذخیره می‌ماند.
  - **آبشارِ گلبرگ**: جزیرهٔ ستاپ همان خوانشِ سه‌لایه‌ایِ سایدبار را گرفت —
    لایهٔ میانیِ برش‌خورده و pointer-inert داخلِ جزیره (z 1 روی سطحِ
    ماتِ جزیره، بلوک‌هایِ محتوا همه z 2 بالایِ آن): گلبرگ‌ها رویِ وجهِ
    جزیرهٔ ستاپ می‌بارند، از درونِ شکافِ ردیف‌ها و پیرامونِ footer دیده
    می‌شوند و هیچ ردیف/کنترلی را نمی‌پوشانند؛ همان تنظیمات حکم می‌راند
    (پلهٔ off، کلیدِ آبشارِ محتوا، فیزیک) و پالت از همان توکن‌هایِ تمِ
    زنده می‌آید که با دراپ‌داونِ Theme عوض می‌شود.

# Changelog

## 0.9.50 (جلاِ Aqua + ویندو کنترل‌های متریالی + منوی سرچ) — متریالِ Aqua پالیش عمیق گرفت (نوارِ براقِ بالای سطوح + بدنهٔ سه‌پله‌ای + نردبانِ بازترِ ژل)؛ سه خانوادهٔ متفاوتِ ویندو کنترل به ازایِ هر متریال (ساکورا/حبابِ ژلیِ مک/دکمه‌های ویندوزیِ Aero)؛ منوی سرچ هم متریال پوشید؛ باگِ حبابِ راهنمای هندل اصلاح شد

گزارش میدانیِ v0.9.50: «خیلی خب قشنگ شده ولی به نظرم aqua خیلی خوب
در نیومده / برای aero یه حس شیشه ای قشنگ داره که خوبه — میتونی یکم
بیشتر polish کنی aqua رو / یه چیزی هم که هست اینه که برای صفحه ی
سرچ هم باید این اعمال بشه الان خیلی خوب اعمال نمیشه / دکمه های
window controls هم سعی کن ادیت کنی بسته به استایل... به نظرم هر
استایل وقتی عوض یمشه باید ویندو کنترل هم عوض کنه پس سه تا ویندو
کنترل متفاوت نیاز داریم / برای ساکورا حالت دیفالت خوبیه برای aqua
حالت مک ولی براق شده برای aero هم استایل ویندوز هست یا دکمه های
ویندوز / فقط هواست باشه اندازه نباید تغیر کنه اون گذینه ی تغیر
دکمه های ونیدو کنترل هم نباید حذف بشه / یدونه باگ ریز هم هست:
تکست باکسی که موقع hover رو هندل درگ پنجره میاد باگیه باید فقط
موقعی که روی هندل بودی و هاور کرده بودی نشون داده بشه نه جای
دیگه» — پنج کار.

### پالیشِ عمیقِ Aqua — براقِ واقعی، نه گرادیانِ خجالت‌آور

- **نوارِ براقِ بالای سطوح (sheen)**: رزولور جفتِ توکنِ
  `--aqua-sheen-a/b` را می‌سازد — یک نوارِ روشنِ سفیدخانواده که از
  بالای هر سطح تا ~۴۴٪ ارتفاعش محو می‌شود؛ هر دو انتهای گرادیان
  سفیدند تا محوِ رنگ‌عوض‌کن رخ ندهد. دارک نوارِ خیسِ محدود (آلفای
  ۰٫۱۱ — هرگز شست‌وشِ شیریِ روی مینای تیره) می‌گیرد و لایت براقِ
  غنی‌تر (۰٫۳۰). نوار رویِ جزیرهٔ سایدبار، جزیره‌های محتوا،
  هدینگ‌ها، کارت‌های متریک، دکمه‌ها، دراپ‌داون‌ها، منوها، کارتِ
  مودال و کارتِ سرچ می‌نشیند — همان حسِ مایعِ کلاسیکِ Mac OS X.
- **بدنهٔ سه‌پله‌ای**: پنل‌ها از دو ایستگاهِ سایه‌روشنِ ۵٪ به
  لadder واقعی آمدند — بالای روشن‌تر (`lighten .09`)، بدنه، و
  ایستگاهِ تازهٔ سومی که پایه را سایه می‌اندازد (`--aqua-panel-c`،
  `darken .06`)؛ عمقِ مینا به‌جای هموارِ صاف.
- **نردبانِ بازترِ ژل**: بازهٔ گرادیانِ پنج‌پله‌ایِ دکمه‌ها باز شد —
  هایلایتِ بالایی روشن‌تر (`.19`) و سایهٔ پایینی عمیق‌تر (`.30`)؛
  پلیشِ براقِ واقعی. hoverِ دکمه هم دیگر فقط فیلترِ تنهایی نیست:
  rim رنگِ Primary + درخششِ نرم + اسپکولارِ تازه می‌گیرد.
- تستِ تازه در رزولور: `aqua_gains_a_sheen_and_a_three_stop_panel_ladder`
  (سفیدخانواده‌بودنِ نوار، محدودبودنِ دارک، سه‌پله‌ای‌بودنِ پنل، و
  نکتهٔ مهم: براقیِ نوار با شفافیتِ اسلایدر قدم برنمی‌دارد — فقط
  مینا نازک می‌شود).

### سه خانوادهٔ ویندو کنترل — متریال حرف می‌زند

- **Default**: هیچ چیز عوض نمی‌شود — همان تنظیمِ ماندگارِ
  «سبک کنترل‌ها» (ساکورا ✿ / مک) که ردیفش در تنظیمات دست‌نخورده و
  زنده ماند، همان‌طور که بود نقاشی می‌کند.
- **Aqua**: ردیف به خانوادهٔ مک می‌رود و CSS همان سه هدفِ ۲۱px را
  به **حباب‌های ژلیِ براق** تبدیل می‌کند — پالتهٔ ثابتِ خودِ
  ترافیک‌لایت (پیش‌ینِ v0.9.45 برای همین سه دکمهٔ تزئینی)،
  اسپکولارِ شعاعیِ خیسِ بالای حباب، خطِ براقِ لبه، سایهٔ عمیقِ
  پایین و سایهٔ تماس؛ hover درخشان‌تر (نمایشِ علامت مثلِ مک).
- **Aero**: خانوادهٔ **ویندوزی** — مستطیل‌های شیشه‌ایِ گرادیان‌دار
  با نشان‌های ×/–/□ (مقیاسِ آیکونِ ۱۲px خودِ این پوست)، لبهٔ بالاییِ
  نورانی، hover با درخششِ Primary و hoverِ Close با شیشهٔ
  رنگ‌گرفته از `--error` — همان قواعدِ ویندوز.
- اندازه‌ها بیت‌به‌بیت ثابت: هدف‌های ۲۱px، گپِ ۸px، جعبهٔ ۱۰۴×۳۸،
  ترتیبِ آینه‌ای و tooltipها. گاردِ قراردادیِ «متریال هندسه عوض
  نمی‌کند» فقط برای همین بلوک‌های دکمه تفسیرِ استثنا گرفت — شکل
  (border-radius) و مقیاسِ آیکون دقیقاً همان چیزی است که بین سه
  خانواده عوض می‌شود؛ همهٔ اندازه‌ها حتی در همین بلوک‌ها فریز ماند.

### منوی سرچ هم متریال پوشید

- گزارش: «برای صفحه ی سرچ هم باید این اعمال بشه». کارتِ سرچ خودش
  متریال داشت؛ حالا سطوحِ داخلی‌اش هم می‌گیرند: ردیفِ اینپوت و
  فوترِ فیلترها زیرِ Aero صفحهٔ شیشه‌ایِ `--aero-elevated` و زیرِ
  Aqua مینایِ براقِ هدینگ می‌شوند؛ و ردیفِ نتیجهٔ **selected** دیگر
  fillِ تخت نیست — زیرِ Aero شیشهٔ Primary با خطِ نورانی، زیرِ Aqua
  مینایِ دوپلهٔ اکتیو با براقِ بالای آن.

### باگِ حبابِ راهنمای هندل

- `data-tip`/`aria` از نوارِ ۲۸px آمد روی خودِ قرصِ ۱۲۰×۷ —
  حبابِ «پنجره را از این خط بکش» فقط وقتی موس روی خودِ خط است
  شناور می‌شود، نه روی شانه‌های خالیِ نوار. در هر دو شلِ اصلی و
  صفحهٔ setup. ظاهرِ حباب و تأخیرش دست‌نخورده.

## 0.9.49 (انیمیشنِ هندل روی خودِ خط + متریال‌های Aero و Aqua) — باگِ انیمیشنِ هندلِ درگ اصلاح شد (فقط وقتی موس روی خودِ خط است پخش می‌شود)؛ سیستمِ Material Style با سه متریال Default/Aero/Aqua و اسلایدرِ Transparency

گزارش میدانیِ v0.9.49 (بخش باگ): «الان هندل درگ پنجره انیمیشن خودشو
پخش میکنه هر جا که موس رو بکشی توی خط بالا؛ این انیمیشن رو فقط وقتی
باید پخش کنه که موس روی خود هندله و میخواد درگ کنه» — و ماموریتِ
متریال: دو متریالِ جدید (شیشه‌ایِ Aero و میناییِ Aqua) رویِ همان
اجزای موجود، با یک تنظیمِ Material Style و یک اسلایدرِ Transparency.

### باگِ انیمیشنِ هندل — فقط روی خودِ خط

- انیمیشنِ قرص (گلو + پهن‌شدنِ hover و رنگِ active) از سطحِ نوار
  آمد روی خودِ `.drag-grip`: سلکتورها شدند `.drag-grip:hover` و
  `.drag-grip:active` — دیگر جایی از شانه‌های خالیِ نوارِ بالای صفحه
  هندل را نمی‌رقصاند؛ فقط وقتی موس روی خودِ خطِ سفید است و می‌خواهد
  درگ کند پخش می‌شود. اندازه، منحنی، رنگ‌ها و transitionها بیت‌به‌بیت
  همان ماند.

### Material Style (Settings → تم و سطح‌ها)

- یک سلکتِ تازه: **سبک متریال** با سه گزینه — **Default** (سطوحِ
  تاریخیِ ماتِ ساکورا، بدونِ هیچ لایهٔ متریال؛ خطِ پایه)، **Aero**
  (شیشهٔ نیمه‌شفافِ رنگ‌گرفته از تم، به الهام از Windows 7 Aero
  Glass) و **Aqua** (مینای براقِ گرد و جلاکی، به الهام از Mac OS X
  کلاسیک). تغییرش بی‌درنگ و بدونِ ری‌لود اعمال می‌شود؛ تم، حالتِ
  دارک/لایت و بقیهٔ تنظیمات دست‌نخورده می‌مانند و مثل هر تنظیمِ دیگر
  ذخیره می‌شود.
- **رنگ‌ها فقط از خودِ تم می‌آیند**: رزولورِ مشترکِ `theme/material`
  توکن‌هایِ حل‌شدهٔ تم را می‌گیرد و متریال را می‌سازد — نه شاخهٔ
  تم-به-تم در CSS، نه پالتِ آبیِ هاردکد. Wedding Rose شیشهٔ
  بنفش/غلطانی می‌دهد، Jade Dynasty سبز، Soulless Moon آبیِ سرد.
  دارک واقعاً دارک می‌ماند (شیشهٔ تیرهٔ تینت‌دار، نه شیریِ سفید؛
  مینای عمیقِ سیر، نه دکمهٔ رنگ‌پریده) و لایت واقعاً لایت.
- **Aero**: جزیرهٔ سایدبار با بلورِ ثابت (18px) و اشباعِ رنگ؛
  جزیره‌هایِ محتوا شیشه‌ایِ نیمه‌شفاف با لبهٔ بالاییِ نورانی،
  انعکاسِ کناریِ آرام و سایهٔ نرمِ چندلایه؛ فیلدها و دراپ‌داون‌ها
  (بلورِ قوی‌ترِ 24px) شیشهٔ توکار؛ دکمهٔ primary رنگِ Primaryِ تم
  را با جلاِ شیشه‌ای می‌پوشد. جزیره‌ها عمداً بلورِ backdrop
  نمی‌گیرند (می‌گرفتند غشایِ clamp برایِ فرزندانِ fixed می‌شدند و
  شیلدِ بستنِ دراپ‌داونِ تنظیمات می‌شکست) — آلفایِ رنگ، تینتِ
  اشباع‌شده و ریم‌ها خودِ شیشه‌اند؛ گل‌هایِ در حالِ ریزش از پشتِ
  شیشه دیده می‌شوند.
- **Aqua**: دکمه‌ها گرادیانِ پنج‌پله‌ایِ مینایی (هایلایتِ بالا،
  بالا، میانی، پایین، سایهٔ زیر) با انعکاسِ براقِ بالایی و رخِ
  گِلیِ ۴۵٪؛ فیلدها توکارِ مینایی؛ جزیره‌ها مینایِ آرام با
  هایلایتِ گوشه؛ هیچ بلوری نه (مینا، نه شیشهٔ مات). دکمهٔ primary و
  selected رنگِ خودِ تم را با مینای براق می‌پوشند.
- **اسلایدرِ شفافیت** (۰٪=مات‌ترین تا ۱۰۰٪=بیشترینِ دیدِ پشت، پلهٔ
  ۱٪، دیفالت ۴۸٪): برایِ Aero آلفایِ لایه‌هایِ شیشه را می‌راند (با
  کفِ امن — ۱۰۰٪ هرگز نامرئی نمی‌شود؛ بلور جدا می‌ماند)، برایِ Aqua
  میزانِ مخلوطِ مینا با سطحِ زیرین را (گرادیان و براقی می‌مانند).
  هرگز با `opacity`یِ CSS رویِ کلِ جزء اعمال نمی‌شود — متن و آیکون
  و خط‌ها هرگز محو نمی‌شوند. باِ Default غیرفعالِ روشن است با
  یادداشتِ زیرِ ردیف و مقدارِ ذخیره‌شده هرگز ریست نمی‌شود؛ برگشتن
  بهِ Aero/Aqua مقدارِ قبلی را برمی‌گرداند.
- معماری: `MaterialStyle` تایپ‌شده در core، رزولورِ واحدِ
  `resolve_material(tokens, appearance, style, transparency)`، یک
  اتریبیوتِ کانونیِ `data-material` رویِ شلِ ریشه + بلاکِ متغیرهایِ
  CSS بعد ازِ توکن‌هایِ تم (پنج توکنِ سطحِ پایه را override می‌کند
  تا دنبالهٔ بلندِ اجزا خودکار دنبالش بیاید)، و همهٔ رول‌هایِ متریال
  در main.css کلیدِ همان اتریبیوت. جفتِ شلِ اصلی و صفحهٔ setup هر دو.
  فیلدها افزوده‌اند و اسکیمای 8 می‌ماند — فایل‌هایِ قدیمی رویِ
  دیفالت می‌نشینند. آزمون‌ها: ۲۴ تم × ۲ حالت × ۳ متریال، پیاده‌رویِ
  آلفا با کف، دارک/لایتِ واقعی، مینایِ غیرمات، جست‌وجویِ تنظیمات،
  قراردادهایِ GUI (۴۶ تست).

## 0.9.48 (سایهٔ نرم، خطِ سفیدِ هندل، نردبانِ انیمیشن) — سایهٔ جزیرهٔ سایدبار نرم شد؛ خطِ درگ همان هدفِ گرفتنِ پنجره شد؛ لولِ انیمیشن چهارپله شد (full/half/minimum/off) با دو سوئیچِ جدا برای آبشارِ سایدبار و محتوا؛ اسکوپِ «کاهش حرکت» فقط انیمیشن‌های UI

گزارش میدانیِ v0.9.48: «خیلی خوبه از همه نظر ولی یه سری تغیر
میدیم... اولین چیز اینه که shadow که گذاشتی برای ساید بار خیلی
مصنوعیه و تیز لبه هاش یکم نرم ترش کن... دومین چیز اینه که هندلی که
برای درگ پنجره گذاشتی یه خط سفید داره. پنجره فقط باید با گرفتن این
درگ بشه [درگ کرد] اندازه اش رو تغیر نده هندل رو انیمیشن قشنگی هم
داره اونم تغیر نده تم و هیچی تغیر نده فقط باید کاری کنی که روی اون
خط سفید بشه گرفت پنجره رو و درگ کرد» — سه کار.

### سایهٔ نرمِ جزیرهٔ سایدبار

- سایهٔ یک‌ضربهٔ `0 8px 24px` جزیره شد پنج لایهٔ سبک و پهن روی همان
  جوهرِ `--card-shadow` (بدون توکنِ جدید، بدون تغییرِ پالت): از
  «زمزمهٔ» ۵px با ۸٪ تا دامنهٔ ۸۸px با ۱۶٪ — هیچ لایه‌ای به‌تنهایی
  لبهٔ قابل‌دیدن ندارد و کلِ ترکیب در یک شیبِ بلند و نرم محو می‌شود
  (گزارشِ «خیلی مصنوعیه و تیز لبه هاش»). درفتِ اولِ این پچ لایه‌هایِ
  تماسِ تیره و تنگ (1–3px با ۱۴–۲۰٪) داشت که در مقایسهٔ پیکسلی و
  چشمی تیزتر از خودِ سایهٔ قدیم می‌خواند — لایه‌ها به‌جایش سبک و پهن
  شدند و هم در دارک هم در لایت، دمِ محو شدت ۲.۵× طولانی‌تر شد
  (25→64px) با همان سنگینی؛ رتینای مصنوعیِ VLM هم نسخهٔ جدید را
  «نرم‌تر و طبیعی‌تر» خواند و قدیم را «تیز و مصنوعی».

### خطِ سفیدِ هندل — همان هدفِ گرفتنِ پنجره

- هندلرِ `onmousedown` → `drag_window()` از خودِ نوارِ ۲۸px آمد روی
  «خطِ سفید» (`.drag-grip`، همان قرصِ ۱۲۰×۷) — در شلِ اصلی و صفحهٔ
  setup هر دو. پنجره فقط با گرفتنِ همان خط جابه‌جا می‌شود؛ شانه‌هایِ
  خالیِ نوار دیگر درگ نمی‌کنند. هیچ‌چیزِ دیگری عوض نشد: ارتفاعِ نوار
  (۲۸px)، اندازهٔ قرص (۱۲۰×۷)، انیمیشنِ hover (گلو + پهن‌شدن تا
  ۱۵۰px)، رنگ‌ها و تم — همه بیت‌به‌بیت همان (گزارشِ «اندازه‌اش رو
  تغیر نده هندل رو... تم و هیچی تغیر نده»). فقط مکان‌نماها دنبالِ
  کار کردند: grab/grabbing حالا روی خودِ خط است، نه روی کلِ نوار —
  نوارِ بدونِ درگ دیگر قولِ درگ نمی‌دهد.

### نردبانِ انیمیشن + دو سوئیچِ جدا (Settings → انیمیشن‌ها)

- سلکتِ «شدت انیمیشن» چهارپله شد: **کامل** (همه‌چیز روشن، دیفالت) /
  **نیمه** (آبشارِ پنلِ محتوا خاموش، سایدبار روشن) / **حداقلی**
  (آبشار در جفتِ سایدبار و محتوا خاموش؛ فقط انیمیشن‌های ضروریِ UI
  می‌مانند) / **خاموش** (همهٔ انیمیشن‌ها). هر پله یک PRESET است: سلکت
  وقتی عوض می‌شود دو سوئیچِ سطح را هم هم‌زمان می‌نویسد.
- سوئیچِ تکیِ «باران گل» (v0.9.46) شد دو سوئیچِ جدا: «آبشارِ سایدبار»
  و «آبشارِ محتوا» — هر سطح جدا روشن/خاموش می‌شود (گزارشِ «گذینه بزار
  که بشه جدا جدا روشن و خاموش کرد»). پلهٔ خاموش یک گیتِ سختِ مادر
  است؛ اگر زیرِ آن یک آبشار را دوباره روشن کنید نردبان خودش به
  «حداقلی» برمی‌گردد تا سوئیچ همیشه دقیقاً همان‌یکار را بکند که
  می‌گوید.
- «کاهش حرکت» اسکوپش روشن شد: دیگر گل‌ها را نمی‌کُشد — فقط
  انیمیشن‌های ریزِ UI را می‌گیرد (باز/بسته شدنِ دراپ‌داون‌ها،
  هاید/انهایدِ سایدبار، حرکتِ دکمه‌ها) و ردیفش توضیحِ همین را
  گرفت؛ ترجیحِ کاهشِ حرکتِ خودِ OS همچنان ضربِ گل‌ها را آروم‌تر
  می‌کند.
- مهاجرتِ اسکیمای 8: مقدارهای قدیمی map می‌شوند (`normal`→`full`،
  `reduced`→`half`، `off` می‌ماند) و `blossom_rain=false` فایل‌هایِ
  v0.9.46/47 روی هر دو سوئیچِ جدید می‌نشیند؛ فیلدِ قدیمی فقط یک
  release خوانا می‌ماند و دیگر نوشته نمی‌شود. ردیف‌هایِ جزیره در
  ایندکسِ جست‌وجو هم به‌روز شدند (پنج ردیفِ قابل‌جست‌وجو).

## 0.9.47 (هات‌فیکسِ کامپایل) — E0609 در shell.rs؛ فییدِ فیزیک حالا Option می‌خواند، پنیک‌ناک در Wayland

گزارش میدانیِ v0.9.47: کامپایلِ v0.9.46 روی ماشینِ کاربر با
`error[E0609]: no field 'x' on type Result<PhysicalPosition<i32>,
NotSupportedError>` در `crates/netscope-gui/src/ui/shell.rs:386` می‌شکند —
فیدِ فیزیکِ v0.9.46 مستقیم روی خروجیِ `outer_position()` فیلد می‌خواند،
درحالی‌که tao 0.34 این متد را `Result` برمی‌گرداند. ریشه: خط در آخرِ
همان سشن نوشته شد ولی چرخهٔ کامپایلِ نهایی قبل از بسته‌بندی سبز نشد.

### رفعِ E0609

- `let outer_x = desktop.window.outer_position().x;` شد
  `outer_position().ok().map(|p| p.x)` — یک `Option<i32>`؛ حلقهٔ match
  حالا `(last_outer_x, outer_x, control.physics)` سه‌تایی را می‌گیرد و
  `last_outer_x = outer_x` جایگزینِ `Some(outer_x)` شد.
- عمداً `.unwrap()` نشد (پیشنهادِ خودِ کامپایلر): در بک‌اندی که
  موقعیتِ جهانیِ پنجره را واقعاً نمی‌داند (پنجرهٔ Wayland) این متد
  `Err(NotSupportedError)` می‌دهد — unwrap یعنی پنیک در هر تیکِ حلقه؛
  Option یعنی ایمپالسِ خنثیِ 0.0 برای همان تیک و پاک‌شدنِ prior جاافتاده
  (بوت‌استرپِ تمیزِ اولین پول موفق بعد از گپ). فیزیک روی X11 مثلِ قبل
  کار می‌کند؛ روی Wayland فقط سوییینگِ پنجره‌ای خاموش است — کلمپِ
  دیوار و بقیهٔ مدل سالم‌اند.
- قراردادِ `v0946_bundled_xdo_...` به خطِ درست پین شد و دو گاردِ
  رگرسیونی گرفت: خطِ Option بودن و ممنوعیتِ `outer_position().unwrap()`؛
  کلِ ورک‌اسپیس (`cargo check --workspace --all-targets`) و ۴۹۰ تست
  روی ماشینِ بیلد سبز شدند (E0609 عیناً بازتولید شد تا فیکس اثبات شود).

## 0.9.46 (پالیش و فیزیک) — libxdo داخلِ AppImage؛ منوی سرچ وسطِ صفحه؛ اسکرولِ نرمِ جزیره‌ها؛ بخشِ انیمیشن‌ها برگشت؛ فیزیکِ گل‌ها؛ آبشارِ سه‌لایه برای صفحهٔ محتوا؛ ورودِ سریع‌ترِ اسپاون

گزارش میدانیِ v0.9.46: «اپدیت اخر واقعا خوب شده پالیش شده gui فکر کنم
بشه الان یه چندتا قابلیت دیگه اضافه کرد که باحال تر بشه. اول از همه
یه مشکل کوچیکی هست موقع کامپایل برای من مشکلی نیست ولی دوستم که
کامپایل میکنه این ارور رو میده error while loading shared libraries:
libxdo.so.4 — به نظرم اگه میشه این لایبری رو هم توی خود اپ ایمیج
بزاریم تا به مشکل نخوره دیگه. یه سری پالیش ریز هم هست: جایی که صفحهٔ
سرچ باز میشه اینو وسط صفحه برنامه بزاری قشنگ تره الان یکم بالاس؛
اسکرول روی جزیره‌هایی که اسکرول دارن یکیم janky میشه ولی جاهای دیگه
نرمه؛ توی تنظیمات بخش animations رو برگردون و توش گزینه‌های کم کردنِ
انیمیشن و خاموش کردن و اینجور چیزارو بزار؛ یکمم نیاز به بهینه‌سازی
داره — مثلا وقتی سایدبار نشون داده نمیشه انیمیشن گل‌ها رو رندر نکن؛
شروعِ انیمیشنِ اسپاونِ گل‌ها باید یکم سریع‌تر باشه یکم طول می‌کشه
الان وقتی اسپاون میشه؛ بعد یه چیزی هم که تو ذهنمه میشه فیزیک داد
تقریبا به خود گل‌ها و دیوارهای سایدبار؟ مثلا با تکون دادنِ پنجره
این گل‌ها به چپ و راست برن انگار فیزیک دارن و یا گل‌ها به دیوار
بخورن و برگردن — اینو با یه دونه دکمه توی تنظیمات بزار که بشه فعال
و غیرفعالش کرد؛ همین منطقِ انیمیشن رو بیار برای صفحهٔ محتوا —
صفحهٔ محتوا هم این انیمیشن آبشاری رو داشته باشه به صورت سه‌لایه که
درست کردی برای جزیرهٔ سایدبار، و یه گزینه هم بزار که بشه خاموش و
روشن کرد جفتِ انیمیشن‌های سایدبار و پنلِ محتوا رو» — هفت کار.

### libxdo.so.4 داخلِ AppImage

- `build.sh` یک مرحلهٔ باندلینگِ کتابخانه گرفت: هر `libxdo.so.*` که
  باینری‌های کامپایل‌شده واقعاً بهش لینک‌اند (از `ldd`) با `cp -L`
  داخلِ `AppDir/usr/lib` کپی می‌شود و `AppRun` همان پوشه را جلوی
  `LD_LIBRARY_PATH` می‌گذارد — ایمیج روی ماشینِ بدونِ بستهٔ xdotoolِ
  دیسترو هم بالا می‌آید (گزارشِ «دوستم که کامپایل میکنه این ارور رو
  میده»؛ libxdo از مسیرِ muda — بک‌اندِ tray/menu — واردِ باینری
  می‌شود). لیستِ الگوها (`BUNDLE_LIB_PATTERNS`) عمداً یک allowlistِ
  کوچکِ صریح است: کتابخانه‌های سنگینِ پلتفرم (gtk، webkit2gtk) همچنان
  از سیستمِ مقصد می‌آیند.

### منوی سرچ وسطِ صفحه

- `.finding-overlay` از `align-items: flex-start` با پدینگِ `14vh` رفت
  به `align-items: center` با پدینگِ یکنواختِ 24px — کارتِ جست‌وجو
  الان دقیقاً وسطِ پنجرهٔ برنامه می‌نشیند («اینو وسط صفحه برنامه
  بزاری قشنگ تره الان یکم بالاس»).

### اسکرولِ نرمِ جزیره‌ها (رفعِ jank)

- فورواردِ چرخِ موسِ جزیره‌ها (v0.9.45) حالا FRAME-BATCHED است: دلتاها
  انباشته می‌شوند و «یک» `requestAnimationFrame` کلِ حرکتِ آن فریم را
  با یک `scrollBy` می‌برد — چرخِ Mouse های high-resolution (و فازِ
  momentum) دیگر صفحه را در چند قدمِ کوچکِ main-thread راه نمی‌برند؛
  اسکرولِ فوروارد‌شده هم‌کادنسِ compositor است و هم‌حسِ اسکرولِ بومیِ
  روی خودِ صفحه (گزارشِ «یکیم janky میشه ولی جاهای دیگه نرمه»).

### بخشِ انیمیشن‌ها برگشت + دو سوئیچِ جدید

- جزیرهٔ «انیمیشن‌ها» به Settings → Appearance برگشت (v0.9.34 بازنشده
  بود): سلکتِ «شدت انیمیشن» (معمولی/کاهش‌یافته/خاموش)، تاگلِ «کاهش
  حرکت»، و دو فیلدِ ماندگارِ جدید — «باران گل» و «فیزیک گل‌ها» —
  هر دو با دیفالتِ روشن؛ فایل‌های تنظیماتِ قدیمی از طریقِ serde
  default همان دیفالت‌ها را می‌گیرند. چهار ردیفِ جزیره دوباره در
  ایندکسِ جست‌وجو هستند (به‌همراهٔ «سبک کنترل‌ها»ی v0.9.45 که در
  ایندکس جا مانده بود).

### ورودِ سریع‌ترِ اسپاونِ گل‌ها

- نوارِ اسپاون بالایِ جزیره چسبیده‌تر است (باندِ 8–72px → 5–46px)،
  پنجرهٔ fade-in تقریباً نصف شد (7.5–16٪ → 3.5–8.5٪ از پرواز)، اولینِ
  نقاطِ کنترلِ بِزیه عمیق‌تر شیرجه می‌زند (0.14–0.34 → 0.24–0.46 از
  سفرِ عمودی) و رمپِ اولینِ اسپاون 500→320ms شد — گلِ تازه‌متولد
  سریع از نوارِ نامرئی عبور می‌کند و زود به حضورِ کامل می‌رسد
  (گزارشِ «یکم طول می‌کشه الان وقتی اسپاون میشه»).

### فیزیکِ گل‌ها (با دکمهٔ خاموش/روشن)

- هر گل یک فنرِ میرا‌شوندهٔ افقی دارد (`PetalSwing`): حلقهٔ تیک هر بار
  `outer_position` واقعیِ پنجره را می‌خواند، حرکتِ افقی از آخرین تیک
  را به px محلی (فیزیکی ÷ scale factor ÷ UI scale، کلمپِ ±120px)
  می‌کند و به‌عنوانِ ایمپالس به `advance` می‌دهد — پنجره را که
  بکشی، گل‌ها خلافِ حرکت عقب می‌مانند، فنر برمی‌گردانَدشان و میرایی
  ظرفِ ~۲ ثانیه جا می‌گذاردشان؛ تکانِ شدید گل‌ها را به دیواره‌های
  جزیره می‌کوبد و با RESTITUTION 0.5 برمی‌گردانَد. جنسِ هر گل از
  اندازهٔ گلیف خودش می‌آید (گل‌های ریز جوابِ سریع‌تری دارند). پولینگِ
  position حتی حینِ pause هم می‌چرخد تا درگِ دورانِ مخفی‌بودن به
  ایمپالسِ غول‌آسای اولینِ تیکِ بعد تبدیل نشود.
- تاگلِ «فیزیک گل‌ها» در Settings کلِ مسیر را می‌بُرد: خاموش یعنی
  ایمپالسِ صفر و بدونِ کلمپِ دیوار — گل‌ها بیت‌به‌بیت مثلِ pre-v0.9.46
  روی مسیرهای تغییرناپذیرشان می‌رانند (`set_physics` یک field-setِ
  ساده است؛ جمعیتِ در حالِ پرواز هیچ‌وقت به‌خاطرِ سوئیچِ تنظیمات
  پاک نمی‌شود).

### آبشارِ سه‌لایه برای صفحهٔ محتوا

- همان emitter و همان مدل حالت دو SURFACE خدمت می‌کند: جزیرهٔ
  سایدبار (همان 250px) و «صفحهٔ محتوا» — `PetalGeometry::for_content`
  عرضِ content box را از viewport منهایِ footprintِ سایدبارِ in-flow
  (250+24px؛ حالت‌های مخفی کلِ viewport را می‌دهند) و ارتفاعش را
  تمام‌قد می‌گیرد؛ جمعیت با sqrt نسبتِ عرض بالا می‌رود و در 1.6×
  کلمپ می‌شود (چگالی، نه مساحت).
- `ContentMidgroundLayer` اولینِ فرزندِ `.main-area` است: سطحِ کات‌کنندهٔ
  pointer-inert که پشتِ کلِ صفحهٔ محتوا می‌پاشد — گل‌ها از درزِ بینِ
  جزیره‌های صفحه پیدا می‌شوند، درست مثلِ سایدبار. استکینگ با ترتیبِ
  درختِ خالص و z-index:auto انجام می‌شود تا هیچ stacking contextِ
  جدیدی dialog ها/context menu ها/shield های fixed صفحه را زیرِ
  ابرِ سایدبار (z 58) حبس نکند.
- بهینه‌سازیِ درخواستی: emitter وقتی سطحش مخفی است (پایانِ اسلایدِ
  .34s + یک مهلتِ 600ms) spanهای رندرشده را هم پاک می‌کند — هیچ
  composited layer و repaint ای برای جزیرهٔ نامرئی نماند؛ جمعیتِ
  پرواز همچنان زنده می‌ماند تا reveal دوباره mid-flight ادامه بدهد.
- تاگلِ «باران گل» یک دروازهٔ master برای «هر دو» سطح است: خاموش هر
  دو emitter را Off می‌کند، روشن بگذاردِ نردبانِ همیشگی (level +
  reduced-motion + OS) حرف بزند.

## 0.9.45 (اصلاح‌های میدانی) — غیبِ کاملِ سایدبار تا پایانِ اسلاید؛ دکمهٔ hide بالای ابر؛ اسلایدِ نرمِ auto-hide؛ بازگشتِ تنظیمِ دکمه‌های title bar (sakura/mac)؛ اسکرولِ جزیره فقط با درگِ اسکرول‌بار؛ پیرویِ دوبارهٔ همهٔ جزیره‌ها از pause

گزارش میدانیِ v0.9.45: «وقتی صفحه بزرگه و سایدبار رو دستی hide
می‌کنم با دکمه غیب میشه ولی چون موس هنوز روی دکمه‌ست دوباره از غیب در
میاد — باید برای اولین بار کامل غیب بشه و بعدِ اینکه غیب شد با hover
دوباره ظاهر بشه. موقع ظاهر شدنه دکمهٔ hide خطی که باید باشه نیست و می‌ره
زیر سایدبار و سخته دوباره زدنش. وقتی پنجره کوچیک میشه اوتومات هاید
می‌شه ولی این هایدشدن یهویی و سریعه — یه انیمیشن نرم بذار. دکمه‌های
title bar قبلاً یه تنظیم داشتن که ظاهرشون رو عوض می‌کرد (مثلا بین
sakura و mac) — برگردونش؛ اندازهٔ دکمه‌های مک دقیقاً اندازهٔ دکمه‌های
ساکورا باشه و اندازه و شکل جزیره‌ها تغییر نکنه. داخل جزیره‌هایی مثل
international network به‌جای اینکه هرجای جزیره اسکرول بشه، فقط با درگِ
خودِ اسکرول‌بار اسکرول بشه و اسکرولِ عادی فقط برای صفحهٔ محتوا باشه.
و باگِ pause: بعد از اینکه یکی از جزیره‌های paused رو به scanning
تغییر بدی و از pause دربیاری، هیچ جزیره‌ای دیگه از دکمهٔ pause پیروی
نمی‌کنه» — شش کار.

### غیبِ کاملِ سایدبار تا پایانِ اسلاید (سپس re-arm)

- علامتِ جدیدِ `peek_armed` دروازهٔ reveal است: هر «هاید» (کلیکِ دستیِ
  دکمه در پنجرهٔ پهن، یا ورودِ خودکار به رژیمِ باریک) این دروازه را
  برای مدتِ اسلاید می‌بندد — تایمرِ re-arm (۴۸۰ms، بیشتر از منحنیِ
  .34s) دوباره بازش می‌کند. در آن پنجره هیچ mouseenter یا mouseleave یا
  grace رخ‌داده‌ای (re-hit-testِ WebView روی پنلِ در حالِ خروج، باز شدنِ
  grace از حینِ لغزشِ هندسه) نمی‌تواند ابر را همان لحظه برگرداند —
  سایدبار برای اولین بار «واقعاً» کامل غیب می‌شود و فقط hover بعد از
  غیبِ کامل، پیک را برمی‌گرداند (دقیقاً همان خواستهٔ گزارش).
- grace فقط peekِ بازِ در حالِ بستن را تمدید می‌کند — دیگر از حالتِ
  بسته بازش نمی‌کند (گاردِ `!*peek_armed.read()` در
  `begin_peek_hide_grace`).

### دکمهٔ hide sidebar روی خط، بالای ابرِ شناور

- لاینِ hover گاردِ z-index خودش را از دست داد (`z-index: auto` — دیگر
  stacking context نیست) تا z-indexِ خودِ دکمهٔ toggle (از ۵۶ به ۵۹)
  از لایهٔ لاین فرار کند و بالای ابرِ پیک (۵۸) بنشیند: دکمه که خطِ درز
  را straddle می‌کند، همان موقعِ بازشدنِ پیک زیر پنل می‌رفت و فقط یه
  نواری ۱۱px قابلِ کلیک می‌ماند؛ حالا تمامِ دکمه روی ابر و روی خط
  می‌ماند و «دوباره زدنش تا un-hide» آسان است. لایه‌های مودال (۶۰+)
  همچنان بالاترند.

### اسلایدِ نرمِ auto-hideِ پنجرهٔ باریک

- قانونِ `.sidebar-narrow > .sidebar` از پارکِ `inset-inline-start` به
  همان لنگرِ `margin-inline-start` رژیمِ دستی رفت (inset-inline-start: 0
  + حاشیهٔ منفیِ عرض+دو gap): جابه‌جاییِ جریان↔ابر حالا در هر دو جهت
  interpolate می‌شود (۱۲px → −۲۷۴px بیرون، برعکس برگشت) و همان منحنیِ
  .34s پنل را نرم بیرون و داخل می‌برد — علتِ «یهویی» بودن، دو position
  scheme مختلف (relative↔absolute روی دو property مختلف) بود که هرگز
  انیمیشن نمی‌شد؛ اکنون property یکسان است و پنجرهٔ بزرگ‌شونده هم نرم
  برمی‌گرداند.

### تنظیمِ ظاهرِ دکمه‌های title bar برگشت (sakura / mac)

- `window_control_style` (فیلدِ ماندگار، از v0.9.34 بی‌استفاده) دوباره
  یک تنظیمِ واقعی شد: `flower` (ساکورایِ ✿، دیفالتِ دست‌نخورده) و
  `mac` (رنگ‌پاشِ traffic-light). ردیفِ «سبک کنترل‌ها» در Settings →
  Theme & surfaces (برچسب‌های ترجمه‌شدهٔ «ساکورا (✿)» / «مک»).
- پاشِ mac فقط رنگ است: همان hit targetهای ۲۱px، همان فاصلهٔ ۸px، همان
  جعبهٔ dock و همان ترتیب/آینه — دایره‌های #ff5f57/#febc2e/#28c840 با
  نشانه‌های ×/−/+ (روشن با hover، پنهان پیش از آن)؛ مقدارهای legacy
  (square/round/classic/custom و rainbow) طبق بلوپرینت روی flower
  نرمال می‌شوند و تستِ درون‌فایلیِ جدید این را قفل کرد.
- اندازه و شکلِ جزیره‌ها و خودِ دکمه‌ها قفل است (مطمئن‌های گزارش
  میدانی): هیچ قانونِ هندسه‌ای تغییر نکرد؛ فقط بلوکِ `.style-mac`
  اضافه شد.

### اسکرولِ جزیره فقط با درگِ اسکرول‌بار خودش

- یک شنوندهٔ wheel در سطحِ document (نصبِ یک‌باره با document::eval،
  non-passive) هر چرخِ موس روی صندوق‌های اسکرولِ جزیره‌ها
  (`.region-scroll` — چهار جزیرهٔ network — و `.manage-item-list` —
  جزیره‌های manage در Settings) را preventDefault می‌کند و دلتا را
  مستقیم به `.page-viewport` (اسکرولرِ صفحهٔ محتوا) می‌رساند: چرخِ موس
  همه‌جا فقط صفحه را می‌چرخاند و هر جزیره فقط با درگِ thumb ریلِ خود
  (که v0.9.29 نقاشی‌اش کرد و همیشه draggable بود) اسکرول می‌شود. بقیهٔ
  اسکرولرها (دراپ‌داون‌ها، دیالوگ‌ها) دست‌نخورده‌اند.

### پیرویِ دوبارهٔ هر چهارتا جزیره از دکمهٔ pause

- علتِ باگ: resumeِ v0.9.32 سه پرچمِ ذخیره‌شدهٔ گروهِ دیگر را صفر می‌کرد
  تا «فقط یکی اسکن کند» — ولی آن سه جزیره برای همیشه paused می‌ماندند
  و بعد از سیکلِ بعدیِ pause هیچ‌کدام دیگر از دکمه پیروی نمی‌کردند.
- مدلِ جدید: علامتِ `unfrozen_groups` (چهار slot روی چهار گروه) +
  پرچمِ ذخیره‌شدهٔ دست‌نخورده. کلیک روی pillِ فریز‌شده فقط پرچمِ خودِ
  همان گروه را روشن و slotِ آن را set می‌کند و pauseِ global سرِ جایش
  می‌ماند — همان یک جزیره با cadenceِ خودش (اسکنِ فقط providerهای
  خودش از طریق `effective_scan_flags`) اسکن می‌کند و سه‌تای دیگر دقیقاً
  frozen دیده می‌شوند. هر toggleِ global (دکمه یا Ctrl+Space — در هر دو
  مسیر) همهٔ slotها را پاک می‌کند و هر جزیره به پرچمِ خودش برمی‌گردد:
  هر چهارتا دوباره از master پیروی می‌کنند.
- `start_scan` پرچم‌های effective را حمل می‌کند (گاردِ pause آن
  unfreeze را می‌فهمد؛ retention ردیف‌ها همچنان همهٔ ردیف‌ها را نگه
  می‌دارد)؛ Refreshِ دستی همان sweepِ کاملِ قبلی (پرچم‌های plain) است.

### تست و تأیید

- قراردادِ v0.9.45 در تستِ جدید
  `v0945_full_hide_reveal_rearm_above_cloud_slide_skins_island_wheels_and_pause`
  (gui_contracts.rs) قفل شد: arming + re-arm + گاردِ grace، z-indexهای
  جدیدِ لاین/دکمه، قانونِ جدیدِ اسلایدِ narrow (و نبودِ parkِ قدیمی)،
  اسکین‌های flower/mac (validate + ردیفِ Settings + گلیف‌ها + بلوکِ
  CSS + i18n)، شنوندهٔ wheel + ماندگاریِ thumbها، و کلِ ماشینِ pause
  (slotها، effective/plain flags، پاک‌شدن در هر دو مسیرِ global،
  نبودِ صفرکردنِ پرچم‌های دیگر، gateهای scheduler و start_scan).
- تستِ درون‌فایلیِ
  `window_control_style_accepts_mac_and_normalises_every_legacy_value`
  (settings.rs) مقدارهای مجاز را قفل کرد.
- قراردادهای قدیمیِ v0934/v0935/v0938/v0939 (گلیف‌های span، z-indexِ
  لاین، mountِ dock با پارامترِ جدید، قانونِ narrow، فرمولِ peeking) با
  کدِ جدید هم‌گام شدند؛ کلِ باتری سبز ماند (core 316، GUI 16، TUI 148،
  launcher 5) و کامپایل در هر سه پروفایل بدونِ هشدار ماند.


## 0.9.44 (اصلاح‌های میدانی) — تمِ Solar Fury؛ دستی-هایدِ ابری؛ دکمهٔ highlight؛ کفِ افقیِ ۷۰۰px؛ جفت‌شدنِ جزیره‌ها با ۶۰٪ صفحه؛ جابه‌جایی scan و دراپ‌داون

گزارش میدانیِ v0.9.44: «اسم تم anta baka رو عوض کن به Solar Fury — فقط اسم،
رنگ‌ها رو عوض نکن. وقتی دکمهٔ hide sidebar زده شد دستی، سایدبار همون حالتِ
ابریِ auto-hide رو بگیره و محتوا اندازش رو عوض نکنه. خودِ دکمه هم وقتی فعال
میشه رنگش عوض بشه — پس‌زمینه به رنگ highlight و علامت داخلش به یه رنگ دیگه.
برای افقی هم یه محدودیتِ اندازه بزار. جزیره‌های دوتایی وقتی پنجره بزرگ‌تر از
۶۰ درصدِ صفحه بود دوتایی نشون داده بشن، کمتر تکی. و توی هر چهارتا جزیرهٔ
network جای دکمهٔ scanning و دراپ‌داون عوض بشه — scan سمت چپ، دراپ‌داون سمت
راست» — شش کار.

### تمِ «Anta Baka» به «Solar Fury» تغییر نام یافت (فقط اسم)

- کاتالوگ: `solar-fury` / "Solar Fury" (قبلاً `anta-baka` / "Anta Baka") —
  پالتِ هشت‌نقشی بایت‌به‌بایت همان است (رنگ‌ها دست نخوردند). نامِ فارسی:
  «خشم خورشید» (قبلاً «آنتا باکا»).
- بلوپرینت (جدولِ تم‌ها) هم‌گام شد؛ مهاجرتِ schema ۷ هر `theme =
  "anta-baka"` ذخیره‌شده — دیفالت یا انتخابِ آگاهانه — را رویِ `solar-fury`
  می‌نویسد تا هیچ‌کس پالتِ انتخابی‌اش را از دست ندهد (این rename است، نه
  تعویضِ دیفالت مثلِ schema ۶).

### دستی-هایدِ سایدبار همان حالتِ ابریِ auto-hide را گرفت

- پنلِ جمع‌شده (کلیکِ دستی رویِ دکمه) حالا دقیقاً همان رژیمِ ابرِ شناورِ
  پنجرهٔ باریک است: `position: absolute` بیرون از جریان، ارتفاعِ کاملِ شناور،
  z-index 58، پارکِ بیرونِ لبهٔ inline-start و clip با app-shell. محتوا برای
  تمامِ مدتِ hidden بودن کلِ پنجره را می‌گیرد و اندازه‌اش دیگر عوض نمی‌شود —
  peek (hover رویِ درز) ابر را به‌عنوانِ overlay رویِ محتوای در حالِ اجرا
  برمی‌گرداند، دقیقاً مثلِ رژیمِ باریک (قبلاً peek پنل را به جریان برمی‌گرداند
  و محتوا دوباره squeeze می‌شد).
- انیمیشن همانِ قبلی است: اسلاید رویِ `margin-inline-start` می‌ماند (لنگرِ
  مشترکِ `inset-inline-start: 0` جابه‌جاییِ جریان↔ابر را پیوسته می‌کند و
  منحنیِ .34s پنل را بیرون و برگرد داخل می‌برد).

### دکمهٔ hide sidebar در حالتِ فعال روشن شد

- وقتی سایدبار hidden است دکمه خانوادهٔ highlightِ active-nav را می‌پوشد:
  پس‌زمینه `--selected` (همان highlight فعلی)، علامتِ داخل `--secondary`،
  و border با تینتِ primary — دکمه حالا مشخص‌تر نشان می‌دهد که پنل پنهان است.
  لندمارکِ disable‌شدهٔ رژیمِ باریک کم‌رنگ می‌ماند (گاردِ `:not(:disabled)`).

### کفِ افقیِ پنجره (۷۰۰px) — مثلِ کفِ عمودی

- `.app-shell { min-width: 700px }` به WebView حداقلِ محتوایی می‌دهد که
  toolkitها به‌عنوانِ کفِ resize پنجره گزارش می‌کنند — همان عددی که hintِ
  tao (LogicalSize 700×460) از قبل حمل می‌کند؛ عرض حالا مثلِ ارتفاع (۴۶۰)
  نگه داشته می‌شود. اگر WM باز هم اجازه داد، شل همان layoutِ ۷۰۰px را نگه
  می‌دارد و به‌جایِ له‌شدنِ رابط، در لبه clip می‌شود.

### جفت‌شدنِ جزیره‌های dashboard با ۶۰٪ «صفحه»

- واچرِ دومِ resize گزارش می‌دهد که آیا `window.innerWidth` به ۶۰٪
  `screen.width` می‌رسد: در/بالاتر از آن چهار جزیرهٔ network دوتایی‌دوتایی؛
  زیرِ آن تکی و زیرِ هم (کلاسِ body: `dashboard-single`). قانونِ ثابتِ
  ≤880px (تقریباً نصفِ یک نمایشگرِ ۱۹۲۰) بازنشسته شد — قاعدهٔ جدید مثلِ خودِ
  گزارش میدانی «صفحه» را دنبال می‌کند نه یک پیکسلِ ثابت را.

### جای دکمه‌های سرجزیره در هر چهار جزیرهٔ network عوض شد

- `ScanToggle` (قرصِ scanning/paused) حالا سمتِ inline-start (چپ در LTR) و
- `PrefixIslandSelect` (دراپ‌داونِ پریفیکس) سمتِ inline-end (راست در LTR) —
  مثلِ همهٔ ردیف‌های action، با جهتِ زبانِ رابط mirror می‌شود.

### تست و تأیید

- قراردادِ v0.9.44 در تستِ جدید
  `v0944_solar_fury_manual_cloud_highlighted_toggle_floor_pairing_and_scan_swap`
  (gui_contracts.rs) قفل شد: rename کامل (کاتالوگ + فارسی + بلوپرینت + schema
  ۷) با پالتِ بایت‌به‌بایت، رژیمِ ابریِ دستی + peekِ overlay، استایلِ active
  دکمه، کفِ ۷۰۰px (CSS + tao hint)، واچرِ ۶۰٪ صفحه + نبودِ قانونِ ۸۸۰، و
  ترتیبِ scan قبل از دراپ‌داون در هر چهار جزیره.
- تستِ درون‌فایلیِ `schema_seven_renames_anta_baka_onto_solar_fury`
  (settings.rs) مهاجرتِ rename و پالتِ دست‌نخورده را قفل کرد.
- قراردادهای قدیمیِ v0931/v0935/v0939 (متنِ قانونِ collapse) و v0942
  (schema_version: 7) هم‌گامِ کد شدند؛ کلِ باتری سبز ماند.

## 0.9.43 (اصلاح‌های میدانی) — آیکون جدیدِ برنامه؛ صفرِ هشدار در کامپایل

گزارش میدانیِ v0.9.43: «ایکون برنامه رو با این ایکونی که فرستادم عوض کن توی
پروژه، ایکون قبلی هم پاک کن — به نظرم این قشنگ‌تره. یه سری ارور و باگ هم
هست توی کامپلای، اینارو هم درست کن ببین مشکل چیه» — دو کار: تعویضِ تک‌آیکونِ
محصول و پاک‌سازیِ چهار هشدارِ کامپایل، بدون هیچ تغییری در رفتار.

### آیکون جدید — همان «یک آیکون همه‌جا» ولی با نقشِ جدید

- آیکون جدید (کرهٔ خطیِ بنفش با حلقهٔ مدار و شکوفهٔ ساکورا؛ زیرنویسِ
  «Sakura / NETSCOPE») جایگزینِ `assets/icon.png` شد و فایلِ قبلی outright
  حذف شد (جایگزینی، نه افزودنِ کنار) — همان ۱۰۲۴×۱۰۲۴ PNG، پس هیچ چیزِ
  پایین‌دستی تغییر نکرد.
- چون زنجیرهٔ «یک آیکون همه‌جا» (v0.9.12) دست‌نخورده ماند، این یک فایل
  به‌تنهایی آیکونِ پنجره/تسک‌بار، آیکونِ برند در صفحهٔ About، آیکونِ
  desktop-entry و آیکونِ AppImage را هم‌زمان عوض می‌کند — build اسکریپت‌های
  core و GUI همان بایت‌ها را embed می‌کنند.

### چهار هشدارِ کامپایل صفر شد (بدونِ هیچ تغییری در رفتار)

- `unused_mut` روی `window_narrow` (app/mod.rs): سیگنال در رندر فقط
  خوانده می‌شود و فقط کپیِ خودِ واچر در future مقدارش را set می‌کند —
  `mut` زاید حذف شد؛ `sidebar_pinned_narrow` mut ماند چون واقعاً set
  می‌شود.
- فیلدِ مردهٔ `glow` در `PetalMotion` (petals.rs): رسمِ باقی‌مانده از
  پروتوتایپِ v0.9.40 — گلویِ واقعیِ رندر مالِ پالته است (پنج سایهٔ ثابت)،
  پس فیلد و drawِ آن حذف شدند.
- متدِ مردهٔ `clear` روی `PetalEmitterState` (petals.rs): `set_mode(Off)` و
  گاردهای `advance` از قبل همان پاک‌سازی را انجام می‌دادند — متد حذف شد.
- متدهای مردهٔ `fill_string` / `glow_string` روی `PetalPalette`
  (petals.rs): تنها صداخوان‌شان تستِ dump ابزارِ پیش‌نمایش است، پس فقط با
  `#[cfg(test)]` کامپایل می‌شوند — بیلدهای عادی/ریلیس دیگر API مرده
  حمل نمی‌کنند.
- پاک‌سازیِ هم‌خانواده (رویِ toolchainهای جدید، cargo این‌ها را هم
  «unused dependency» اعلام می‌کند): dev-dependencyهای واقعاً بلااستفاده
  حذف شدند — `tempfile` و `png` از GUI، `tempfile` از TUI و launcher
  (تنها تست‌های core از tempfile استفاده می‌کنند و همان ماند؛ `png` که
  هیچ‌جای کار نمی‌کرد از workspace هم حذف شد). رفتار هیچ crateای تغییری
  نکرد.
- نتیجه: پروفایل‌های test و debug و release هر سه بدونِ هیچ هشداری
  کامپایل می‌شوند.

### تست و تأیید

- قراردادِ v0.9.43 در تستِ جدید
  `v0943_new_artwork_and_a_zero_warning_build` (gui_contracts.rs) قفل شد:
  هشِ FNV بایت‌های آیکون جدید (قفلِ همهٔ ظاهرها در یک assert)، زنجیرهٔ
  embed تک‌منبعی، نبودِ `mut` روی `window_narrow`، نبودِ فیلد/متدهای
  مرده و گاردهای `#[cfg(test)]`.
- ادعای قدیمیِ v0939 (رشتهٔ `let mut window_narrow`) هم‌گامِ کد شد.
- کلِ باتریِ تست‌ها (۲۳۰+ تستِ core، باتریِ petals، قراردادهای
  multi-frontend و TUI) سبز ماند؛ `cargo build` (بدونِ test) هم بدونِ
  هشدار.

## 0.9.42 (اصلاح‌های میدانی) — دکمهٔ سایدبار همیشه دیده می‌شود ولی در اوتو-هاید disable است؛ تم دیفالت Violet Purple؛ مرزِ اوتو-هاید ۹۰۰px

گزارش میدانیِ v0.9.42 (پیگیریِ v0.9.41): «خیلی خب کاملاً پرفکته — یه چندتا
چیز خیلی کوچیک نیازه اضافه کنیم و تغیر بدیم» — سه اصلاحِ ریز، بدون هیچ
تغییری در ناوبری، متن‌ها، دکمه‌های کنترل پنجره، Glassy یا TUI.

### دکمهٔ hide-sidebar دیگر غیب نمی‌شود — در رژیمِ باریک disable می‌شود

- سیاستِ v0.9.41 (لغوِ رندرِ دکمه در پنجرهٔ باریک) بازنشسته شد: دکمه در
  «هر» رژیمی رویِ درز رندر می‌شود، اما وقتی پنجره باریک است `disabled` است
  — کم‌رنگ (opacity .45 + saturate .6)، بدونِ hover/press، و کلیک رویش هیچ
  اتفاقی نمی‌اندازد؛ حلقهٔ pin/unpin دیگر هرگز در رژیمِ باریک چرخانده
  نمی‌شود (همان چرخه‌ای که در v0.9.41 باگ‌ساز بود).
- دلیلِ میدانی: وقتی سایدبار خودکار hide می‌شد و دکمه هم با آن غیب
  می‌شد، دیگر معلوم نبود موس را به کدام لبه باید برد تا سایدبار دوباره
  دیده شود. حالا خودِ دکمهٔ disable‌شده نشانگرِ همان لبه است: hover رویِ
  لاینِ تمام‌قد سرِ جایش کار می‌کند و ابرِ شناور همان peek قدیمی را باز
  می‌کند — چون دکمه فرزندِ لاین است، hover رویِ خودش هم همان hoverِ لاین
  است.
- با بزرگ‌شدنِ پنجره (بالای ۹۰۰px) دکمه همان لحظه دوباره live می‌شود و
  ریتمِ عادیِ collect در پنجرهٔ پهنا (دکمه در هر دو حالتِ باز/بسته) دست‌
  نخورده ادامه می‌یابد. استایلِ disable با بقیهٔ کنترل‌های disabled برنامه
  هم‌خانواده شد (`:hover:not(:disabled)` / `:active:not(:disabled)`).

### تمِ دیفالت برنامه Violet Purple شد («رز عروسی دیفالتِ خوبی نیست»)

- `Settings::default()` حالا `violet-purple` را شپ می‌کند (پیش از این
  `crystal-rose` بود که نامِ نمایشی‌اش "Wedding Rose" است) — fallbackِ
  canonical رزولور هم از قبل violet-purple بود.
- مهاجرتِ schema ۶: فایلِ تنظیماتِ موجود با theme = "crystal-rose" (مقدارِ
  کارخانه‌ایِ دست‌نخورده، نه انتخابِ آگاهانه) رویِ دیفالتِ جدید بازنویسی
  می‌شود؛ هر تمِ دیگری که کاربر صریحاً انتخاب کرده باشد دست‌نخورده
  می‌ماند و Wedding Rose همچنان در کاتالوگ می‌ماند برای هرکسی که بخواهدش
  برگرداند.

### مرزِ اوتو-هاید از ۱۰۸۰px به ۹۰۰px آمد («یکم زود hide می‌شود»)

- گزارشِ میدانی: در v0.9.41 سایدبار حتی وقتی پنجره به ۵۰ درصدِ نمایشگرِ
  معمولی (۱۹۲۰px) می‌رسید هم hide می‌شد. واچرِ WebView حالا زیرِ ۹۰۰px
  گزارش می‌دهد — پنل در پنجره‌های کوچیک‌تر از قبل هم همچنان دیده می‌شود و
  فقط زیرِ ۹۰۰px واردِ اوتو-هاید می‌شود.
- سیاستِ دوحالته (عرضِ همیشه-۲۵۰px، بدونِ حالتِ باریک‌تر — v0.9.41)
  دست‌نخورده ماند؛ بلوکِ @media (max-width: 1080px) هم به‌عنوان فشرده‌سازیِ
  content-side سرِ جایش ماند (فقط کامنت‌های CSS هم‌گامِ مرزِ جدید شدند).

### تست و تأیید

- قراردادهای v0.9.42 در تستِ جدید
  `v0942_disabled_toggle_landmark_violet_default_and_900px_boundary`
  (gui_contracts.rs) قفل شدند: رندرِ بی‌قیدِ دکمه + `disabled:
  window_narrow_now`، استایل‌های disable، دیفالتِ violet-purple + مهاجرتِ
  schema ۶ + ماندگاریِ Wedding Rose در کاتالوگ، واچرِ ۹۰۰px (و نبودِ
  ۱۰۸۰/۸۸۰).
- تست‌های v0939/v0941 هم‌گامِ سیاستِ جدید شدند (واچرِ ۹۰۰، دکمهٔ همیشه-
  رندرِ disable).
- تستِ درون‌فایلیِ `schema_six_migrates_the_default_theme_onto_violet_purple`
  (settings.rs) مهاجرتِ تم را قفل کرد؛ باتریِ petals و قراردادِ v0.9.40
  دست‌نخورده سبز ماندند.

## 0.9.41 (اصلاح‌های میدانی) — ریزش از تغییرِ اندازه جان سالم به‌در می‌برد؛ دکمه با سایدبارِ پنهان غیب می‌شود؛ حالتِ باریک‌تر حذف و اوتو-هاید مستقیم

گزارش میدانیِ v0.9.41 (پیگیریِ v0.9.40): «خیلی خب عالی پیاده‌سازی شده،
حالا یه سری تغیرات ریز بکن» — سه اصلاح رویِ جزیرهٔ سه‌لایه و ریزشِ
شکوفه‌ها، بدون هیچ تغییری در ناوبری، متن‌ها، تم یا TUI.

### تغییرِ اندازهٔ پنجره دیگر انیمیشن را ریست نمی‌کند

- سیاستِ v0.9.40 (بی‌اعتبارسازی و پاک‌سازیِ مسیرها هنگامِ resize) کاملاً
  بازنشسته شد: `set_geometry` حالا فقط اندازه‌گیریِ تازه را ذخیره می‌کند و
  هرگز به جمعیتِ در حالِ پرواز دست نمی‌زند — نه تشخیصِ تغییر، نه پاک‌سازی.
- هر شکوفه از لحظهٔ تولد کلِ مسیرش را «می‌داند» (`PetalMotion` تغییرناپذیر:
  نقطهٔ تولد، نقطهٔ فرود، هر دو نقطهٔ کنترل، منحنیِ زمان‌بندی و مدت) — پس
  با هر تغییرِ اندازهٔ پنجره در پروازش ادامه می‌دهد و در مقصدِ خودش
  محو می‌شود؛ فقط تولدهای بعدی با هندسهٔ تازه محاسبه می‌شوند و جریان به‌آرامی
  رویِ اندازهٔ جدید همگرا می‌شود.
- قاعدهٔ پارکِ تمیزِ جزیرهٔ بی‌معنا (<۱۲۰×۲۴۰) دست‌نخورده ماند؛ پنجرهٔ
  پنهان/کمینه‌شده و سایدبارِ خارج‌شده از صفحه همچنان ساعت را فریز می‌کنند
  تا پنل وسطِ پرواز از سر گرفته شود.
- تستِ درون‌فایلی به
  `resizes_keep_the_flying_population_and_only_new_spawns_ride_the_fresh_geometry`
  بازنویسی شد: بازمانده‌ها نقطهٔ فرودِ دقیقِ خودشان را از قبل و بعدِ resize
  حفظ می‌کنند، تولدهای پس از resize داخلِ باندِ پایینِ هندسهٔ تازه فرود
  می‌آیند.

### دکمهٔ مخفی‌کردن سایدبار همراهِ اوتو-هاید غیب می‌شود («باعث چندتا باگ می‌شد»)

- وقتی پنجره کوچک می‌شود و سایدبار خودکار hide می‌شود، دکمهٔ toggle رویِ
  درز دیگر اصلاً رندر نمی‌شود (قبلاً می‌ماند: نصف پشتِ ابرِ شناور گیر
  می‌کرد و چرخهٔ pin/unpin چیدمان را به‌هم می‌ریخت).
- لاینِ hover تمام‌قد سرِ جایش می‌ماند: نزدیکِ لبهٔ inline-start پنجره،
  ابر همان peek قدیمی را باز می‌کند — سایدبار در پنجرهٔ کوچک یک revealِ
  hover ساده است.
- با بزرگ‌شدنِ پنجره (بالای ۱۰۸۰px) دکمه برمی‌گردد و ریتمِ عادیِ collect
  در پنجرهٔ پهنا (دکمه در هر دو حالتِ باز/بسته دیده می‌شود) دست‌نخورده
  ادامه می‌یابد.

### حالتِ «نازک‌تر» برای همیشه حذف شد — اوتو-هاید مستقیم («کامل پاکش کن»)

- نردبانِ افقیِ سه‌حالته (۲۵۰px پیش‌فرض / ۱۹۰px باریک‌تر ≤۱۰۸۰px /
  اوتو-هاید ≤۸۸۰px) دو حالت شد: سایدبار در هر اندازهٔ پنجره عرضِ کاملِ
  ۲۵۰px را دارد و فقط عمودی تغییر اندازه می‌دهد.
- مرزِ رژیمِ باریک از ۸۸۰px به ۱۰۸۰px آمد — همان جایی که گامِ ۱۹۰px
  فعال می‌شد: به‌جای باریک‌شدن، پنل مستقیم واردِ اوتو-هاید می‌شود (ابرِ
  شناورِ peek/pin هم همان ۲۵۰px را دارد).
- `--sidebar-width` فقط یک مقدار دارد؛ `PetalGeometry::ISLAND_WIDTH`
  (۲۵۰) جایگزینِ گامِ ≤۱۰۸۰px در مدلِ هندسه شد و `_viewport_w` عمداً
  بی‌استفاده ماند.

### تست و تأیید

- قراردادهای v0.9.41 در تستِ جدید
  `v0941_petals_survive_resizes_toggle_hides_with_narrow_island`
  (gui_contracts.rs) قفل شدند: `set_geometry` هرگز جمعیت را پاک نمی‌کند،
  دکمهٔ toggle زیرِ گاردِ `if !window_narrow_now` غیر‌رندر می‌شود در حالی
  که handlerهای لاین می‌مانند، واچرِ ۱۰۸۰px، تک‌توکن بودنِ عرض، و
  `ISLAND_WIDTH`.
- تست‌های v0939/v0940 همگامِ سیاستِ جدید شدند (واچرِ ۱۰۸۰، حذفِ گامِ عرض،
  `from_window(_viewport_w…)`).
- باتریِ petals.rs با تستِ بازنویسی‌شدهٔ resize سبز ماند.

## 0.9.40 (ویژگی) — سایدبارِ سه‌لایه و ریزشِ طبیعیِ شکوفه‌های ساکورا در جزیره

گزارش میدانیِ v0.9.40: «حالا یه قابلیت ظاهری رو اضافه میکنیم که قشنگ‌تر
بشه سایدبار» — سایدبار حالا از سه لایهٔ مستقل ساخته می‌شود و در لایهٔ میانی،
شکوفه‌های ساکورا به‌صورت طبیعی از بالای جزیره داخل می‌بارند. کیفیتِ بصری،
لایه‌بندی، رفتارِ انیمیشن، تصادفی‌بودن و برش (clipping) از نمونهٔ تأییدشدهٔ
Sakura Theme Lab v16 بازتولید شده — به‌صورتِ «نتیجه»، نه پیاده‌سازیِ
مرورگری‌اش: همه‌چیز در Rust مالکیت دارد؛ هیچ JS، هیچ `document::eval`،
هیچ تایمرِ مرورگر و هیچ ResizeObserver. بدون هیچ تغییری در ناوبری، متن‌ها،
طراحیِ دکمه‌های کنترل پنجره، کاتالوگِ تم، کنترل‌های Glassy، TUI یا بقیهٔ
برنامه.

### معماریِ سه‌لایه (shell.rs)

- جزیرهٔ شناورِ سایدبار حالا سه لایهٔ مستقل با یک مسئولیتِ روشن است که
  دقیقاً همان ناحیه را اشغال می‌کنند و یک هندسهٔ گردِ یکسان دارند —
  بدون هیچ جداکنندهٔ افقیِ قابل‌مشاهده: تقسیم، معماری است و فقط در
  سلسلهٔ کامپوننت‌ها و ترتیبِ رندر زندگی می‌کند.
- لایهٔ ۱ (`SidebarBackgroundLayer` → `.sidebar-background-layer`، z 0):
  خودِ سطحِ جزیره — پرشوارِ `--island`، رینِ برجستهٔ ۳px، گوشه‌های
  squircle، سایهٔ بیرونی و هایلایتِ داخلی؛ کاملاً تزئینی با
  `pointer-events: none` — هرگز ورودی نمی‌گیرد. `.sidebar` فقط هندسه
  (عرض، مارجین‌های شناوری، اسلایدِ collect/peek) را نگه می‌دارد.
- لایهٔ ۲ (`SidebarMidgroundLayer` → `.sidebar-midground-layer`، z 1):
  انیمیشنِ شکوفه‌ها؛ تنها سطحِ برنده در برنامه: `inset:
  var(--sidebar-rim)` با `overflow: hidden` و `border-radius:
  calc(radius − rim)` — منحنیِ درونیِ جزیره — پس هیچ شکوفه/گلو/سایه‌ای
  بیرون از جزیره یا روی رین دیده نمی‌شود و شکوفه‌ای که بالای لبه
  متولد می‌شود تا وقتی وارد ناحیهٔ دیدنی نشود کاملاً نامرئی می‌ماند.
  خودِ پوسته هیچ برشِ سراسری ندارد تا tooltipها و منوهای شناورِ
  لایهٔ جلویی هرگز بریده نشوند.
- لایهٔ ۳ (`SidebarForegroundLayer` → `.sidebar-foreground-layer`، z 2):
  کلِ رابطِ واقعی — داکِ کنترل پنجره، ذره‌بینِ جستجو، ردیفِ کروم،
  ناوبری و فوتر — با همان مختصاتِ دقیقِ v0.9.39 (هر دو لایه با inset
  رین، پس مختصاتِ فرزندانِ absolute-positioned پیکسل‌به‌پیکسل حفظ
  شد)؛ همیشه بالایِ شکوفه‌ها، و شکوفه‌ها با `pointer-events: none`
  هیچ‌وقت متن یا دکمه‌ای را نمی‌پوشانند و هیچ کلیکی را نمی‌خورند.

### حرکتِ طبیعی (ui/petals.rs — مدلِ کاملاً Rust)

- هر شکوفه پیکربندیِ حرکتِ تغییرناپذیرِ خودش را دارد (`PetalMotion`):
  نقطهٔ تولد در باندِ منبعِ بالاراست (۵۸٪–۹۸٫۵٪ عرض) با Y منفیِ
  ۸–۷۲px بالایِ لبه (مقیاس‌شده با ارتفاعِ واقعی) — ۱۰۰٪ نامرئی تا
  ورود؛ انتخابِ لاینِ فرود با احتمال‌های چپ ۴۴٪ / راست ۴۴٪ / وسط ۱۲٪
  (احتمال، نه سهمیه) و مختصاتِ تصادفیِ داخلِ لاین که گوشه‌های گردِ
  پایین را رعایت می‌کند؛ بزیهِ مکعبیِ خودش با دو نقطهٔ کنترلِ مستقلِ
  جهت‌آگاه (فرودِ پایین‌چپ به چپ می‌رود، پایین‌راست به راست) با
  جیترِ کراندار و clamp؛ یکی از شش پروفایلِ زمان‌بندی (خطی، ease-in،
  ease-out، ease-in-out، soft-sine، driftِ مدوله)؛ چرخشِ امضایی
  (-۹۰°…+۹۰° اولیه + ۹۵°–۲۸۵° اسپینِ جهت‌دار + فلاپِ ۹°–۲۸°)؛ سویِ
  افقیِ هم‌پوشان (۷–۳۱px) با موجِ عمودیِ ضعیف‌تر؛ پاکتِ اندازهٔ
  مهارشده (کوچک‌تر در ورود، طبیعی در پرواز، کمی جمع‌شونده در فرود)؛
  قوسِ شفافیت که در ۷٫۵٪–۱۶٪ اول fade-in می‌شود، تا ۸۸٪ نزدیک پیک
  (۰٫۵۲–۰٫۸۸) می‌ماند و از ۸۸٪ دنبالهٔ مربعیِ آغازِ ملایم تا محوِ
  قاطع در مقصدِ خودش می‌نشیند. پرواز ۸٫۵–۱۵ ثانیه به انتخابِ هر
  شکوفه.
- پنج رنگِ شکوفه از توکن‌های تمِ رزولوشده (Primary/Secondary/Label)
  مشتق می‌شود (`mix`های درون‌کریتی) — بدون هیچ hardcode رنگی per-theme
  و بدون شاخهٔ نامِ تم؛ گلوِ ظریفِ text-shadow با همان رنگ. گلیف `✿`
  (U+273F) — همان فلورتی که داکِ کنترل پنجره می‌راند.
- برنامه‌ریزیِ ریزش: حداکثر ۱۸ شکوفهٔ هم‌زمان، فاصلهٔ ۶۲۰–۱۴۲۰ms با
  ۱۷٪ احتمالِ مکثِ آرامِ اضافه (۸۰۰–۲۱۰۰ms) — جریانی که گاهی متراکم‌تر
  و گاهی آرام‌تر است، هرگز حلقه‌ی ثابت و تکراری نیست.

### مالکیتِ کاملِ Rust و چرخهٔ حیات

- RNG اختصاصیِ `PetalRng` (xoshiro256** با seedِ splitmix64) — در
  تولید از آنتروپی (نانو‌ثانیه + pid + شمارندهٔ اتمی)، در تست‌ها با
  `with_seed` قطعی؛ بدون هیچ وابستگیِ جدیدی به workspace.
- `PetalGeometry` همهٔ هندسه را از پنجرهٔ واقعی می‌گیرد: هر تیک،
  `inner_size` و `scale_factor`ِ پنجرهٔ tao را می‌خواند (اندازه‌گیریِ
  سمتِ Rust، بدون DOM) و ارتفاعِ محلی را با نگاشتِ zoom-آزمایش‌شده
  (viewport ÷ مقیاس − دو گپِ شناوری) و عرض را با گامِ ≤۱۰۸۰px می‌سازد؛
  تغییرِ معنادار (resize، گامِ عرض، مقیاس UI) مسیرهای قدیمی را
  بی‌اعتبار می‌کند و جمعیت دوباره ساخته می‌شود؛ جزیرهٔ خیلی کوچک
  (<۱۲۰×۲۴۰) فرستنده را تمیز پارک می‌کند.
- `SidebarPetalEmitter` یک حلقهٔ tick کران‌دار برای کلِ سایدبار اجرا
  می‌کند (~۳۰ بار در ثانیه وقتی شکوفه‌ها در پروازند، ~۸ بار در ثانیه
  در بیکاری) — نه یک تسکِ جداگانه برای هر شکوفه، نه حلقهٔ بی‌کران.
  کنترل از طریقِ mailboxِ غیر واکنشی (`Arc<Mutex<PetalControl>>`)
  جریان می‌یابد تا تغییرِ پراپ (تعویضِ ظاهر، peekِ hover، resize) هرگز
  حلقه را restart نکند و جمعیتِ در حالِ پرواز پاک نشود. تنها stateِ
  واکنشی، سیگنالِ frames است که فقط keyed spanهای همین کامپوننت را
  دوباره رندر می‌کند — نه کلِ برنامه را.
- قواعدِ توقف: پنجرهٔ مخفی/کمینه‌شده، جزیرهٔ خارج‌شده از صفحه (collectِ
  پهن و auto-hideِ باریک؛ peek/pin برمی‌گرداند)، حالتِ Off یا جزیرهٔ
  بی‌معنا ساعتِ فرستنده را فریز می‌کند — سنِ شکوفه‌ها پیش نمی‌رود و
  پنل وسطِ پرواز از سر گرفته می‌شود. حذفِ سایدبار، فرستنده را با خودش
  آزاد می‌کند و اثری باقی نمی‌گذارد.

### Reduced Motion و Off

- بدون هیچ سیستمِ تنظیماتِ جدیدی: از همان Appearance موجود
  (`animation_level` + `reduced_motion`) و ترجیحِ سیستم استفاده می‌کند —
  آداپترِ `system_prefers_reduced_motion` در `platform` (GNOME:
  enable-animations؛ KDE: AnimationDurationFactor=۰). overrideِ صریحِ
  کاربر → Off (توقف و پاک‌سازیِ کامل)؛ level=off → Off؛
  level=reduced یا ترجیحِ سیستم → پروفایلِ آرام‌تر (حداکثر ۶ شکوفه،
  ۲۶۰۰–۴۱۰۰ms، پرواز ۱۲٫۵–۱۸٫۵s، ۵۸٪ سوی).

### تست و تأیید

- قراردادهای v0.9.40 در تستِ جدید
  `v0940_three_layer_sidebar_falling_blossoms` (gui_contracts.rs) قفل
  شدند: سه لایه و ترتیبِ رندر، تنها بودنِ برشِ لایهٔ میانی، پارامترهای
  مرجعِ حرکت/زمان‌بندی/برنامه‌ریزی، پیکربندیِ mailbox، قواعدِ توقف،
  مالکیتِ Rust و ممنوعیتِ مسیرِ مرورگری (بدون `document::eval`,
  `setInterval`, `ResizeObserver`, `Math.random` در مسیرِ شکوفه‌ها).
- باتریِ تستِ درون‌فایلی petals.rs: ۱۲ تست — باندِ نامرئیِ تولد،
  توزیعِ ۴۴/۴۴/۱۲ روی ۶۰۰ نمونه با تلورانسِ آماری، پیوستگی و
  جهت‌آگاهیِ بزیه، تنوعِ چرخش/زمان‌بندی/اندازه/رنگ، شفافیتِ قابل‌مشاهده
  تا ۸۸٪ و محوِ دیرهنگام، سقفِ جمعیت و پاک‌سازی، بی‌اعتبارسازیِ
  هندسه، پروفایلِ آرام‌تر و قطعیتِ RNG.
- `cargo test --workspace` — ۴۸۵ تست سبز (هسته ۳۰۸ + GUI ۱۶ + TUI ۱۵۳
  + launcher ۸)؛ `cargo build --locked --release` سه باینری را سبز
  ساخت.
- تأیید بصری با پیش‌نمایش‌های DOM واقعی
  (`scripts/preview/build_v0940_previews.py` + `v0940_screenshot.py`)
  با Playwright: بررسیِ لایه‌بندی z 0/1/2، برشِ منحنیِ لایهٔ میانی
  (شکوفه‌های بالای لبه نامرئی)، پشتِ محتوا بودنِ شکوفه‌ها، توزیعِ
  فرود و اسکرین‌شات‌های RTL/LTR/روشن + حالتِ آرام.

## 0.9.39 (اصلاح‌های میدانی) — دکمه‌های کوچک‌تر؛ جابه‌جاییِ کمینه/بیشینه؛ حذفِ ریلِ آیکونی؛ ابرِ شناورِ پنجرهٔ کوچک

گزارش میدانی v0.9.39 (پیگیریِ v0.9.38): «خیلی خب الان خیلی خوبه» — دو
اصلاحِ پایانیِ تایتل‌بار و بازطراحیِ کاملِ رفتارِ سایدبار در پنجره‌های
خیلی کوچک، بدون هیچ تغییری در ناوبری، متن‌ها یا بقیهٔ رابط.

### دکمه‌های تایتل‌بار ۲۵٪ کوچک‌تر شدند («خودِ دکمه‌ها خیلی بزرگن»)

- هدفِ کلیک از ۲۸px به ۲۱px آمد (دقیقاً ۰.۷۵×)، جوهرِ گلِ ✿ از ۲۴px به
  ۱۸px، و گپِ ردیف از ۱۰px به ۸px. جعبهٔ داک هم‌گام کوچک شد: ~۱۰۴×۳۸
  (توکن‌های `--window-dock-width/height`) و گوشهٔ داخلیِ دیوارها از ۱۳px
  به ۱۱px — همان نسبتِ منحنی روی جعبهٔ کوتاه‌تر. توکن‌های رنگ، tooltipها
  و hover/pressed دست‌نخورده ماندند؛ ذره‌بینِ روبه‌روی داک هم به
  اندازهٔ خودش (۲۸px) در همان گوشه ماند.

### جایشِ کمینه و بیشینه عوض شد («مینیمایز رو با مکسیمایز عوض کن»)

- ترتیبِ DOM اکنون close → maximise → minimise است؛ در انگلیسی ردیف
  قرمز، سبز، زرد از چپ به راست خوانده می‌شود و در فارسی آینه: زرد،
  سبز، قرمز — قرمزِ بستن در هر دو زبان سمتِ پنجره. ترتیبِ آینه‌شونده با
  زبان (v0.9.38) دست‌نخورده ماند.

### ریلِ آیکونیِ ≤۸۸۰px برای همیشه حذف شد («این رو کامل پاک کن»)

- حالتِ کوچک‌شوندهٔ سایدبار (حذفِ متن‌ها و نشون دادنِ فقط آیکون‌ها) در
  کل حذف شد: نه عرضِ ریلِ داک‌پهنا، نه پنهان‌کردنِ `.nav-label`، نه
  وسط‌چینیِ آیتم‌ها، نه پرکردنِ بالای جزیره توسطِ داک، نه ذره‌بینِ زیرِ
  داک. در مدیاکوئریِ ≤۸۸۰px فقط قواعدِ سمتِ محتوا ماندند (نمایشِ
  تایتل‌بارِ بالایی و ستونِ تکِ داشبورد). پنل در هر عرضی همان عرضِ
  پلهٔ ≤۱۰۸۰px (۱۹۰px، با متن‌ها) را می‌گیرد.

### پنجرهٔ خیلی کوچک: خودکار hide sidebar؛ ابرِ شناور بدون تغییرِ اندازهٔ محتوا

- پوستهٔ اپ یک ناظرِ تغییرِ اندازهٔ WebView را نصب کرد
  (`window.innerWidth <= 880` — همان جایی که ریلِ آیکونی قبلاً فعال
  می‌شد) و پرچمِ `window_narrow` را می‌چرخاند؛ کلاسِ `.sidebar-narrow`
  روی بدنه می‌نشیند.
- پنل از جریان خارج می‌شود (`position: absolute`)، محتوا تمامِ پنجره
  را می‌گیرد و جزیره دقیقاً مثلِ slide-outِ تاگلِ جمع‌کردن بیرونِ لبهٔ
  inline-start پارک می‌کند (برشِ `overflow`ِ app-shell).
- در حالتِ کوچک، hover دیگر هرگز اندازهٔ محتوا را عوض نمی‌کند: پیک
  (و پین — کلیکِ تاگل در پنجرهٔ کوچک) جزیره را مثلِ «یه ابر» بالای
  محتوای در حالِ پخش برمی‌گرداند — همان انیمیشنِ .34s با همان
  cubic-bezier، این بار روی `inset-inline-start`، همان insetِ
  فاصلهٔ شناوری — و z-index ۵۸: بالاتر از لاینِ hover (۵۵)، پایین‌تر
  از لایه‌های مودال (۶۰+).
- ورود به رژیمِ کوچک پین را پاک می‌کند (خودکار hide sidebar)؛ خروج از
  آن stateِ خودِ کاربر را دست‌نخورده برمی‌گرداند. تاگل در پنجرهٔ
  کوچک ابر را پین/آن‌پین می‌کند و ترجیحِ پنجرهٔ بزرگ را هم‌گام با پین
  می‌گذارد. مکثِ پیک (۷۵۰ms) در هر دو رژیم یکسان کار می‌کند.

### تست و تأیید

- قراردادهای v0.9.39 در تستِ جدیدِ
  `v0939_smaller_buttons_swapped_pair_narrow_cloud_sidebar`
  ثبت شد؛ تست‌های v0.9.31–۰.۹.۳۸ به هندسه/رفتارِ جدید به‌روز شدند —
  همهٔ ادعاها با `scripts/contract_eval.py` سبز شدند (۷۹۷ ادعا).
- نسخهٔ workspace و Cargo.lock به ۰.۹.۳۹ رفت (هم‌گامی که
  `cargo test --locked` لازم دارد).
- تأیید بصری: پیش‌نمایش‌های DOM واقعیِ RTL/LTR/روشن + دو صحنهٔ
  پنجرهٔ کوچک (پنهان‌شده و ابرِ پیک‌شده روی محتوا)
  (`scripts/preview/build_v0939_previews.py` + `v0939_screenshot.py`)
  با Playwright: دکمه‌های ۲۱px، ترتیبِ قرمز/سبز/زرد در LTR و
  آینه‌اش در RTL، داکِ ۱۰۴×۳۸، و در پنجرهٔ ۸۶۰px: محتوای تمام-عرض،
  جزیرهٔ پیک‌شده به‌صورتِ overlay با `main-area` در عرضِ کاملِ پنجره.

## 0.9.38 (اصلاح‌های میدانی) — ترتیبِ آینه‌شونده با زبان؛ گردیِ کمتر؛ رینِ داک؛ گلِ ✿؛ فاصلهٔ تاگل

گزارش میدانی v0.9.38 (پیگیریِ v0.9.37): «خیلی خب الان خیلی خیلی بهتر
شده» — پنج اصلاحِ ریز روی جزیرهٔ سایدبار و داکِ کنترل پنجره، بدون هیچ
تغییری در ناوبری، متن‌ها یا بقیهٔ رابط.

### ترتیبِ دکمه‌های تایتل‌بار با زبان برعکس می‌شود («باید برعکس بشه
وقتی زبون فارسی میشه»)

- پینِ `direction: ltr` از ردیفِ دکمه‌ها حذف شد: ردیف حالا جهتِ رابط را
  از `dir`ِ ریشهٔ اپ‌شل به ارث می‌برد — در انگلیسی قرمز/زرد/سبز از چپ
  به راست، در فارسی آینه‌شده: سبز/زرد/قرمز از چپ به راست (دکمهٔ قرمزِ
  بستن در هر دو زبان سمتِ پنجره می‌نشیند). ترتیبِ DOM دست‌نخورده است؛
  فقط جهتِ رندر آینه می‌شود.

### گوشه‌های جزیرهٔ سایدبار گردتر از قبل کمتر شد («گوشه‌ها هنوز خیلی
گرده»)

- `--sidebar-island-radius` از ۲۶px به ۱۸px آمد — میانهٔ مقیاس بین
  ۱۳pxِ مربع‌نمای v0.9.36 و ۲۶pxِ خیلی‌گردِ v0.9.37. چون داکِ گوشه
  همان توکن را می‌خواند، منحنیِ گوشهٔ بیرونیِ داک هنوز روی منحنیِ
  داخلیِ رین سوار می‌ماند و جزیره و داک یک مقیاسِ منحنی می‌مانند.

### رینِ داک کشیده شد («برای اون بوردِر نکشیدی، پس انگار جزوی از این
جزیره نیست»)

- دو دیوارِ داخلیِ داک (دیوارهٔ inline-end و کف) از جداکنندهٔ ۱pxِ
  کم‌رنگِ window-chrome به خودِ رینِ جزیره رسیدند: ۳px با همان میکسِ
  ۷۰٪ِ ثانویهٔ روشن‌تر. حالا داک از هر چهار طرف رین دارد — رینِ جزیره
  روی دو لبهٔ flush می‌دود و رینِ خودش دو دیوارِ داخلی را می‌کشد — و
  کنده‌کاری‌شده در جزیره می‌خواند، نه یک تختهٔ روشنِ بی‌مرز رویش.
- سایزِ جعبه با دیوارهای پهن‌تر به ~۱۲۹×۴۵ رسید (توکن‌های
  `--window-dock-width/height` هم‌گام شدند؛ ریلِ ≤۸۸۰px هم خودکار
  پهن‌تر می‌شود و نفسِ ذره‌بینِ زیر داک در ریل از ۶px به ۴px آمد تا
  فاصلهٔ امنش از اولین آیتمِ ناوبری حفظ شود) و hover دیوارها را در
  همان خانوادهٔ رنگِ رین (۹۵٪) روشن‌تر می‌کند.

### ایکونِ دکمه‌ها گلِ ✿ شد («از اون گل چرت و پرت تغیر بده به این ✿»)

- SVGِ پنج‌پرترهٔ v0.9.34 بازنشسته شد؛ سه دکمه حالا گلیفِ متنیِ ✿
  (U+273F) را می‌خوانند — همان ایکونی که دکمه‌های تایتل‌بار قبل
  از v0.9.34 داشتند — با `currentColor` رنگ می‌گیرد (توکن‌های
  قرمز/زرد/سبز دست‌نخورده)، با ۲۴px (جوهرِ ~۱۸px) وسطِ هدفِ کلیکِ ۲۸px می‌نشیند و
  از فالبکِ فونتِ سیستم رندر می‌شود (فونت‌های همراهِ برنامه این
  کدپوینت را ندارند؛ همان مسیری که گلیفِ ✿ در TUI می‌رود).
- هدفِ کلیکِ ۲۸px، گپ‌های ۱۰px، tooltipها و حالت‌های hover/pressed
  بی‌هیچ تغییری ماندند.

### تاگلِ hide sidebar کمی پایین‌تر («تقریبا چسبیده به دکمهٔ سرچ»)

- تاگل از ۳۲px به ۴۶px زیرِ لبهٔ بالای جزیره آمد (فرمول:
  `calc(46px + var(--sidebar-float-gap))`): کفِ دکمهٔ ذره‌بین ۳۸px
  پایین‌تر است، پس حالا با یک نفسِ تمیزِ ~۸px از آن فاصله می‌گیرد —
  روی همان رینِ inline-end، آینه‌شونده با زبان مثل همیشه.

### تست و تأیید

- قراردادهای v0.9.38 در تستِ جدیدِ
  `v0938_rtl_row_mirror_glyffed_controls_rimmed_dock_lower_toggle`
  ثبت شد؛ تست‌های v0.9.34–۰.۹.۳۷ به هندسه/آیکونِ جدید به‌روز شدند —
  همهٔ ادعاها با `scripts/contract_eval.py` سبز شدند.
- نسخهٔ workspace و Cargo.lock به ۰.۹.۳۸ رفت (هم‌گامی که تعمیرِ
  v0.9.37 برای `cargo test --locked` لازم دارد).
- تأیید بصری: پیش‌نمایش‌های DOM واقعیِ RTL/LTR/روشن
  (`scripts/preview/build_v0938_previews.py` +
  `v0938_screenshot.py`) با Playwright: ترتیبِ آینه‌شوندهٔ گلیف‌ها در
  RTL (سبز، زرد، قرمز از چپ)، رین روی خودِ داک (نمونهٔ پیکسلی روی هر
  دو دیوارِ داخلی)، گوشهٔ ۱۸px، داکِ ۱۲۹×۴۵، و فاصلهٔ تمیزِ تاگل از
  ذره‌بین.

## 0.9.37 (اصلاح‌های میدانی) — داکِ وصل به هاشیهٔ جزیره؛ برگشتِ شیپِ قبلی؛ ذره‌بینِ روبه‌روی داک

گزارش میدانی v0.9.37 (پیگیریِ v0.9.36): «از رو عکسی هم که دادی می‌شه دید یکم
خراب‌کاری کردی» — سه اصلاح روی هندسهٔ داک و ذره‌بین، بدون هیچ تغییری در خودِ
سه دکمه، ناوبری، متن‌ها یا بقیهٔ رابط. به‌علاوهٔ یک تعمیرِ بیلد: نسخهٔ
ثابت‌نشدهٔ Cargo.lock که `cargo test --locked` را روی v0.9.36 می‌شکست.

### داکِ وصل‌شده به هاشیهٔ جزیره («انگار یه مربع رو گذاشتی روی جزیره»)

- آفست‌های `calc(-1 * var(--sidebar-rim))` از داک حذف شدند: داک با
  `top: 0; inset-inline-start: 0` به وجهِ داخلیِ رینِ ۳px می‌چسبد و رینِ
  روشنِ جزیره خودش روی دو لبهٔ flushِ داک می‌دود — داک کنده‌کاری‌شده
  «داخلِ» جزیره و «وصل به هاشیه‌های خودِ جزیرهٔ سایدبار» است، نه یک مربعِ
  چسبانده‌شده رویش. رینِ برجستهٔ v0.9.36 سرِ جایش ماند و حالا بی‌وقفه دور
  تا دورِ کلِ جزیره (شامل ناحیهٔ داک) می‌چرخد.
- سطحِ تم‌دارِ `--selected` (توکنِ فعال‌بودنِ ناوبری — خواستهٔ v0.9.36)
  و دیواره‌های ۱pxِ منطقی و سایهٔ داخلیِ ملایم، همه دست‌نخورده ماندند.

### برگشتِ اندازه و شیپِ قبلی داک («حالت قبلی قشنگ‌تر بود»)

- `--sidebar-island-radius` به ۲۶px برگشت (کاتِ v0.9.36 به ۱۳px جزیره و
  داک را مربع‌نما کرده بود): جزیره و داکِ گوشه دوباره یک مقیاسِ منحنی
  دارند و منحنیِ ۲۶pxِ گوشهٔ بیرونیِ داک روی منحنیِ داخلیِ رین سوار
  می‌شود — همان فرمِ تأییدشدهٔ v0.9.35 با رینِ برجسته. اندازهٔ خودِ داک
  (پدینگِ ۷px/۱۱px، سه گلِ ۲۸px با گپ‌های ۱۰px — جعبهٔ ~۱۲۷×۴۳) از اول
  تغییری نکرده بود و دست‌نخورده ماند.

### ذره‌بینِ روبه‌روی داک («رو به‌روی جزیرهٔ دکمه‌ها»)

- دکمهٔ ۲۸pxِ جستجو از کنارِ دیوارهٔ داک به گوشهٔ مقابلِ بالای جزیره رفت —
  `top: 7px` (هم‌ردیفِ گل‌ها، روی خطِ پدینگِ خودِ داک) و
  `inset-inline-end: 12px` (یک نفسِ ۱۲px از وجهِ داخلیِ رین): در انگلیسی
  گوشهٔ راستِ بالا روبه‌روی داکِ چپ، در فارسی گوشهٔ چپِ بالا روبه‌روی
  داکِ راست — با همان پراپ‌های منطقی، پس خودکار با زبان آینه می‌شود.
  `z-index: 57` آن را بالاتر از لینِ hover (۵۵) نگه می‌دارد تا کلیکش
  روی خودش بیفتد؛ از تاگلِ درز (که ۳۲px پایین‌تر روی رینِ inline-end
  سوار است) هم فاصلهٔ امن دارد. در ریلِ باریک (≤۸۸۰px) همان‌طور زیرِ داک
  و وسطِ ریل می‌نشیند (فرمول حالا مستقیم از `--window-dock-height` + ۶px).

### تعمیرِ بیلد — Cargo.lock

- `Cargo.lock` در v0.9.36 هنوز نسخه‌های `0.9.35` را برای هر چهار crateِ
  workspace حمل می‌کرد (در سندباکسِ بدون cargo دست‌کاری نشده بود) —
  `cargo test --locked` روی ماشینِ واقعی با «cannot update the lock file»
  شکسته می‌شد و بیلدِ AppImage از همان‌جا می‌ایستاد. حالا lock با
  نسخه‌های `0.9.37` هم‌گام شد (نسخهٔ workspace هم به ۰.۹.۳۷ رفت)؛
  `cargo test --locked` و `cargo check -p sakura-netscope-gui` دیگر به
  خاطرِ ناهماهنگیِ lock نمی‌شکنند.

### تست و تأیید

- قراردادهای v0.9.37 در تستِ جدیدِ
  `v0937_dock_connected_to_rim_restored_shape_facing_search` ثبت شد؛
  تست‌های v0.9.35/۰.۹.۳۶ (از جمله
  `v0936_themed_mirrored_dock_rim_and_search_launcher`) با هندسهٔ جدید
  به‌روز شدند — همهٔ ادعاها با `scripts/contract_eval.py` سبز شدند.
- تأیید بصری: پیش‌نمایش‌های DOM واقعیِ RTL/LTR/روشن
  (`scripts/preview/build_v0937_previews.py` +
  `v0937_screenshot.py`) با Playwright: داک تکیه‌داده به رین (top/left =
  جزیره + ۳px)، رینِ ۳px روی خودِ داک (نمونهٔ پیکسلی — «اتصال»)،
  جزیره/داک با گوشهٔ ۲۶px، سطحِ داک = توکنِ selected (تیره/روشن)،
  ذره‌بین در گوشهٔ مقابل، فاصلهٔ امن از تاگلِ ۳۲px، و ریلِ باریک
  (۶px زیرِ داک، وسطِ ریل).

## 0.9.36 (اصلاح‌های میدانی) — داکِ تم‌دار و آینه‌شونده؛ رینِ برجسته؛ ذره‌بینِ جستجو کنار داک

گزارش میدانی v0.9.36: پنج اصلاحِ ریز روی جزیرهٔ شناورِ v0.9.35 و داکِ
گل‌های ساکورا — بدون هیچ تغییری در خودِ سه دکمه، محتوای ناوبری، متن‌ها
یا بقیهٔ رابط.

### داکِ کنترل پنجره — سطحِ تم‌دار (main.css, shell.rs)

- پس‌زمینهٔ داک از توکنِ `--input` (فقط ۵٪ اکسنت پالت — عملاً بی‌تغییر در
  همهٔ تم‌ها، «انگار تم نمی‌گیره») به توکنِ `--selected` می‌رود: همان
  سطحی که دکمهٔ ناوبریِ فعال می‌پوشد («رنگی که دکمه‌ها موقع هایلایت/
  فوکوس می‌گیرند») — روشن‌تر از جزیره در تم‌های تیره، کنده‌کاری‌شده و
  رنگ‌گرفته در تم‌های روشن، با همان سایهٔ داخلیِ ملایم سقف.

### داکِ آینه‌شونده با زبان رابط

- جای داک با یک پراپِ منطقی ثابت می‌شود: `inset-inline-start` (به‌همراه
  آفستِ `--sidebar-rim`) — در انگلیسی گوشهٔ چپِ بالای جزیره، در فارسی
  گوشهٔ راستِ بالا، با همان استایل («مثل بقیهٔ المان‌ها جاش عوض بشه»).
  دیوارهٔ عمودی هم منطقی شد (`border-inline-end`) تا خودش با جهت آینه شود.
- هندسهٔ گوشه‌ها در RTL با یک قانونِ `[dir="rtl"]` می‌چرخد: منحنیِ گوشهٔ
  بیرونی (بالا-راست) با گوشهٔ آینه‌شدهٔ جزیره یکی می‌شود، گوشهٔ نرمِ
  دیوارها به پایین-چپ می‌رود و بالا-چپ مربع می‌ماند. ترتیبِ فیزیکیِ
  قرمز/زرد/سبز با ردیفِ `direction:ltr` در هر دو زبان حفظ می‌شود —
  آینه، خودِ داک را جابه‌جا می‌کند نه دکمه‌ها را.
- قانونِ RTLِ لینِ hover (`[dir="rtl"] .sidebar-hover-zone { top: … }`)
  بازنشسته شد: داکِ آینه‌شده در RTL سمتِ پنجره می‌نشیند — روبه‌روی لینِ
  محتوایی — پس لین در هر دو جهت تمام‌قد است و هرگز کلیک گل‌ها را نمی‌خورد.

### جزیرهٔ سایدبار — گوشه‌های کوچک و رینِ نمایان

- `--sidebar-island-radius` از ۲۶px به ۱۳px آمد («به اندازهٔ گردیِ جزیرهٔ
  دکمه‌ها») — جزیره و داکِ گوشه حالا یک مقیاسِ منحنی دارند و منحنیِ
  گوشهٔ داک دقیقاً با منحنیِ بیرونیِ جزیره منطبق می‌ماند (آفستِ لبه‌های
  داک = --sidebar-rim).
- رینِ جزیره از ۱px/۳۲٪ به `--sidebar-rim` (۳px) با میکسِ ۷۰٪ از توکنِ
  روشن‌ترِ `--secondary` رسید («border با ۳ پیکسل و رنگ روشن‌تر که بیشتر
  نمایانش کنه») — در تم‌های تیره رینِ بنفشِ روشن، در تم‌های روشن رینِ
  رنگ‌گرفته؛ جزیرهٔ شناور حالا واضح از پس‌زمینه جدا می‌خواند.

### تاگلِ جمع‌کردن و ذره‌بینِ جستجو

- تاگلِ hide sidebar کمی پایین‌تر آمد: `top: calc(32px + gap)` (قبلاً
  ۱۶px) — کنارِ نیمهٔ پایینیِ داک، نه چسبیده به لبهٔ خیلی بالا.
- دکمهٔ ذره‌بینِ جستجو کنارِ داک اضافه شد («بغل جزیرهٔ دکمه‌های تایتل‌بار،
  بیرونش نه داخلش»): دکمهٔ ۲۸px هم‌راستا با ردیفِ گل‌ها، یک نفسِ ۸px
  بعد از دیوارهٔ inline-end داک، با زبانِ کرومِ تاگلِ درز (سطحِ elevated،
  رینِ ۱px، hover به زوجِ اکسنت). آیکنِ عدسی یک SVG واقعی است (حلقه +
  دسته) که با `currentColor` از CSS رنگ می‌گیرد — همان الگوی گلبرگ‌ها؛
  بدون وابستگی به گلیفِ فونت. کلیک، همان منوی جستجو/یافتنِ سراسری را با
  کوئریِ پاک باز می‌کند (رفتارِ Ctrl+F) از طریق پراپِ جدیدِ
  `on_open_search` روی Sidebar؛ tooltip/aria-label در هر دو زبان
  (`tooltip_search`: «Open search» / «باز کردن جستجو»). در ریلِ باریک
  (≤۸۸۰px) زیرِ داک و وسطِ ریل می‌نشیند تا از جزیرهٔ تنگ بیرون نزند.

### تست و تأیید

- قراردادهای v0.9.36 در تستِ جدیدِ
  `v0936_themed_mirrored_dock_rim_and_search_launcher` ثبت شد؛ تست‌های
  v0.9.34/۰.۹.۳۵ با یادداشت‌های اصلاح به‌روز شدند (توکنِ سطحِ داک،
  دیوارهٔ منطقی، قانونِ RTL، لینِ تمام‌قد، ۳۲px تاگل، ریلِ باریک).
- تأیید بصری: پیش‌نمایش‌های DOM واقعیِ RTL/LTR/روشن
  (`scripts/preview/build_v0936_previews.py` +
  `v0936_screenshot.py`) با Playwright: داک هم‌مرز با گوشهٔ
  بیرونیِ جزیره در هر دو جهت (آفستِ رین)، ترتیبِ فیزیکیِ گل‌ها، رنگِ
  سطحِ داک (توکنِ selected)، رینِ ۳px روی لبهٔ بالا، گوشهٔ ۱۳px، جای
  ذره‌بین (کنارِ داک در LTR/RTL، زیرِ داک در ریل)، جایگاهِ ۳۲px تاگل.

## 0.9.35 — سایدبار به‌مثابه جزیرهٔ شناور ساکورال؛ داکِ کنترل پنجره در گوشهٔ چپِ بالای جزیره

گزارش میدانی v0.9.35، دو خواسته — سایدبار یک جزیرهٔ شناور مستقل شود و
سه کنترل پنجره در داکِ کوچکی در گوشهٔ چپِ بالای همان جزیره جا بگیرند —
با حفظ طراحیِ تأییدشدهٔ خودِ دکمه‌ها و هرچیز دیگر.

### جزیرهٔ شناورِ سایدبار (main.css)

- `.sidebar` دیگر ستونِ چسبیده به لبه‌ها نیست: با `margin:
  var(--sidebar-float-gap)` (۱۲px در مقیاس پیش‌فرض؛ با zoomِ پوسته همراه
  --ui-scale می‌رود) از هر چهار لبهٔ پنجره جدا می‌شود و روی پس‌زمینهٔ
  برنامه شناور می‌ماند.
- چهار گوشه با `--sidebar-island-radius` (۲۶px) و ترجیحِ بومیِ
  `corner-shape: squircle` گرد شده‌اند (سوپرالیپسِ نرم؛ در موتورهایی که
  هنوز corner-shape را نمی‌شناسند قوسِ معمولیِ border-radius جایگزینِ
  سازگار می‌شود) — منحنی در همهٔ مقیاس‌ها و عرض‌ها بدون شکستگی.
- سطحِ خودش را دارد: توکن `--island` (مثل بقیهٔ جزیره‌های برنامه، با
  تم/ظاهر عوض می‌شود)، رینِ ظریف ۱px (میکسِ ۳۲٪ از `--border`)،
  سایهٔ بیرونیِ ملایم (`0 8px 24px` روی `--card-shadow`) و هایلایتِ
  داخلیِ خیلی روشن در لبهٔ بالا (۱px، میکسِ ۷٪ از `--text`).
- درزِ ۳px جداساز (seam) با پنلِ لبه‌چسب بازنشسته شد: مرزِ پنل حالا
  خودِ رین و کانالِ ۱۲px است؛ چیدمانِ داخلی (عرض، ریتم ناوبری،
  فاصله‌ها) دست‌نخورده.

### داکِ کنترل پنجره در گوشهٔ چپِ بالای جزیره

- `WindowControlsIsland` (همان کامپوننت، بدون نسخهٔ دوم) حالا فرزندِ
  اولِ `Sidebar` است (در shell.rs، با همان پراپ `borderless` گیت
  می‌شود) و مانتِ `app-body` حذف شد — کنترل‌ها با collect/peek سایدبار
  همراهِ جزیره حرکت می‌کنند.
- چینش با دو خاصیت فیزیکیِ `top: 0; left: 0` (نسبت به `.sidebar` با
  position: relative): در هر دو زبان داک در گوشهٔ فیزیکیِ چپِ بالای
  جزیره می‌نشیند — در RTL سمتِ محتوا، در LTR سمتِ پنجره؛ بدون قاعدهٔ
  آینه.
- هندسهٔ «محفظهٔ گوشه»: لبه‌های بالا و چپ با مرزِ جزیره یکی می‌شوند
  (بدون خطِ اضافه؛ منحنی گوشهٔ بالا-چپِ داک همان `--sidebar-island-radius`
  است تا دقیقاً با گوشهٔ جزیره ترکیب شود)، دیوارهٔ راست عمودی و دیوارهٔ
  پایین افقی و صاف، هرکدام با جداکنندهٔ ظریف ۱px از توکن
  `--window-chrome-border`، یک گوشهٔ پایین-راستِ منحنیِ ۱۳px مماس بر
  هر دو دیوار (`corner-shape: squircle`)، گوشهٔ بالا-راست مربع و
  پایین-چپ روی مرزِ چپِ جزیره.
- سطحِ متمایز و فرورفته: توکن `--input` (سطحِ فرو-رفتهٔ معنایی برنامه؛
  در هر دو ظاهرِ تیره/روشن از سطح جزیره تیره‌تر و «کنده‌کاری‌شده» دیده
  می‌شود — رنگِ خنثای کرومِ نسخهٔ قبل در تم‌های تیره تقریباً همان رنگِ
  جزیره بود و به‌عنوان محفظه دیده نمی‌شد) به‌همراه سایهٔ داخلیِ ملایمِ
  سقف؛ بدون سایهٔ شناور و بدون z-index — جزئی از جزیره، نه پنجرهٔ
  جدا.
- سه گل ساکورا بی‌هیچ تغییری: ۲۸px، فاصلهٔ ۱۰px، ترتیب فیزیکیِ
  قرمز/زرد/سبز با ردیفِ direction:ltr، توکن‌های رنگ، hover/press و
  tooltipها — همگی همان طراحی تأییدشدهٔ v0.9.34.

### سازگاری‌های هندسی

- مانتینِ collect/peek حالا شکافِ شناوری را هم جابه‌جا می‌کند: مخفی =
  `calc(-1 * (width + gap))` (جزیره کامل از لبه بیرون می‌رود)، peek =
  همان inset ۱۲px؛ محتوای پنجره در حالت جمع exactly عرضِ کامل را
  می‌گیرد (رفتار قبلی حفظ).
- لین hover (z-55) با `--sidebar-float-gap` به لبهٔ محتواییِ جزیره
  چسبیده در همهٔ عرض‌ها (۲۵۰/۱۹۰/ریلِ باریک) و در طولِ collect/peek.
- در RTL داک روی همان سمتِ لین می‌نشیند، پس لین از زیرِ دیوارهٔ داک
  شروع می‌شود (`[dir="rtl"] .sidebar-hover-zone { top: … + 1px }`) تا
  نوارِ نامرئی z-55 هرگز کلیک‌های گل‌ها را نخورد؛ تاگل هم روی همان لبه
  پایینِ داک می‌نشیند. در LTR لین تمام‌قد می‌ماند و تاگل ۱۶px زیرِ
  بالای جزیره (همان رابطهٔ قبلی).
- ریلِ باریک (≤۸۸۰px): عرضش به `calc(var(--window-dock-width) + 10px)`
  رسیده تا داک با گل‌هایِ تمام‌اندازه در آن جا شود (گل‌ها هرگز کوچک یا
  عمودی نمی‌شوند و داک هرگز از لبهٔ جزیره بیرون نمی‌زند)؛ گامِ ۱۹۰px
  (≤۱۰۸۰px) از قبل داک را راحت جا می‌دهد.
- توکن‌های هندسی داک (`--window-dock-width: 127px`،
  `--window-dock-height: 43px`) از خودِ گروه دکمه تأییدشده مشتق شده‌اند:
  ۳×۲۸ + ۲×۱۰ + پدینگ ۷/۱۱ + جداکنندهٔ ۱px.

### تست و تأیید

- قراردادهای v0.9.35 در تست جدید
  `v0935_floating_sidebar_island_corner_dock` ثبت شد؛ تست‌های v0.9.31/
  ۰.۹.۳۲/۰.۹.۳۳/۰.۹.۳۴ با یادداشتِ واگذاری مالکیت به‌روز شدند (درزِ
  ۳px و مانتِ app-body بازنشسته).
- `cargo test -p sakura-netscope-core` — ۳۰۳ تست سبز (۲۲۹ + ۱۴ + ۳۲ +
  ۲۰ + ۸)؛ `cargo check -p sakura-netscope-gui` سبز.
- تأیید بصری: پیش‌نمایش‌های DOM واقعیِ RTL/LTR
  (`scripts/preview/build_v0935_previews.py`) با Playwright: ۷۸ بررسیِ
  هندسی (کانال ۱۲px چهار طرف، داک هم‌مرز با گوشهٔ چپِ بالا، بدون خطِ
  بالا/چپ، جداکننده‌های راست/پایین، فقط یک گوشهٔ منحنی در پایین-راست،
  گل‌های ۲۸px و ترتیب/فاصله‌ها، collect/peek همراهِ جزیره، لین/تاگل بدون
  برخورد، ریلِ باریک) + تحلیل پیکسلی نقشهٔ کنده‌کاری + اسکرین‌شات RTL/
  LTR/روشن.

## 0.9.34 (پیگیری) — جزیرهٔ ساکورا در چپِ بالای پنجره؛ مهلت ۷۵۰ms برای peek

گزارش میدانی پیگیریِ v0.9.34، دو خواسته: کنترل‌های پنجره باید در سمتِ چپِ
پنجره باشند (به‌جای نیچ داخل سایدبار) با دکمه‌های بزرگ‌تر، خط دورشان نازک‌تر
و پس‌زمینهٔ جزیره عوض؛ و مکانیزم hide-with-hover سایدبار باید مهلت بگیرد.

### جزیرهٔ شناور در گوشهٔ محتوا (چپِ بالا در RTL)

- `WindowControlsNiche` به `WindowControlsIsland` تبدیل شد: جزیره دیگر فرزند
  سایدبار نیست، بلکه خواهرِ آن داخل `app-body` مانت می‌شود (فقط در بیلدهای
  borderless)؛ پس جمع‌شدن و peek سایدبار جابه‌جایش نمی‌دهد و در هر دو حالت
  در همان گوشهٔ پنجره می‌ماند.
- جایگذاری با یک logical property: `inset-inline-end` نسبت به `app-body` — در
  رابط RTL چپِ بالای پنجره (سمتِ محتوا؛ سایدبار ستونِ راست است)، در LTR
  آینهٔ تمیز به راستِ بالا. قانون آینه‌ای `[dir=ltr]` + `scaleX(-1)` برای
  همیشه بازنشسته شد.
- دکمه‌ها بزرگ‌تر شدند: گل‌ها ۲۸px (قبلاً ۲۰px) با فاصلهٔ ۱۰px.
- خط دورشان نازک‌تر شد: به‌جای منحنی ۳px نیچ، یک rim یک‌پیکسلی از توکن
  `window-chrome-border` (۶۰٪، در hover روشن‌تر).
- پس‌زمینهٔ جزیره عوض شد: بشقابِ توکن `window-chrome-bg` با سایهٔ نرم
  (`0 5px 16px var(--card-shadow)`) و گوشه‌گردی ۱۳px — دیگر پس‌زمینهٔ سایدبار
  از پشتش رد نمی‌شود.
- z-index ۵۸: بالای جریان صفحه و لین hover (z-55)، زیر scrim نصب (z-60) و
  tooltipها (z-96). پس‌زمینهٔ جزیره دستگیرهٔ درگ پنجره می‌ماند و ردیف دکمه‌ها
  رویداد اشاره‌گر را قطع می‌کند.
- منحنی بزیهٔ نیچ و قواعد ریلیِ ۶۴px آن حذف شدند؛ ردیف گل‌ها با
  `direction:ltr` همان ترتیب فیزیکی قرمز/زرد/سبز را می‌نگه دارد.

### مهلت ۷۵۰ms برای جمع‌شدن peek (SIDEBAR_PEEK_GRACE_MS)

- وقتی سایدبارِ جمع‌شده با hover باز (peek) شده و موس هر دو ناحیهٔ hover
  (پنل سایدبار و لین seam) را ترک می‌کند، پنل بی‌درنگ جمع نمی‌شود: تایمری
  ۷۵۰ms شروع می‌شود و اگر موس در همین مهلت به هر کدام از دو ناحیه برگردد،
  جمع‌شدن لغو می‌شود؛ در غیر این صورت پنل بعد از مهلت جمع می‌شود.
- هدف: رسیدنِ آسان به دکمهٔ «جمع‌کردن نوار کناری» — لاین seam فقط ۱۸px است
  و دکمه روی خودِ خط سوار است؛ یک لغزش کوچکِ موس نباید پنل را زیرِ دستِ
  کاربر جمع کند.
- پیاده‌سازی: سیگنال `peek_grace` + شمارندهٔ نسل `peek_grace_generation`
  (هر ورود مجدد یا کلیک تاگل، تایمرهای خفتهٔ قدیمی را باطل می‌کند تا تایمرِ
  کهنه هرگز peekِ تازه‌باز را نبندد) + `tokio::time::sleep` داخل `spawn`.
- کلیک روی تاگلِ باز کردن، هر peek و هر تایمرِ در انتظار را یکجا می‌بندد.

### راستی‌آزمایی

- تست قراردادی بازنویسی شد: `v0934_sakura_island_corner_peek_grace_builtin_
  chrome` (gui_contracts ۳۱ تست، همه سبز؛ کلِ core ۳۰۲ تست سبز) و
  `cargo check` کرت GUI پاس شد.
- اسکرین‌شات‌های Playwright با راستی‌آزمایی DOM و پیکسلی: در RTL جزیره در
  x=12..140 (چپِ بالای پنجره) و در LTR در x=1140..1268 (راستِ بالا)؛ دکمه‌ها
  دقیقاً ۲۸px؛ ترتیب قرمز<زرد<سبز. کراپ‌های بزرگ‌نمایی:
  `v0934_rtl_island.png` / `v0934_ltr_island.png`.

## 0.9.34 — گل‌های ساکورا به خانه برگشتند: سه گلِ کنترل پنجره در نیچِ منحنی، و کرومِ همیشه built-in

نسخه‌ی PATCH برای گزارش میدانی v0.9.34 — طرح نهایی این بار «گل» است، نه
دایره: کنترل‌های پنجره از این پس سه گل ساکورا هستند (SVG پنج‌پرتره با هسته‌ی
تیره) و خانه‌شان نیچی منحنی است در بالای سایدبار، سمتِ خط جداکننده (seam).

### سه گل ساکورا (shell.rs)

- هر دکمه یک `SakuraBlossom` است: پنج پرتِر با بریدگی، چرخیده ۷۲ درجه دور
  هسته؛ پرتِرها با `currentColor` پر می‌شوند پس توکن رنگ دکمه خودِ گل را
  رنگ می‌کند — قرمز (`error`، بستن)، زرد (`warn`، کمینه)، سبز (`ok`،
  بیشینه)؛ هسته یک سایه‌ی تیره با `color-mix` روی همان رنگ.
- اندازه ~۲۰px، بین گل‌ها به‌اندازه‌ی یک قطر گل فاصله، و کمی بالاتر از
  مرکز عمودی نیچ.
- آیکون‌ست گل هاردکد شد: سبک دایره و سبک‌های قدیمی کروم و ردیف‌های
  تنظیماتشان (control style / icon set / order) برای همیشه بازنشسته شدند.
- ترتیب فیزیکی چپ→راست (قرمز، زرد، سبز) با `direction:ltr` در هر دو زبان
  قفل شده است.

### نیچ منحنی، داخل سایدبار

- نیچ (`WindowControlsNiche`) فرزند پنل سایدبار است — با جمع/باز شدن و
  peek سوار می‌ماند — و فقط وقتی کروم built-in فعال است مانت می‌شود.
- مرز نیچ یک path واحد SVG است: از لبه‌ی بالای سایدبار با فاصله‌ای از
  گوشه‌ی سمت seam (x=130 در جعبه‌ی ۱۳۴×۶۶)، یک بزیه‌ی پیوسته به پایین و
  سمت seam، و در انتها یک قطعه‌ی افقی کوتاه که تخت به خودِ خط جداکننده
  می‌رسد (شلفِ طرح). نه جعبه، نه کپسول، نه جداکننده‌ی صاف.
- stroke از همان توکنِ borderِ خط جداکننده (seam) با ضخامت ۳px و `stroke-linecap:round`؛
  بدون fill تا پس‌زمینه‌ی خود پنل دیده شود و نیچ بخشی از قاب بومی ساکورا
  خوانده شود، نه پنلی چسبانده‌شده. z-index همان الگوی chrome row (۲):
  بالای جریان صفحه، زیر لین hover (z-55) و tooltipها (z-96).
- جایگذاری با logical property (`inset-inline-end`): در رابط RTL نیچ در
  چپِ بالای سایدبار است (سمت seam، کنار خط جداکننده)، در LTR آینه‌ی تمیز
  به راست (`scaleX(-1)` فقط روی SVG؛ ردیف دکمه‌ها آینه نمی‌شود).
- پس‌زمینه‌ی نیچ دستگیره‌ی درگ پنجره است و ردیف دکمه‌ها رویداد اشاره‌گر را
  قطع می‌کند تا کلیک، کلیک بماند.
- تاگل جمع‌کردن سایدبار روی خودِ خط seam می‌ماند (بالا، بی‌هیچ برخورد با
  گل‌ها یا شلف — منحنی پایین‌تر به seam می‌رسد).

### کروم همیشه built-in

- بخش «پنجره و نوار عنوان» (native در برابر built-in) و بخش «انیمیشن‌ها»
  (reduced motion + سطح انیمیشن) به‌کلی از صفحه‌ی تنظیمات حذف شدند؛ گزینه‌ی
  native بیشتر وجود ندارد.
- `Settings::validate` سیاست ثابت را روی هر کانفیگِ بارگذاری/ذخیره‌شده اعمال
  می‌کند: کروم built-in رویِ پلتفرم‌های پشتیبان (لینوکس/ویندوز) همیشه روشن،
  در غیرِ آن native تنها حالت است؛ دکوراسیون پنجره یک‌بار در main.rs
  تعیین می‌شود و دیگر با هر ذخیره‌ی تنظیمات عوض نمی‌شود.
- متغیرهای وضعیت بی‌استفاده از app/mod.rs پاک شدند (بدون هشدار dead_code)
  و این تنظیمات از جستجوی تنظیمات هم خارج شدند.

### تعمیرها

- `content-drag-strip` و خطِ دستگیره‌اش سالم ماندند: pill درگ حالا یک عنصر
  واقعی `.drag-grip` است (نه `::after`) پس قاعده‌ی tooltip (data-tip::after)
  دیگر آن را نمی‌بلعد؛ ظاهر و hover همان است (در app shell و صفحه‌ی setup).
- لین hover/peek سایدبار (z-55) و رفتار v0.9.31 دقیقاً حفظ شد.

### تست‌ها

- تست v0.9.33 با واقعیت جدید هماهنگ شد و تست جدید
  `v0934_sakura_niche_blossoms_always_builtin_chrome` اضافه شد: وجود سه گل و
  DOM order (قرمز اول)، جای نیچ داخل سایدبار سمت seam، منحنی SVG بزیه‌ی
  واحد، حذف دو بخش تنظیمات، سیاست always-built-in (در validate و app)،
  سلامت drag grip و hover lane. همه‌ی تست‌ها سبز (cargo test،
  ۴۵۸ تست) و بیلد release موفق.
- تأیید بصری با Playwright (scripts/preview/v0934_*): اسکرین‌شات RTL و LTR —
  گل‌ها در چپِ بالای سایدبار در RTL (و آینه در LTR)، منحنی نرم با شلف
  افقی، بدون برخورد با seam/لبه‌ها.

## 0.9.33 — the chrome back inside the sidebar, at its corners, with nothing else moved

PATCH bump for the v0.9.33 field report — the v0.9.32 sidebar experiment
is rolled back and rebuilt the way the report actually asked for it. The
window controls return INSIDE the panel, tucked into a small recessed
niche at the top divider-side corner (top-LEFT in the RTL interface);
the sidebar-collapse toggle rides the same top row at the opposite,
window-edge corner (top-RIGHT in RTL), facing the niche; the "Sakura
NetScope" text is gone from the top of the panel; and the navigation
keeps its original clustered rhythm — items at their previous size and
place with the uniform 4px gap. The one v0.9.32 change the report kept:
the 3px seam divider.

### The chrome row: two corners, one slim strip

The v0.9.32 detour moved the window controls OUT of the sidebar, onto a
fixed overlay at the content-side window corner, and filled the freed
panel top with the product name and a space-evenly stretched navigation.
The report sent all of it back:

- `.sidebar-chrome-row` replaces the old brand row. One slim strip at
  the top of the panel: the collapse toggle at the outer-edge corner
  (inline-start — top-RIGHT in the RTL interface) and the compact
  control niche at the divider-side corner (inline-end — top-LEFT in
  RTL). The two corners face each other across the strip, which doubles
  as the window drag handle on borderless builds. In LTR the pair
  mirrors cleanly.
- The control island keeps the compact geometry the report asked for
  (17px buttons at a 2px gap) and gains the niche look — a small
  recessed housing (1px border, 8px radius, inset shadow) at the corner.
  The style, icon-set and order preferences still apply.
- NO brand text at the top. The product name lives in the sidebar footer
  only, exactly as before v0.9.32.
- The navigation is back to its original rhythm: both groups cluster at
  the top of the panel, items at their previous size, one uniform 4px
  gap. The v0.9.32 proportional spreading (space-evenly + flex-grow
  shares) is fully reverted.
- The 64px icon rail (windows under 880px) stacks the toggle above the
  control niche so the whole chrome survives the narrow layout.

### The collapsed panel is never a dead end

The real collapse toggle now lives inside the sidebar, so while the
panel is hidden a small floating expand button takes its place at the
very same corner of the window. It rides ABOVE the seam hover lane
(z-index 56 vs 55), so resting the pointer on it never peeks the panel
open — the button never "runs away" — and it disappears the moment a
peek (or the expansion itself) reveals the real toggle. The pure hover
lane keeps its v0.9.31 peek behavior.

### The tooltips actually stay on top now

The v0.9.32 in-page data-tip bubbles had a residual layering flaw the
preview caught: the hovered control button's scale transform trapped its
bubble inside the button's stacking context, and the ACTIVE nav item's
own scale(1.02) transform made that item paint OVER the bubble's lower
half. The chrome row now carries its own stacking priority
(`z-index: 2`), lifting the whole row — niche, toggle and their bubbles —
above the scaled navigation in every state.

## 0.9.32 — a 3px seam, sort-by dropdowns, tooltips that stay in the page, chrome at the corner, a resume that resumes only itself

PATCH bump for the v0.9.32 field report — six items, several experimental.
The sidebar/content divider becomes a real 3px bar, every Settings →
Monitoring manage island gains a live "دسته‌بندی بر اساس" sort dropdown at
its foot, the chrome buttons' tooltips draw INSIDE the document (the native
ones surfaced behind the borderless window), the sidebar navigation fills
the whole panel now that the window controls left it, the window controls
shrink into a compact top-corner cluster with the collapse toggle beside
them on the drag-strip line, and resuming one scan group under the global
pause no longer unpauses the whole dashboard.

### The seam is a bar

The sidebar/content divider was 1px at 62% of the border token (v0.9.31),
which still read as a hairline. The field report asked for thicker and
bolder — "like 3 pixels" — so the seam is now 3px of the FULL border
token: a deliberate, clearly visible bar in every theme and both
directions, still animated away with the panel when the sidebar collapses.

### "دسته‌بندی بر اساس": the manage islands sort by live metrics

Every one of the four manage islands (international/local network,
international/local sites) closes with two bottom rows now:

- The sort dropdown sits BELOW the item list and ABOVE the add actions —
  exactly between "items" and "add item / add prefix", per the report.
  It opens upward, over the list it re-orders. Options: default (the
  catalog's manual order), fastest / slowest (mean of the rolling RTT
  samples), best / worst ping (the latest probe's RTT), best / worst
  reachability (responding ratio over the history window — Up and
  Degraded count as responding, matching the details dialog), and best /
  worst response (the latest probe's fastest successful check latency —
  HTTP/DNS where present, ICMP otherwise).
- The add-item / add-prefix buttons moved from the island's top toolbar
  down to a bottom row under the dropdown, so every list operation lives
  next to the list. The top toolbar keeps the prefix management only
  (select, rename, delete).

The metrics are distilled from the latest scan snapshot each render
(`ManageItemMetrics`: mean RTT, latest RTT, reach ratio, response), keyed
by provider id. The sort is stable and unmeasured items always sink to
the end in BOTH directions, so a sort only ever reorders rows that
actually have numbers. Each island's selection rides the app shell
(`manage_sorts`), so it survives page switches; "default" leaves the map
entirely — a missing key IS the manual order.

### Tooltips that stay in the page

The chrome buttons (minimise / maximise / close, the sidebar collapse
toggle, the drag strips) used native `title` tooltips, which WebKitGTK
renders as OS tooltips — on a borderless window they can surface BEHIND
the window ("shows broken", per the report). The buttons now carry
`data-tip` attributes and the bubble is drawn INSIDE the document: a
small, plain, arrowless chip with a .4s hover delay, above every layer
(z-index 96). The corner-cluster buttons hug the window edge, so their
bubbles anchor to the button's window-side edge and grow INTO the window,
never past it. Persian localises everything («کمینه‌کردن» / «بیشینه‌کردن» /
«بازگردانی» / «بستن» / «جمع کردن نوار کناری» / «نمایش نوار کناری»).

### The navigation fills the panel

With the window controls gone from the sidebar, the two nav groups
(monitor pages, settings/info pages) share the panel's vertical space
PROPORTIONALLY to their item counts (inline flex-grow per group) and
spread their items with `space-evenly` — every item gets the same share
and the navigation fills the whole panel instead of clustering at the top
with a void above the footer.

### The chrome moves to the corner (experimental)

The window controls left the sidebar's brand row for
`.top-corner-controls` — a compact cluster at the top corner on the
CONTENT side (top-LEFT in the RTL interface, top-right in LTR), riding
the drag-strip line. Buttons are 17px squares with a tight 2px gap; the
style, icon-set and order preferences still apply. The sidebar collapse
toggle rides beside them on the same line — always, even when the custom
chrome is off (a native title bar doesn't collapse the sidebar). The old
seam pill is retired; the seam strip is a pure hover lane now, which also
steadies the hover-peek (nothing but the pointer rides the lane).

### A resume resumes only itself

After the global pause (Ctrl+Space / the dashboard pause button), taking
ONE island out of "paused" used to unpause the whole dashboard — the
frozen pill's resume went straight to the global pause toggle. Each pill
now carries its own resume: the clicked group's scan flag turns on, the
other three turn OFF (they were frozen "paused" anyway, so nothing
visibly changes for them), and the global pause lifts so the one group
actually scans again. Resuming the whole monitor stays on the dashboard's
own pause button / Ctrl+Space.

## 0.9.31 — Monitoring islands breathe (18px), five-row viewports, a visible seam, a collapsible sidebar, a pause that says so

PATCH bump for the v0.9.31 field report — five items. Settings →
Monitoring gains the missing gap between its island groups, every
network/sites scroll viewport shrinks from ten/eleven rows to exactly
five measured rows, the sidebar/content divider becomes a visible seam,
the sidebar itself collapses behind an always-visible seam toggle with
hover-peek, and the dashboard's scanning state now flips to "paused"
the moment the pause button or Ctrl+Space lands.

### Settings → Monitoring: the four islands stop touching

The intervals/history islands (the settings-card-grid) and the 2×2
manage grid below them were SIBLING grids inside a plain block
`.settings-content` — no gap between the groups, so "intervals" and
"history" rendered glued on top of "international network" and "local
network". `.settings-content` is now a flex column with an 18px gap,
which spaces every category's islands uniformly (Appearance and VPN
benefit identically).

### Five rows at once, the rest scrolls

Both island families shrink from their ten/eleven-row viewports to
exactly FIVE visible rows — the field report asked for five items with
scrolling for the rest. The heights are MEASURED against the real sheet
(headless render with assets/main.css, system-ui 13px for LTR and the
bundled Vazirmatn at the 1.55 line-height for the Persian sheet):

- Dashboard region islands: one provider row is 56.09px (LTR) /
  58.33px (Persian), rows carry no gap — five rows are **280.5px** /
  **291.7px** (was 566/584px, which showed ten).
- Settings manage lists: one manage row is 45.55px / 47.44px plus the
  6px inter-row gap — five full rows plus four gaps are **252px** /
  **261.5px** (was a single 512px for both sheets, which showed ELEVEN
  rows in LTR — the count the field report called out).

Both keep the `calc(px * font-scale * line-height-scale)` scaling and
the painted left scrollbar in its reserved lane.

### The sidebar seam is visible

The divider between the left panel (window controls, navigation) and
the content panel was a 20% mix of the border token — nearly invisible
against the canvas. It is now a 62% mix: a real seam in both dark and
light appearances, still one logical pixel wide.

### The sidebar collapses — with hover-peek

An always-visible seam toggle rides the panel's inner edge (a small
pill, vertically centred, chevron pointing where the panel goes: « to
collapse in LTR, » in RTL, flipped for the Persian interface):

- **Click** slides the panel out through a negative inline-start
  margin (its width stays fixed, so the content never squishes
  mid-animation; the app-shell clips it at the window edge) and
  slides it back the same way — both animated with the shell's
  .34s ease curve, both gated by the existing motion settings
  (animation off = instant snap).
- **Hover near the seam** while collapsed PEEKS the panel open — a
  slim 18px hover lane sits at the seam, and the pointer over it (or
  over the toggle button inside it) slides the panel back in until
  the pointer leaves the seam/sidebar area. The toggle button is a
  CHILD of the hover lane, so riding onto it never drops the peek;
  event order (mouseenter fires before mouseleave) keeps the panel
  from flickering when the pointer crosses from lane to panel.
- The panel, the lane and the button all animate together; the 64px
  icon-rail breakpoint keeps `--sidebar-width` in sync so the slide
  stays correct on narrow windows. Tooltips localise («جمع کردن نوار
  کناری» / «نمایش نوار کناری» under Persian).
- The button's placement is intentionally plain for now — the field
  report will iterate on the design later.

### Pausing actually says "paused"

The dashboard's live indicator checked `is_running` BEFORE `paused`,
so pausing while a scan was mid-flight kept the chip pulsing
"scanning" until every probe finished — the pause button and
Ctrl+Space looked broken. The order is inverted: a paused monitor
flips the chip (and stops the pulse) the instant the pause lands. The
four island pause pills freeze with the global pause too (their label
reads "paused" even mid-flight), and clicking any pill while the
monitor is globally paused resumes the global monitor instead of
flipping that group's own flag — every "scanning" on the dashboard
responds to the pause, and every pill is a resume affordance.

## 0.9.30 — Settings/Monitoring cleanup, Persian item names, a scrollbar lane of its own

PATCH bump for the v0.9.30 field report — five items. The Monitoring
settings page loses its redundant preset island and its caption, the
shipped item NAMES go Persian under the Persian interface (hosts stay
exactly as stored), the painted scrollbar moves into a reserved lane so
it stops hugging the rows, and the prefix island's hint paragraph is
gone. A full unit test holds the Persian map against every shipped name.

### Settings → Monitoring: two islands up top, no caption, no preset island

The "Local presets" island is removed — it duplicated what the manage
islands' own prefix dropdowns already do (picking a country preset IS a
prefix selection). The "Manage monitoring targets" caption went with it;
the four island titles say what they manage. The intervals/history
islands now lead the category, with the 2×2 manage grid below them. The
`CatalogEvent::SelectCountry` shortcut and the four now-dead i18n strings
(`local_presets`, `country_label`, `local_preset_hint`,
`custom_selection`, plus the prefix hint below) are deleted, and the
manage-section CSS rules went with the wrapper.

### Persian item names — hosts stay Latin

Under the Persian interface every SHIPPED item name renders in Persian:
«روبیکا» for Rubika, «همراه اول» for Hamrah Aval, «آرچ»/«دبیان»/
«فدورا» for the Linux mirrors, «بین‌المللی» for the default
international prefixes — the whole shipped surface: 8 country presets ×
38 names, the default international/local prefixes and the twelve
mirrors, all in one `name_fa` map keyed by the stored English name (so
already-saved catalogs localize too; user-named custom items keep their
name in both languages). The NAMES only: hosts, addresses and notes stay
exactly as stored — the address is what the probes target and what the
user edits. The map is consulted at every name display site (dashboard
rows, mirror rows, the details dialog title, the right-click menu, the
manage-island rows and the prefix dropdowns), and the unit test
`every_shipped_item_name_has_a_persian_equivalent` fails the build if a
shipped name ever ships without its Persian equivalent.

### The scrollbar gets a lane of its own

The painted left scrollbar sat flush against the row cards — glued to
the items it scrolled. Both scrollers (`.region-scroll` and
`.manage-item-list`) now reserve the scrollbar side with padding, so the
track lives in an empty lane between the island wall and the rows.

### The prefix island's hint paragraph is gone

The long "save a prefix — an address like 127.0.0.1:20…" paragraph under
the prefix fast-search input is removed (the field report called it
clutter); the input's placeholder carries the same hint in one line.

## 0.9.29 — manage islands move to Settings, ten-row scroll islands, a pause that pauses

PATCH bump for the v0.9.29 field report — eight items. The four manage
islands found their intended home, the dashboard islands grew to a
ten-row viewport with a visible left scrollbar, the per-island pause
pill actually pauses now, and Traffic Watch lost its caption row,
gained a stable alphabetical order and icons inside its dropdowns. The
prefix fast-search persists through a verified write-through and can be
fed straight from a connection's details dialog.

### The manage islands moved to Settings → Monitoring

They shipped on the dashboard in v0.9.28 by mistake — the field report
asked for them in Settings → Monitoring "from the beginning". The four
islands (international network / local network / international sites /
local sites) now open the Monitoring tab: the "Manage monitoring
targets" section sits at the top of the category with its 2×2 grid and
the preset/interval/history islands below it. The dashboard is pure
monitoring again — islands, prefix picker, pause pill, rows.

### Ten-row islands with a visible LEFT scrollbar

Every region island's scroll box is sized to exactly TEN rows (566px in
the LTR sheet, 584px in the Persian sheet whose taller 1.55 line-height
grows the rows with it; both scale with the font-size and line-height
settings). A ten-item prefix shows every row — all four islands look
the same — and a 19-item preset scrolls inside instead of stretching
the dashboard. The scrollbar is now PAINTED: WebKitGTK's overlay bars
auto-hide, so the track and thumb carry real theme colours and
`overflow-y: scroll` keeps the track on screen even when everything
fits — the user can see that the island scrolls. The bar sits on the
LEFT edge (the scroller is rtl; the rows themselves keep the
interface's direction). The manage islands' item lists get the same
ten-row, left-scrollbar treatment.

### The island pause pills actually pause

Three fixes stacked up:

- **In-memory first.** The settings pipeline applied changes only after
  a successful disk write; a failed write left every island stuck on
  "scanning" with the error note buried on the Settings page. Settings
  now apply in memory unconditionally the moment a control is touched;
  the disk write is best-effort and a failure only raises the note.
- **A pause is a pause, not a wipe.** Pausing a group used to replace
  its rows with a "Scanning disabled" empty state. The rows now STAY —
  frozen at their last values, dimmed — and the pill flips to amber
  "paused"; resuming continues scanning in place. The connection chip
  judges only the groups that actually scan.
- **Samples survive a pause.** The scan snapshot used to drop every
  disabled group's results on each tick ("no stale values"); retention
  now follows the TARGET LIST — only rows whose target no longer exists
  (a prefix switch) lose their samples, so the frozen rows keep their
  last real values.

### Traffic Watch — caption row gone, alphabetical, icons inside dropdowns

- The floating PROCESS / ROUTE caption row above the table is removed —
  the rows name themselves (app icon + name left, route word right).
- The table sorts ALPHABETICALLY, always: groups A→Z by process name,
  each group's sub-rows by destination. The old order followed socket
  discovery, which reshuffles on every auto-refresh, so processes
  jumped up and down between samples; the usage-measurement re-sort is
  retired too (its chips ride beside the names either way).
- Rows INSIDE a group dropdown lead with the OWNER app's icon (its own
  desktop icon, else the bundled default) before the arrow and the
  target icon — dropdown items used to show no icon of their own.

### Prefix fast search — verified persistence + save from the details dialog

One write-through path now serves the island's Save button, the chip ×
buttons and the new dialog buttons: the signal updates first, the disk
write is verified by reading the file back, one retry follows a
transient failure, and a stubborn failure raises a visible note in the
island (the old silent `let _ =` write could lose prefixes with no
sign — the field report's "prefixes don't save"). The connection
details dialog gained two buttons — **Save IP to prefix** (stores the
host part, so the prefix matches every port of that host; IPv6-aware)
and **Save app to prefix** — with a green "Saved to prefixes: …"
confirmation that only shows while it names that connection. Both new
strings ship in English and Persian.

## 0.9.28 — the prefix catalog: editable monitoring targets, country presets, uniform islands, real app icons

PATCH bump for the v0.9.28 field report — six items. Monitoring became
editable end to end: the four islands' items now live in a persisted
target-prefix catalog that ships country presets, accepts user-built
prefixes, and scrolls inside uniform-height islands. Plus the promised
Traffic Watch icon fix.

### Target prefixes — the new monitoring data model

A "prefix" is a named, saved SET of monitored items (name + host or IP).
Each dashboard group (international network / local network /
international sites / local sites) owns a prefix LIST and one selected
prefix; switching it swaps the rows the island shows and what gets
scanned. The catalog persists as `target_prefixes.json` beside the
settings (atomic write, schema-versioned, forward-compatible). On first
run it seeds itself from the current provider list, so every
`providers.conf` edit survives into the prefixes — and the mirror
islands keep the old providers.conf pipeline untouched (this round is
GUI-only, per the field report).

- **International groups** ship exactly ONE default prefix ("International"),
  seeded from the current defaults and extended to 19 items — fully
  editable, and more prefixes can be created beside it.
- **Local groups** ship country presets: Iran, Japan, Turkey, Germany,
  France, UAE, China and India — each with exactly 19 local-network
  targets (carriers, ISPs, clouds, registries, universities) and 19
  local-sites targets, all real well-known hosts. Iran is selected by
  default, keeping the old Iranian dashboard content (extended to 19).
- **User prefixes**: anyone can add, rename and delete prefixes in ANY
  group, with items of their own — the mutation API (add/rename/remove
  prefix; add/update/remove item) is unit-tested, including duplicate
  host and selection-fixup rules.

### The manage islands — Remote-Sources style editors in Monitoring

Below the four scan islands, the Monitoring page gained a "Manage
monitoring targets" section: four islands in a 2×2 grid, one per group,
shaped exactly like the well-liked Settings → Remote sources section —
toolbar, row list, add/edit dialogs. Pick the prefix (shared with the
island above), then add/edit/delete items, or create/rename/delete whole
prefixes. Every mutation persists immediately, rebuilds the provider
list and kicks a fresh scan, so the island above repaints without
waiting for the scheduler.

### Settings — the country preset picker

Settings → Monitoring gained a "Local presets" island: one dropdown
listing the countries (localised names — ایران, ژاپن, ترکیه, …).
Choosing one switches BOTH local islands to that country's presets at
once. When either side holds a custom prefix, the picker shows a
"Custom" slot instead of guessing. The footnote points at the Monitoring
page for building personal prefixes.

### Uniform islands, internal scrolling

Every dashboard region island now carries one scroll box of a single
fixed height (a four-row island): a 2-item island and a 19-item island
are the SAME size, and longer lists scroll inside instead of stretching
the dashboard. The prefix picker's option list already capped at 244px
with its own scrollbar, so ten-plus prefixes never grow the page either.
The manage islands' item lists scroll internally the same way. On
narrow screens the manage grid collapses to a single column.

### "Iranian sites" → "Local sites"

The fourth island is country-agnostic now, so the name followed: the
i18n key is `local_sites` ("Local sites" / «سایت‌های داخلی»), and the
empty-state copy points at the manage islands instead of providers.conf.

### Traffic Watch — the app icons finally match their apps

The desktop-entry matcher only understood exact names and vendor
SUFFIXES (`chrome` → `google-chrome`), which is why Brave (binary
`brave`, desktop file `brave-browser.desktop` or flatpak
`com.brave.Browser.desktop`) fell back to the globe. The cascade gained
three tiers, all boundary-checked (`fire` still does not match
`firefox`, `bird` does not match `thunderbird`):

- vendor-PREFIX matching (`brave` → `brave-browser`),
- token equality (`brave` → `com.brave.Browser`),
- `ss`-truncation matching for 15+ character process names.

`Exec=` parsing also skips `env KEY=VALUE` wrappers now (flatpak/snap
launchers), and the whole cascade is unit-tested against synthetic
indexes — no desktop files needed on the test machine.

## 0.9.27 — setup footer, state-coloured routes, rider icons, prefix search

PATCH bump for the v0.9.26 field report — four items across the Setup
screen and Traffic Watch.

### Setup — the controls moved to the island's bottom, and open upward

The three dropdowns (Language / Theme / Default interface) now live at
the BOTTOM of the setup island on the LEFT, with Install and Start on
the RIGHT — and they stay there at EVERY window size. The island
content became a flex column and the new `.setup-footer` pins itself
to the bottom edge with `margin-top: auto`, so a tall window can no
longer strand the controls mid-screen under the requirement columns;
on a narrow window the button pair wraps onto its own line still
right-aligned. And because the dropdowns now sit at the island's
bottom edge, they open UPWARD: `SakuraSelect` gained an `upward` mode
(bottom-anchored list, rising entrance animation) that the three setup
dropdowns opt into — the options rise into view instead of dropping
below the triggers toward the island's edge. Every other dropdown in
the app keeps opening downward as before.

### Traffic Watch — the state is a colour now, not a word

The rows no longer write "Connected" beside the route. The route
label itself carries the connection's health, for dropdown items AND
plain rows alike:

- **green** — the socket is established (ESTAB);
- **yellow** — weak or no information either way: still reaching for
  the peer (SYN-SENT / SYN-RECV), a UDP socket with no connection
  state, or anything `ss` did not report;
- **red** — cut: the whole close family (CLOSE, CLOSE-WAIT, CLOSING,
  LAST-ACK, FIN-WAIT-*, TIME-WAIT).

A process group's chip paints with its WORST socket's health — one
dead socket paints the group red, never hidden behind healthy
siblings. The classifier (`state_health` / `StateHealth::worst_of`)
lives in the shared model and is unit-tested; the UI only maps it to
the ok/warn/error palette.

The route column also says just the class word — "direct", not
"direct (wlan0)". Which network the connection actually rides stays
one click away: the details menu keeps the full route detail and the
Interface row (wlan0, the proxy engine, the tunnel device).

### Traffic Watch — the related app's icon instead of the globe

The connections inside an engine's dropdown carried a generic
wireframe globe. Now a socket that CARRIES rider apps leads with the
first rider's own icon — the connection under ThroneCore's dropdown
that rides brave's traffic shows brave's icon (the tooltip lists every
rider). The resolution order, shared by the group headers, the
sub-rows and the new prefix results menu (`TargetAppIcon`): the local
peer app's icon first (a proxied/local row always names the real app
on the far end), else the first rider's icon, else the globe when
nothing about the far end is attributable to an app. The app shell
resolves rider names through the same desktop-entry icon pipeline as
row owners and peer apps.

### Traffic Watch — the prefix fast-search island

A new island under the connection inventory: type a prefix once — an
address prefix like `127.0.0.1:20` (matches 2080, 2081, …), a full
address, a process name — and Save. The saved prefixes persist beside
the settings (`traffic_prefixes.json`, atomic write, owner-only) and
reload on every launch; pressing a chip any time opens the results
menu listing every process matching it in the current sample, grouped
per process with the same row look as the inventory (icon → target
icon, bare route word in the connection's health colour). A row
matches when the prefix starts its destination or local address, its
process name, or any onward-path hop — and the menu re-resolves on
every auto-refresh while open, so the list stays live. Removing a
prefix is the × beside its chip.

## 0.9.26 — the consumer owns the row: `app a icon → app b icon`

PATCH bump for the v0.9.25 field report — three Traffic Watch items,
the last one the direction of the whole table.

### Fixed — the group dropdown obeys its chevron

The process-group dropdown opened BY ITSELF on load and would not
close: the "reveal the group holding the keyboard selection" rule
fired for the DEFAULT row-0 selection, and once a group held the
selection no chevron click could beat that clause — the group sprang
back open on the next render. The reveal now follows the selection
only after an EXPLICIT keyboard move (or a search jump); any click —
chevron, sub-row — and any filter/search change drops the follow, so
the toggle is always the last word and a closed group stays closed.

### Fixed — every expanded connection carries its icon

The sub-rows inside an expanded group were bare text. Each now leads
with the arrow and its target's icon (bug 2 and the display side of
bug 3 in one move — see below).

### Fixed — the CONSUMER owns the row, the provider is the arrow's target

The report: "the app that GIVES the proxy is displayed, not the one
that takes it — I want `app a icon → app b icon`." Two real defects
made the table read provider-first:

- **The relay discovery needed an engine NAME or a live forwarding
  socket.** An unknown-named VPN app that happened to be idle at
  sample time (no upstream socket to observe) was not a "relay" — so
  its accepted legs SURVIVED, and the VPN's name owned a row for
  every browser connection it served. v0.9.26 discovers EVERY local
  listener from the socket table's LISTEN rows: a socket whose peer
  is one of the machine's own addresses is an inter-app connection,
  it is shown ONCE from the CLIENT side, and the listener's duplicate
  accepted leg is dropped for ANY listener — proxy or plain service
  (a postgres connection likewise shows once, as
  `firefox → postgres`). Relay-ness (the PROXY route, the provider
  name, the onward path) is decided on top: known engine, TUN fd
  holder, forwarder, OR a well-known proxy inbound port (1080 / 2080
  / 7890 / 10808 / …) — so an idle, unknown-named VPN on a classic
  port is still attributed to its clients. The `ss` parse cap also
  rose from 200 to 500 lines: a busy desktop could push the LISTEN
  rows past the cut and resurrect the duplicates.
- **The row named nothing but the consumer.** Every connection now
  carries `peer_app` — the local app on the far end — and the GUI
  draws the asked-for pair: `brave icon → vpn icon` on a proxied row
  (with the route chip and the usage number beside it), the target
  app's icon on every sub-row, and a wireframe globe when the target
  is a remote address. The provider's icon resolves through the same
  desktop-entry pipeline as row owners (the app shell resolves
  `peer_app` names too — a provider whose every socket was dropped
  has no row of its own to ride on). The TUI names the target beside
  the address (`127.0.0.1:2080 (vpn)`), and both frontends' search
  bars match a row by its target's name.

The engine's own upstream sockets keep their rows (the VPN as a
consumer of its server) — the provider never again owns a connection
that belongs to its clients.

## 0.9.25 — One row per process, and every proxied connection names its provider

PATCH bump for the v0.9.24 field report: the Traffic Watch table listed
every socket as its own row (a busy engine flooded the list with six
identical "ThroneCore" entries) and the details dialog could not say
WHERE a proxied connection's proxy comes from or WHAT protocol it
speaks. The consumer app and the proxy PROVIDER are separate concepts
and both are now shown, each in its place.

### Added — process groups with a dropdown

The GUI table now shows ONE row per process: a process with several
connections collapses into a group header — icon, name, "{n}
connections" (localized digits) and the group's dominant route chip —
with a chevron that expands its individual connections underneath
(address, state, route chip). A single-connection process keeps the
direct row, now with a subline reading "Connected · Proxy:
127.0.0.1:2080" (or the destination address on non-proxy rows).
Keyboard navigation always reveals the selected connection by
auto-expanding its group; the usage chip moves to the group header
while measuring.

### Added — the provider side of every proxied connection

The details dialog (both frontends) now answers the full question on
every PROXY row:

- **Status** — ESTAB reads "Connected" (متصل), localized;
- **Connection type** — SOCKS5 / SOCKS4 / HTTP / HTTP+SOCKS, inferred
  from the configured proxy URL scheme first, then from well-known
  inbound ports (1080/10808 SOCKS, 8080/8118/3128/10809 HTTP,
  7890/7891/7897/2080 mixed); anything else shows Unknown rather than
  a wrong guess;
- **Proxy address** — the endpoint the app is actually connected to
  (a PROXY row's destination IS its proxy, so the label says so);
- **Connected through** — the PROVIDER app (e.g. ThroneCore); the
  consumer keeps the row, the provider is named here;
- **Proxy source** — app / manual or system proxy / unknown: a
  discovered local listener is an app-provided proxy, a row that only
  matches the configured endpoint is a manual or system proxy
  (including remote boxes), and undeterminable sources (TUN/VPN
  corner cases) show Unknown — never a fabricated name.

The dialog title now names the app: "Chrome — Connection details".

## 0.9.24 — Traffic Watch traces EVERY proxy path: any local relay, chains, TUN exits

PATCH bump for the v0.9.23 follow-up — the proxy attribution is no
longer 127.0.0.1-only and no longer limited to the known engine names.

### Changed — every local relay is discovered, wherever it listens

A relay is now ANY app that both listens and forwards onward (or is a
known engine) — unknown proxy apps, SSH dynamic forwards, the local DNS
resolver, and engines bound to the LAN address (0.0.0.0 / 192.168.x /
[::]) are attributed exactly like Throne on 127.0.0.1: the row names the
CLIENT app, the relay's duplicate accepted leg is dropped, and local
services that never forward (a database, a dev server) still show as
LOCAL. The loopback test itself now covers the whole 127.0.0.0/8 range
and ::1, and the machine's own addresses are learned from the socket
table's LOCAL column.

### Added — the full onward path (chains + TUN exits)

Every connection row now carries `via_hops`, shown as "Path" (مسیر) in
the details dialogs of both frontends: chained local proxies are
followed (front → second → exit), the DNS resolver shows resolver →
upstream, and TUN rows name the tunnel interface plus the TUN engine's
exit (`tun0 → sing-box · 9.9.9.9:443`). While a tunnel interface is in
play, one bounded `/dev/net/tun` scan finds the TUN-mode engines; their
upstream sockets list every app the tunnel carries, and both frontends'
search bars also match the path (searching the engine or exit name
finds the rows riding it).

## 0.9.23 — Setup controls in one row, dropdowns always drop down, Traffic Watch names the proxy's client

PATCH bump for the v0.9.22 field report — the Setup refinements (one
controls row, labels above the dropdowns, no divider lines, Start in the
Install colour, island owning the whole window), a bigger drag strip, and
the Traffic Watch proxy attribution.

### Changed — Setup: dropdowns and buttons share ONE row

The divider lines are gone (the one above the dropdowns and the one
between the dropdowns and the buttons). The three dropdowns (Language /
Theme / Default interface) and the Install + Start pair now sit in a
single row, each dropdown's label riding ABOVE it instead of to its side;
when the window runs out of room the buttons wrap BELOW the dropdowns.
Start wears the same colour as Install (no more primary accent), and the
island no longer has a fixed max-width — it owns the whole window.

### Changed — dropdowns ALWAYS open downward

The old flip-up heuristic opened the option list in different directions
depending on where exactly the trigger was clicked (a little above the
centre → downward, a little below → upward). The guess is gone: every
SakuraSelect list now opens downward from its trigger, everywhere.

### Changed — the drag strip grew

The 14 px drag strip above the content area (and the Setup screen) was
too small to grab reliably. It is now a 28 px strip with a wider grip
pill (120 px, glowing to 150 px on hover) — the window drags easily.

### Fixed — Traffic Watch names the app that TAKES the proxy

A connection into a local proxy (Throne Qt listening on 127.0.0.1, say)
appears twice in the socket table: the client's socket and the engine's
accepted socket — and the engine's duplicate leg used to display the
PROXY APP'S name for what is really the browser's connection. NetScope
now scans the LISTEN rows for local proxy engines, attributes each proxy
connection to the CLIENT application, and drops the engine's duplicate
leg. The route column reads "PROXY (throne)" — the app that provides the
proxy — and the details dialog gains two rows: "Proxy source" (the local
engine this connection takes its proxy from) and "Proxy users" (on an
engine's upstream sockets: the apps whose traffic it carries). The
route text is shorter everywhere: "UPSTREAM PROXY" instead of "PROXY
UPSTREAM (proxy process)", "LOCAL" instead of "LOCAL (loopback)".

## 0.9.22 — the Setup island grows live Language / Theme dropdowns, Install gains Add to PATH, a drag strip tops the window

PATCH bump for the v0.9.21 field report — five asked-for refinements, four
of them on the GUI, one on the Install flow.

### Added — Setup speaks your language, in your theme, instantly

The first-run Setup island now carries THREE dropdowns in a preferences row
(Language / Theme / Default interface). Language and Theme are LIVE: the
settings live in a signal, so picking Persian re-translates the very island
you are looking at, and picking a theme re-themes it — same frame, no
restart, no page reload. The whole island also grew: a wider max-width
(920 → 1240 px), roomier padding, taller requirement rows.

### Added — Install: "Add to PATH"

A fourth checkbox in both Install dialogs (Setup and About):
"Add to PATH — run the terminal version with sakura-netscope". It writes
`~/.local/bin/sakura-netscope`, a tiny `exec "<app>" --tui "$@"` wrapper,
so typing the command in any terminal starts the TUI regardless of the
saved Default Interface. When `~/.local/bin` is not yet on the login PATH
the installer appends the standard Ubuntu `~/.profile` snippet
(idempotently). The Uninstall page lists the wrapper for cleanup, exactly
like every other install artifact.

### Added — a small drag strip above the content

Borderless windows (Sakura chrome or all controls off) now have a slim
grab handle at the top of the content area — a 14 px strip with a quiet
grip pill that glows on hover. The window can be moved from anywhere in
the app, not only from the sidebar brand row. The Setup screen gets one
too. Windows with a native title bar keep their OS drag area and show
nothing extra.

### Changed — Traffic Watch heading pairs its toggles

The "measure usage" toggle moved up beside the auto-refresh button in the
Connection inventory heading (both stateful toggles in one place, both
colour-coded). The toolbar keeps the search bar and route chips only.

## 0.9.21 — the Persian TUI shapes its own words, the font row becomes a toggle

PATCH bump for the v0.9.20 field report ("رندر فونت فارسی هنوز بده توی tui"):
two headline changes — the rendering pipeline itself, and the Settings row
that now installs AND removes the pack.

### Fixed — Persian words finally join, in every terminal

The v0.9.14–v0.9.20 pipeline sent logical BASE letters and leaned on the
terminal's own shaper. Two verified-against-source flaws made the field
report's «شکستگی» (words that break apart / never connect):

- **The lam-alef ligature blocked its own word.** The one-cell width fix
  emitted U+FEFB..U+FEFC next to raw letters — but HarfBuzz's joining
  table (`hb-ot-shaper-arabic-table.hh`) has NO entries for the
  presentation-form blocks (`joining_type()` returns X → non-joining), so
  the letters around the ligature took their DISCONNECTED forms:
  «سلام» rendered as «س لا م».
- **The ZWNJ poison-pill "fix" split every compound.** v0.9.16
  substituted the mark for a real space, so «می‌کند» became «می کند»,
  «سایت‌ها» became «سایت ها» — visible breaks inside words everywhere.

v0.9.21 shapes every Arabic-script run IN THE APPLICATION
(`persian_shaper.rs`): the Unicode Arabic joining algorithm with joining
classes and base→form tables generated from HarfBuzz's own data
(`scripts/gen_arabic_tables.py`), filtered against BOTH bundled Vazirmatn
cmaps so a form the font lacks can never be emitted. For Vazirmatn the
output is pixel-identical to a HarfBuzz terminal — the font's GSUB
`init`/`medi`/`fina` features map each base letter straight to those
codepoints (verified with fontTools). The ZWNJ is consumed into
closing/opening forms (no space, no mark on the wire), the lam-alef
ligature picks its isolated/final variant from context and forms its
junction letters, and the output is width-neutral (island walls stay
glued).

The shaped runs are then emitted per terminal class
(`rtl::RtlEmission`, detected once at startup):

- **kitty, foot, ghostty** (`KITTY_WINDOW_ID`, `TERM=xterm-kitty`,
  `foot`, `xterm-ghostty`…): forms in LOGICAL order — these terminals
  shape and reverse each Arabic run themselves (kitty.conf: "kitty does
  not support BIDI… however, for RTL scripts, words are automatically
  displayed in RTL").
- **every other terminal** (the system default included — xterm,
  alacritty, VTE…): forms PRE-REVERSED for display, digits in reading
  order — the classic arabic-reshaper model (the approach of persiterm,
  which the field report endorsed; its Python code was NOT used, per the
  report's own instruction).
- `SAKURA_TUI_RTL=terminal|app` overrides the detection when a terminal
  misbehaves. Full-bidi terminals (VTE ≥ 0.76, Konsole, wezterm) apply
  their own reordering on top — the same documented limitation persiterm
  has; kitty remains the blessed terminal (the launcher prefers it, the
  font pack targets it).

Verified end-to-end in a PTY against the real binary: the wire carries
«به‌روز», «نت‌اسکوپ», «ساکورا», «تنظیمات», «مسیریابی», «دانلود» as
contiguous shaped runs — logical in kitty mode, reversed in plain mode,
ZWNJ nowhere.

### Changed — the Persian font row is an install/REMOVE toggle

The Settings → Appearance row (v0.9.19) only installed. It now offers
whichever action the state calls for, exactly as the field report asked:
**"remove Persian font" (حذف فونت فارسی kitty) while the pack is
installed, "install Persian font" (نصب فونت فارسی) while it is not** —
the colour still telegraphs the state (green installed, yellow not).
Enter asks the matching y/n question; `y` posts the work to the blocking
pool (the v0.9.20 no-freeze contract — the UI keeps answering keys);
`n`/Esc cancel.

The uninstaller (`persian_font::uninstall`) removes exactly what the
installer put in place: the bundled font FILES by name (anything else in
`~/.local/share/fonts` survives), our `sakura-persian.conf`, and our
include line out of kitty.conf — the one filtered rewrite this app ever
does to the user's config, keeping every other line byte-identical (and
preserving a missing trailing newline). `fc-cache -f` runs best-effort,
a running kitty is asked to `@ load-config` (same best-effort as the
installer), and the done note names the ctrl+shift+f5 reload path in
both languages. Idempotent: a re-run removes nothing and touches
nothing.

## 0.9.20 — the installer stops freezing the TUI, the setup screen finds its center

PATCH bump for the v0.9.19 field report. Three fixes, exactly as reported:

### Fixed — the Persian-font install no longer freezes the TUI

- **The lag and the dead y/n answer**: v0.9.19 ran the installer right
  inside the Settings key handler, so `fc-cache -f` (which can block for
  seconds) froze the whole event loop — the y/n question sat on screen
  answering nothing while the UI was unresponsive. The `y` answer now
  posts `CoreMsg::RunPersianFontInstall`; the blocking work (font writes
  + fc-cache) runs on tokio's spawn-blocking pool and the outcome returns
  as `CoreMsg::PersianFontInstallDone`, which writes the result note. The
  UI answers every key while it installs, and the row itself shows
  `installing…` (`persian_font_busy` on the settings state; Enter
  re-reports progress instead of re-asking).
- **"Doesn't work until restart"**: after a successful install the
  spawned task tries `kitty @ load-config` (best-effort, 3s timeout,
  silent when remote control is off — the default) so a RUNNING kitty
  can pick the new symbol_map up without a restart. When that cannot
  land, the done-note now names the manual path in both languages:
  reload kitty with ctrl+shift+f5, or reopen it.
- New strings: `tui_persian_font_installing` (EN/FA); the done and
  fc-missed notes were reworded to name the ctrl+shift+f5 reload.

### Fixed — the Setup page's install dialog was fully transparent

The dialog (and its click-shield) was a sibling of the `app-shell` div,
so every CSS variable it styles itself with — `--elevated` background,
`--border`, `--primary`, `--text`, `--card-shadow` — resolved to nothing
and the "new page" rendered transparent with no background. The dialog
now lives INSIDE the app-shell (a descendant of the element that carries
the inline theme variables), and the bare `context-menu-shield` was
replaced with a real `.install-scrim` backdrop (the same
`--overlay-scrim` + blur the other modals use), so the install flow
reads as a proper modal card.

### Changed — the Setup action row and the centered island

- The `install` and `start` buttons are grouped in a
  `.setup-button-pair` at the END of the action row, facing the
  `Default interface` dropdown on the other side
  (`justify-content: space-between`; `margin-inline-start: auto` keeps
  the pair at the end when the row wraps).
- The setup island floats in the MIDDLE of the window: the requirements
  viewport (`app-body setup-viewport`) scrolls on small windows and the
  `.requirements-screen` stack centers both axes (`margin: auto`,
  max-width 920px, its own padding) instead of pinning to the top-left
  corner.

## 0.9.19 — one-click Persian fonts for kitty, Traffic Watch toolbar, the Setup island

PATCH bump for the follow-up field report: the TUI Settings gains the
missing "install the Persian font for kitty" action (the fonts and the
symbol_map config ride inside the AppImage now — the installer runs the
whole sequence itself, kitty.conf is only ever appended to), the Traffic
Watch toolbar becomes one row (search bar left, route chips with their
counts inside, measure toggle to the right of the chips, a real fallback
icon for every process), and the first-run screen collapses into ONE
"setup" island with a Default interface dropdown and the About install
flow.

### Added — the TUI installs the Persian font pack for kitty by itself

- **The embedded pack** (`netscope-tui/build.rs` + `persian_font.rs`): the
  workspace's `assets/custom_fonts/*.ttf` and
  `assets/terminal/kitty-persian.conf` are embedded into the TUI binary at
  build time (`embedded_persian_kitty_pack`), so the running AppImage
  carries everything the installer needs — no download, no extracted
  release folder.
- **The action row** (Settings → Appearance, under the language picker):
  "Persian font for kitty" shows the live state (`installed` /
  `not installed` / `not bundled in this build`). Enter asks the y/n
  question; `y` runs the installer, `n`/Esc cancels, every other key waits.
- **What the installer does** (`persian_font::install`): writes the
  Vazirmatn fonts into `~/.local/share/fonts` (identical files are left
  untouched), runs `fc-cache -f` (a missing fc-cache is reported, not
  fatal), writes its own stable copy of the symbol_map to
  `~/.config/kitty/sakura-persian.conf`, and APPENDS one
  `include ~/.config/kitty/sakura-persian.conf` line to
  `~/.config/kitty/kitty.conf`. The user's kitty.conf is never rewritten —
  the file is opened in append mode and the line is added only when no
  line already references the conf (hand-edited absolute includes count
  too, so re-runs never duplicate). Unit tests cover the idempotent
  re-run, the append-only guarantee over an existing config, and the
  absolute-include recognition.

### Changed — the Traffic Watch toolbar is one row now

- **The counts live inside the route chips**: "ALL 39 · PROXY 1 · TUN 0 ·
  BYPASS 0 · DIRECT 17" is gone as a separate line — each chip carries its
  own count ("ALL 39", «همه ۳۹»), so the numbers sit where the choice is
  made.
- **Search bar left, buttons right**: the search input moved into the
  toolbar row and takes about a third of the width; the chips (and the
  measure toggle) fill the right side. `direction: ltr` pins the physical
  order in both interface languages, so the Persian UI reads exactly like
  the English one. The placeholder is exactly "find..."/«جستجو...» and
  nothing else.
- **Measure usage moved** from the island heading down into the toolbar,
  to the RIGHT of the route chips (it sat left of them through the
  heading); auto-refresh keeps the heading.
- **A real fallback process icon**: processes without a desktop icon get
  the bundled default icon (`assets/default-process-icon.png`, embedded at
  build time) instead of the old text dot; the category badge stays.

### Changed — the first-run screen is ONE "setup" island

- **One island, categorized**: the three class islands collapsed into a
  single "Setup" island that groups like the network-environment island —
  three columns (MUST BE INSTALLED / BETTER TO INSTALL / OPTIONAL, the
  shared localized labels), each row just the name and its installed
  state. The per-row scope/purpose descriptions and install hints are
  gone.
- **Default interface dropdown**: the Run GUI / Run TUI button pair is
  retired. A "Default interface" dropdown (GUI default) persists the
  choice immediately — the launcher reads it on every launch — and a
  single Start button runs the chosen interface (GUI stays in the window;
  TUI opens in a terminal).
- **Install from setup**: the button beside the dropdown opens the exact
  About-page install dialog (same checkboxes, same `perform_install`
  code), so the AppImage can be desktop-installed during setup instead of
  only from About.

## 0.9.18 — Persian TUI polish: the tree back on the left, bars read `[ ━ ]`, Persian glyph font setup

PATCH bump for the Persian-interface field report: the sakura tree returns
to its old LEFT place in the mirrored main box, the progress bars keep
their `[ fill empty ]` reading instead of flipping into `] ━ [`, and the
"the letters look Arabic" report gets its real fix — a terminal-side font
setup that routes the Arabic script to a Persian typeface, shipped as
ready config snippets.

### Fixed — the progress bars read LTR in the RTL interface

- **LTR islands** (`line.rs` + `rtl.rs`): the span set is now
  `LineSpan { text, style, ltr_lock }`. `make_bar` pushes its four spans
  (`[`, fill, empty, `]`) locked, and `mirror_line` emits every run of
  consecutive locked spans as ONE group, in its original order and
  untouched — the row still mirrors around it, but the bar itself never
  flips (`]──━━[` in v0.9.17). Brackets that are PART of Persian text
  still take the normal BiDi mirror; only the bar builder locks. Every
  screen's bars (dashboard rows and summaries, Speed Test, Details) ride
  the same builder, and `push_ln`/`truncate`/the frame builders carry the
  lock along, so an embedded bar keeps its reading wherever it lands.

### Fixed — the sakura tree back at the LEFT of the Persian main box

- v0.9.16 had moved the mark to the RIGHT edge (mark → اتصال → مسیریابی
  reading). Per the field report it returns to its old place: the tree
  now closes the LOGICAL row in both languages, so the mirrored Persian
  frame lands it at the LEFT edge of the main box with the open side of
  the row around it — the English frame is byte-identical. In the RTL row
  the block pads BEFORE the art, so every art row anchors to the block's
  LEFT edge and the tree renders exactly as drawn (a trailing pad would
  right-anchor the ragged rows and lean the trunk). The reading order is
  اتصال → مسیریابی → mark (connection still first from the right edge,
  as the English mirror).

### Added — Persian glyph fidelity for the terminal (ش/ن dots)

- The field report: the sheen's three dots and the noon's dot render
  "Arabic" (triangular/square Naskh dots). That is the terminal's
  Arabic-script FALLBACK font, not the text pipeline — the catalogue is
  pure Persian codepoints (Persian ی/ک throughout, verified) and the
  shaping/joining is correct; an application cannot override a terminal's
  fonts at runtime. The fix ships as config snippets plus docs:
  `assets/terminal/kitty-persian.conf` (one `symbol_map` line routing the
  Arabic block, its supplements and the presentation forms — including
  the lam-alef ligatures the TUI emits — to Vazirmatn, the same Persian
  typeface the GUI bundles in `assets/custom_fonts/`) and
  `assets/terminal/fontconfig-persian.conf` (the system-wide weak-binding
  alternative for GNOME Terminal/foot/Konsole), documented in
  `PLATFORM_SUPPORT.md` under "Persian glyph fidelity in the terminal".

## 0.9.17 — Traffic Watch measures: per-process usage sessions, process identity, and a search bar

MINOR bump: Traffic Watch grows its first measurement capability plus a
process-identity layer, in both frontends (GUI first, TUI right behind —
the round was built and verified in that order).

### Added — the usage measurement session (GUI `Measure usage` beside auto-refresh; TUI `m`)

- **`services/usage.rs`** (new): one `ss -Hntip` sample reads the kernel's
  cumulative per-socket byte counters (`bytes_acked` + `bytes_received`,
  `bytes_sent` fallback), grouped per process name. Loopback peers are
  excluded so a local proxy leg never counts as internet usage for both
  its endpoints; sockets without process attribution are skipped. Two
  limits are inherent to the socket table and accepted on purpose (a
  packet-capture alternative would need root): already-closed sockets
  drop out of the sample, and UDP sockets carry no byte counters.
- **The session model** (`usage_delta` + `usage_session_fold`): pressing
  the toggle records the baseline, then every second the fresh sample is
  delta'd against it and folded into a monotonic session map — a
  per-process value never decreases mid-session (closed sockets must not
  erase the bytes they already carried) and vanished processes keep their
  last value. Stopping commits the session.
- **The persisted ledger** (`UsageLedger`, `usage_totals.json` beside the
  other app state, atomic 0600 writes): the lifetime per-process totals
  across every completed session and the most recent completed session.
  Loaded at startup in both frontends, so the history survives restarts.
- **While a session runs** the table sorts most-usage-first (stable —
  ties keep the table order), the GUI rows gain a usage chip and the TUI
  gains a USAGE column (up to 13 cells, funded from the destination and
  process budgets; every column keeps its floor at 80 columns). The GUI
  connection inventory also refreshes every 5 s instead of 15 s while
  measuring so newly talking processes appear quickly.
- **The details view** (GUI dialog rows, TUI Info island rows) adds
  "Total data usage" (مصرف کلی داده) and "Last checked data usage"
  (مصرف آخرین بررسی) — the last one is the last COMPLETED on→off
  session, exactly as specified. Processes never measured read "not
  measured yet" (هنوز سنجیده نشده). Privacy mode hides all of it.
- **`t.data_bytes`** (i18n): auto-scaling B/KB/MB/GB volumes with Persian
  digits and the localized unit words (بایت/کیلوبایت/مگابایت/گیگابایت).

### Added — process identity: icon, category, search bar

- **`services/procmeta.rs`** (new): every Traffic Watch process gets a
  category — app / system / systemd / kernel / plain — from the
  freedesktop desktop-entry index, the known service-marker lists, the
  sbin/libexec executable roots, and the kernel-thread /proc probes
  (`/proc/<pid>/exe` missing + empty cmdline). Everything is cached per
  process name; steady-state refreshes never touch the disk.
- **GUI rows show the process icon when one exists**: the desktop entry's
  `Icon=` value resolves through the icon-theme search roots (largest
  size first, hicolor as the fallback theme, PNG/SVG only — XPM cannot
  render in the WebView) and rides into the row as a cached data URI.
  The icon sits on the LEFT of the name, followed by a category badge
  (app/system/systemd/kernel/process). No icon → a category-colored
  glyph keeps the alignment. The desktop-entry parser honours the spec's
  first-key-wins rule (Debian's LibreOffice files carry two `Icon=`
  lines) and matches `.bin`/`.sh` wrapper suffixes.
- **TUI rows carry the category as a one-cell glyph** (✿ ▣ ⚙ ◈ ·, with a
  full ASCII set for the ASCII glyph mode) before the process name; the
  Info island shows the localized category word.
- **The search bar** between the route chips and the list: a bare input
  — nothing inside it, nothing beside it. It filters case-insensitively
  over the process name, the destination address and the route text, in
  both frontends (GUI input; TUI `/` to focus, typing to filter,
  Enter/Esc/Tab to hand the keyboard back). The TUI navigation's row
  count applies the same filter.

### Fixed

- The TUI traffic footer gained `/ search` and `m measure` and now uses
  the arrow vocabulary (←/→, ↑/↓) so it fits 118 columns again.
- Info-island labels longer than the 12-cell pad ("Protocol · State",
  "Total data usage") get a separating space so the cyan label never
  runs into its value.

## 0.9.16 — «سایت اه» reads «سایت ها»: the ZWNJ retired, the brand Persian

PATCH bump for the v0.9.15 field report. The visual placement of the
ZWNJ compound halves was correct under a "run breaks AFTER the mark"
model — but the real terminal isolates the mark-carrying cell from BOTH
neighbours (the fallback font query carries the mark WITH its letter,
so the [letter+ZWNJ] cell lands on a different font than either side):
«سایت‌ها» came out as «سایت اه», each half readable, the mark-carrying
alef stranded between them. No placement of the mark can survive that,
so this round retires it: the half-space becomes a real space at the
TUI's single text intake, every compound renders as ordinary placed
words, and the Latin labels' padding learns the same edge-flip the
Persian words already had. Plus the requested Persian brand: the title
bar, the logo tree and the About page say «ساکورا نت‌اسکوپ» with the
blossom on the RIGHT.

### Fixed — the ZWNJ compounds, finally readable

- **The joining mark never reaches the cells** (`line.rs`,
  `joining_marks_to_spaces`): `Ln::push` — the one text intake every
  screen, separator and status line flows through — substitutes every
  ZWSP/ZWNJ/ZWJ for a real space BEFORE any measurement. Each half of a
  former compound becomes its own word: one terminal shaping run, placed
  by the word logic like every other word, and the space itself breaks
  the cursive join — what the ZWNJ asks for, at the fidelity a cell grid
  can express. The substitution precedes every width/fit/padding
  decision, so the v0.9.15 separator rows (one cell short per compound —
  ZWNJ measured 0 cells but `chars().count()` counted it) align again,
  and the `kv` label columns keep their width: a space counts one cell,
  exactly like the mark counted one character.
- **The mark machinery is retired from `rtl.rs`** — `split_mark_tokens`
  and the sub-word placement could not beat the double-side run break,
  and dead paths invite dead bugs. `shape_span_text` places plain words;
  `ligate_lam_alef` keeps the one-cell lam-alef ligature; the Persian
  digits stay pre-reversed for their LTR levels.

### Fixed — the Latin labels hugged the wrong side

- **Edge whitespace flips with the layout** (`rtl.rs`,
  `swap_edge_whitespace`): labels pad on their logical right
  (`{label:<10}`) and the RTL placement moves an Arabic span's trailing
  pad to its visual LEFT — a Latin label ("SSID") kept its pad toward
  the row icon and floated six cells away from it («ssid از بقیه
  فاصله داشت»). Non-Arabic spans now swap their leading/trailing
  whitespace runs at placement, so every label — Persian or Latin — hugs
  its row icon the same way, and right-aligned numeric fields
  (`  42ms`, ` 42%`) hug their reading start too. Spans without edge
  whitespace stay byte-identical.

### Added — the Persian brand lockup

- **`product_name` joins the shared catalogue** (`i18n.rs`): EN "Sakura
  NetScope", FA «ساکورا نت‌اسکوپ». The dashboard title bar, the privacy
  title and the About identity block read it instead of the Latin
  `APP_NAME`, and the RTL placement puts the blossom ✿ on the RIGHT of
  the name — the way an RTL brand lockup reads.
- **The logo tree localizes** (`art.rs`): `TREE_BIG_FA`/`TREE_SMALL_FA`
  carry the same blossom tree with «ساکورا» / «نت اسکوپ» under it
  (written with the plain space, symmetric padding so the placement's
  edge swap keeps the words centred).
- **The tree rides the RIGHT wall on the Persian dashboard**
  (`dashboard.rs`): the RTL main box reads mark → اتصال → مسیریابی, so
  the mirrored frame shows the blossom tree at the RIGHT edge with the
  connection column beside it (v0.9.15 mirrored the EN order and left
  the flower at the far left).
- **The petals pre-reverse for the mirror** (`colorize_art(…, rtl)`):
  the mirrored pipeline reverses every span, and the per-character
  colourizer's pre-reversal un-mirrors it — the tree renders as drawn
  instead of horizontally scrambled.

### Verified

- New unit rounds: the intake substitution (سایت‌ها → سایت ها، می‌کند،
  به‌روز، سرویس‌دهنده‌ها), the placed-words pipeline end to end, the
  edge-whitespace flip (SSID/RTT/42%/-- plus the width guarantee), the
  Persian tree bounds and styling, the pre-reversal un-mirroring, and
  two FA dashboard compositions — the brand on the title bar with the
  blossom right of the name, the tree hugging the right wall, اتصال
  reading before مسیریابی, no Latin brand anywhere on the Persian frame.
- The full workspace test suite and `cargo clippy` pass; the English
  interface stays byte-identical (the intake and the flip are no-ops on
  Latin text without edge whitespace).

## 0.9.15 — عیب‌یابی reads عیب‌یابی: the ZWNJ compounds, placed

PATCH bump for the last broken Persian family: the ZWNJ compound
words (عیب‌یابی، می‌کند، وای‌فای، سرویس‌دهنده، دسترس‌پذیری…) came out
with their halves swapped («یابی عیب») while every plain word rendered
perfectly. No library draws Persian in the TUI — the terminal itself
shapes every Arabic-script run — so this is a placement fix, verified
against kitty's own source, a PTY byte capture of the real frame and a
renderer test over the actual cell buffer.

### Fixed — the compound words, placed half by half

- **The joining mark (ZWNJ) is a shaping-run boundary in the terminal.**
  The mark rides on its letter's cell, and that cell's font is chosen
  for the whole cell text: kitty's fallback query goes to fontconfig
  WITH the mark (`cell_as_unicode_for_fallback` keeps every code point
  but the variation selectors), so a fallback font without U+200C hands
  the [letter+ZWNJ] cell to a different font than its neighbours. The
  shaping run breaks at the mark; each half is shaped and reversed on
  its own; the terminal never swaps run order — the logical compound
  therefore read backwards, half by half, each half perfectly shaped.
- **The sub-words are now placed the way words are** (`rtl.rs`,
  `emit_rtl_piece`): a piece that carries a joining mark (ZWSP, ZWNJ,
  ZWJ) is split at its marks and the sub-words are emitted in VISUAL
  order — the first-read half at the RIGHT — each sub-word still in
  LOGICAL letter order for the terminal's shaper, one mark gluing the
  halves. The run boundary itself breaks the cursive join, which is
  exactly what the ZWNJ is there for, so the letter shapes are
  identical to a one-run shaping. Three-part compounds
  (سرویس‌دهنده‌ها) reverse part by part.
- **A leading mark never opens the emission** — a trailing ZWNJ of the
  logical word would land first after the visual placement and ride on
  the previous span's last cell, breaking ITS shaping; leading marks
  stay trailing instead. Double marks and mark-only pieces stay
  harmless.
- **The lam-alef ligature travels with its half** — «سلام‌دار» arrives
  as [دار][ZWNJ][سﻻم]; a ZWNJ between the lam and the alef keeps the
  two letters separate, as written Persian demands.
- LTR-level pieces (Persian digit groups) split at the marks the same
  way, each sub-group pre-reversed so the number keeps its reading.

### Verified

- 71 TUI lib tests (the ZWNJ round: the visual-order placement of
  عیب‌یابی/می‌کند/سرویس‌دهنده‌ها, the never-leading mark, the
  lam-alef-inside-a-compound ligation, and a width round widened to
  می‌کند، عیب‌یابی، سرویس‌دهنده‌ها، وای‌فای), 38 renderer tests (1
  new: the diagnostics screen's عیب‌یابی title reaches the cells as
  [یابی][ZWNJ][عیب] with the halves glued and every other on-screen
  compound placed the same way), 248 core / launcher / contract tests
  — 357 green, cargo test clean.
- A PTY capture of the real FA frame (scripts/pty_fa_capture.py)
  confirms the byte stream: «پذیری‌دسترس», «ها‌دهنده‌سرویس»,
  «گیری‌اندازه», «های‌تست», «روز‌به», «وی‌گیت» — every compound in
  visual order, every half logical.

## 0.9.14 — The Persian terminal, take two: logical text, mirrored layout, the SakuraDevInv build

PATCH bump from the Persian rebuild after 0.9.13's localization round
came out mirrored on a stock terminal, plus the relocated build
inventory. The v0.9.13 pipeline pre-shaped Persian into presentation
forms and pre-reversed it into visual order — the right thing for a
terminal configured with kitty's `force_ltr`, but a DOUBLE reversal in
a default kitty, where harfbuzz shapes and reverses every Arabic-script
run itself ("متن‌ها به‌هم می‌ریخت"). This round rebuilds the whole system
around what the terminal actually does, verified against kitty's own
`fonts.c` source, and mirrors the LAYOUT the way the GUI's `dir="rtl"`
does.

### Fixed — Persian in the terminal, rebuilt around the terminal

- **The application now sends LOGICAL Persian text.** kitty shapes each
  Arabic-script word run itself — joining the letters into their
  contextual forms and reversing the word into visual order — so
  pre-shaped, pre-reversed text came out doubly reversed and read
  backwards. The `arabic_reshaper` dependency is retired entirely; no
  joining presentation form ever reaches the cells (renderer-pinned).
- **The words are PLACED, not shaped** (`netscope-tui/src/rtl.rs`):
  servo's `unicode-bidi` computes each text span's visual run order
  with a forced RTL paragraph; every RTL-level run emits its pieces in
  visual order with each Arabic-script piece still in LOGICAL letter
  order (the terminal reverses it), mirroring bracket pairs per BiDi
  rule L4; Latin words and numbers inside the Persian line keep their
  reading; Persian digit groups (whose Arabic script makes the terminal
  reverse them too) arrive pre-reversed so they read left-to-right.
- **Lam-alef arrives as its one-cell ligature.** `unicode-width`
  measures lam+alef as ONE cell — the measurement the whole frame
  layout uses — while ratatui places each letter in its own cell, which
  overlapped whatever followed the pair (a lost letter in every
  "سلام"). The pair is emitted as its presentation-form ligature
  (U+FEF5..U+FEFB): one cell in the layout math, in ratatui's buffer
  and in the terminal. A ZWNJ between the two letters keeps them
  separate, as written Persian demands.
- **The whole UI mirrors like the GUI's `dir="rtl"`** —
  `mirror_frame` reverses every line's span order (the first-read
  content sits at the RIGHT), flips the frame glyphs into their
  shape-correct roles (the boxes stay whole boxes — title at the right
  edge, fill at the left, corners intact), and moves each line's
  unfilled slack to the LEFT edge so short lines hug the right side of
  the terminal. Panels swap sides, the Settings tabs walk from the
  right, the navigation map ends with `CTRL + f` at the right edge, and
  wrapped rows indent from the left. Span widths never change, so the
  island walls stay glued to their columns.
- **The dashboard's median label lost its double colon** — the
  catalogue's "میانه:"/"Median:" already carries its colon; the code
  appended a second ("میانه::").

### Changed — the SakuraDevInv build inventory (build.sh)

- **Everything a build downloads or produces lives in ONE inventory
  folder — SakuraDevInv — never in the project folder.**
  `SakuraDevInv/cargo` is the cargo home (every downloaded crate and
  registry cache), `SakuraDevInv/target` holds every compilation
  artifact, and `SakuraDevInv/appimagetool` keeps the downloaded
  appimagetool (downloaded once, reused after). The folder prefers
  `/home/SakuraDevInv`; when `/home` is not writable by the user it
  falls back to `$HOME/SakuraDevInv` (and says so). Override with
  `SAKURA_DEV_INV=/path`.
- **The finished AppImage lands on the DESKTOP**
  (`~/Desktop/SakuraNetScope-<version>-<arch>.AppImage`) instead of the
  project's `dist/`. Override with `SAKURA_DESKTOP_DIR=/path`; an
  unwritable destination falls back to `$HOME`.
- **appimagetool receives the architecture explicitly** (`ARCH=`) —
  it guessed from the AppDir binaries before.

### Testing

- 69 TUI lib tests (16 new RTL pipeline tests: logical word order,
  the lam-alef ligature and its ZWNJ exception, Latin runs inside
  Persian, pre-reversed Persian digits, mirrored brackets and arrows,
  trailing neutrals, width preservation, span-order mirroring, whole
  boxes, right-hugging rows, centring), 37 renderer tests (re-aimed
  for the logical cells and the mirrored layout — including that no
  joining presentation form ever reaches the cells), 20 multi-frontend
  contract tests (the rebuilt terminal-native pipeline contract) and
  181 core lib tests — 354 green in total.

## 0.9.13 — The Persian terminal, the plain glyph on/off, the one painted background

PATCH bump from the localization and appearance refinement round after
0.9.12: the TUI speaks Persian through a real shaping pipeline (contextual
presentation forms + the Unicode Bidirectional Algorithm) instead of raw
logical letters; the ASCII mode becomes a plain on/off without the retired
"auto" detection; the terminal background ships `custom` for BOTH
appearances so the Ctrl+↑/↓ light/dark toggle flips the palette only; and
every painted surface carries ONE background colour — only the texts and
the island walls keep their own colours.

### Added — Persian in the terminal, done properly

- **Every TUI screen renders through the shared `Texts` catalogue** — the
  dashboard (title bar, connection/routing rows, quality blocks, panel
  headers, mirror boxes), Settings (section tabs, row labels, values,
  editor prompts, validation notes), Configs, Details, Diagnostics, System
  Mirrors, Speed Test, SSH, Traffic Watch, Find, Glossary, About, the
  Requirements bootstrap and the navigation shortcut map. The wording
  reuses the same catalogue fields the GUI reads, so both frontends speak
  one language; terminal-specific strings (footer hint rows, terse labels,
  transient notes) live in a dedicated `Texts` section with complete EN
  and FA blocks. English output is byte-identical to v0.9.12.
- **A real Arabic-script shaping pipeline** (`netscope-tui/src/rtl.rs`):
  `arabic_reshaper` (the Rust port of the Python library) substitutes the
  contextual presentation forms and builds the lam-alef ligatures, and
  servo's `unicode-bidi` implementation produces the visual cell order
  with a forced RTL base (so a label that begins with "SSH" or a digit
  still reads right-to-left). Mirrored pairs swap per Bidi rule L4, the
  invisible direction marks are stripped, and Persian numerals flow
  through the catalogue's `num()`/`percent()` helpers.
- **Shaping runs at the very last moment** — after every width, `fit` and
  padding decision — inside `render_screen()` (and the bootstrap painter),
  so all layout math stays on logical text. The reshaper's lam-alef
  contraction is compensated with trailing spaces inside the very span
  that produced it, and `unicode-width` already measures the logical
  lam-alef pair as one cell, so the island walls never shift (renderer
  tests pin the exact cell widths).
- The bootstrap Requirements screen follows the stored UI language and is
  shaped by the same pipeline.

### Changed — the terminal background belongs to one colour

- **Both appearances ship the `custom` terminal background.** v0.9.12
  shipped Dark transparent, which made the Ctrl+↑/↓ light/dark toggle
  flip the painting on and off instead of just flipping the palette; now
  the shortcut changes ONLY the light/dark colours. A schema-5 migration
  rewrites the two shipped v0.9.12 defaults (`tui_glyph_mode = "auto"`,
  `tui_terminal_background_dark = "default"`) because they were never
  deliberate choices; explicit `unicode`/`ascii`/`custom`/`default`
  selections persist untouched.
- **ONE background colour everywhere.** When painting is on, the canvas,
  island, elevated, input, hover and selected surfaces all carry the SAME
  canvas colour — no panel reads as a lighter or darker box. Only the text
  roles and the island walls (the border glyphs) keep their own colours.
  The Core resolver keeps its six-surface contract for the GUI; the
  terminal adapter flattens them onto the single canvas.

### Changed — the plain ASCII on/off

- **The "auto" glyph detection is retired.** The stored choice is a plain
  `on`/`off` — `on` is the ASCII fallback set, `off` (the shipped default)
  is the Unicode reference set. The v0.9.12 display bug (Unicode shown as
  "on" because the row meant the opposite) is fixed; unknown and legacy
  `"auto"` values resolve to Unicode. `--ascii` still forces the ASCII set
  for one session without rewriting the saved preference.

### Testing

- 62 TUI lib tests (10 new RTL pipeline tests: presentation forms, the
  lam-alef ligature, ZWNJ join-breaking, Latin runs inside Persian,
  Persian digit order, mirrored brackets, span width preservation), 36
  renderer tests (re-aimed for the shaped Persian cells and the new
  unified background, including a test that no unshaped Persian letter
  ever reaches the cells), 20 multi-frontend contract tests (3 new: the
  shaping pipeline contract, the glyph on/off contract, the
  custom-background contract) and 181 core lib tests (schema-5 migration,
  new glyph and terminal-background defaults) — 346 green in total.

## 0.9.12 — One icon everywhere, the About/F1-only default, the terminal background toggle

PATCH bump from the identity-and-installation refinement round after
0.9.11: the app ships ONE icon everywhere; the default interface changes
only through the About page and F1; the TUI gains the user-facing
"terminal background" toggle; its Settings page renders one row per line
inside a full-height frame; and the About page names the program in its
title with no image.

### Changed — one icon everywhere

- **`assets/icon.png` is THE app icon.** The appearance-aware
  `assets/icons/light.png` + `dark.png` pair was retired: the old
  `dark.png` was renamed to `assets/icon.png` (so the dark artwork is the
  default) and `light.png` was deleted. The GUI window icon, the in-app
  About brand block, the `.desktop` entry, the desktop shortcut and the
  AppImage's own icon all render this one image in every colour scheme —
  the window icon no longer swaps when the light/dark mode changes.
  `build.sh` checks for the single icon, the AppImage carries it, and the
  Core (`platform::app_icon_bytes`) and GUI (`gui_assets`) build scripts
  embed it.

### Changed — the default interface belongs to About/F1 only

- **The installer's Default Interface section is gone** (both bootstrap
  screens). The GUI Requirements page drops its Default Interface island;
  the Run actions moved into that slot as BARE buttons — no Island card, no
  Recheck action — and Run GUI / Run TUI now wear the SAME primary colour
  (previously Run GUI alone was accented). The TUI Requirements screen
  drops its DEFAULT INTERFACE row the same way: the actions are just
  `[ Run GUI ] [ Run TUI ]` under RUN, with the unavailable notes beside
  them. Running a frontend from the installer never rewrites the saved
  default any more — completing the setup only records the setup itself.
- **The TUI Settings GENERAL tab is gone** with its only row (Default
  interface). The categories are now Appearance · Monitoring · VPN ·
  Scanning · Security. The saved default interface changes only through
  the About page's action and F1 — exactly as agreed.

### Changed — TUI Settings layout

- **One row per line.** The value rows no longer pair two per visual row on
  wide terminals — each setting owns its line under the tabbed sections.
- **The frame fills the whole terminal height** like the other full pages:
  the Settings island stretches down to the shortcut footer instead of
  closing early with blank slack below.

### Added — the terminal background toggle (TUI)

- **Settings → Appearance → "Terminal background"**, values `custom` and
  `default`. `default` keeps the terminal's OWN configured background
  colour (e.g. kitty's) everywhere — nothing is painted; `custom` paints
  the theme's own surfaces, light colours in the Light appearance and dark
  colours in the Dark one. The choice is stored PER APPEARANCE and the
  shipped state preserves today's behaviour exactly: Light ships `custom`
  (painted), Dark ships `default` (the terminal's own background). The
  whole frame repaints the moment the toggle flips.

### Changed — the About page title (TUI)

- **The frame title is the program name** — `─ ✿ Sakura NetScope ─`
  instead of `─ ✿ About ─` — read from the new shared
  `sakura_netscope_core::APP_NAME` constant (never hardcoded), with the
  sub-tabs titled `Sakura NetScope · Shortcuts/Install/Uninstall`.
- **The picture is gone.** The v0.9.8–0.9.11 Kitty graphics icon block
  (and its whole `kitty` adapter module, transmit/place/delete machinery
  and reserved blank cells) was removed: the identity block leads with the
  `✿ Sakura NetScope` brand line — also from `APP_NAME` — and the facts
  follow directly.
- The shared `APP_NAME` constant now also feeds the desktop entry's
  `Name=` line.

## 0.9.11 — Mirror ranking & Space, tabbed Settings, the SSH island pair, separated stats/diagnostics islands

PATCH bump from the interface refinement round after 0.9.10: the System
Mirrors page names the distro in its title from the very first paint, ranks
its mirrors best-to-worst and tests/stops them with Space; the TUI Settings
page becomes a tabbed layout (centred category buttons walked with Tab); the
SSH page splits into side-by-side SSH + Server Information islands; the
Configs stats and the About diagnostics each move into their own island;
"fetch remote" fetches the saved sources directly; the global CTRL map gets
its theme colours back; and the Kitty About icon survives repeated visits.

### Changed — System Mirrors (TUI)

- **The OS identity rides the page title** — `─ ✿ System Mirrors -
  EndeavourOS (x86_64) ─` — and it is there from the FIRST paint: the app
  preloads the disk-read discovery scan (every mirror `WAIT`, no network)
  at startup and on screen entry, so the distro is named before any test
  round, not only after one.
- **Space owns the test round (start/stop), replacing `r`.** Pressing Space
  starts the probes; pressing it again mid-flight ABORTS the round and keeps
  the partial results (the entries flip to TESTING one by one and the live
  ranking settles as probes land). The scan task's abort handle is retained
  in the screen state; a natural completion clears it.
- **The mirror list ranks best-to-worst**: reachable mirrors first sorted by
  latency, then untested ones, then the failures — recomputed on every
  repaint so the list orders itself live while testing. `↑/↓` scrolls.

### Changed — the tabbed Settings page (TUI)

- **The categories are TABS.** A centred button row (Appearance · General ·
  Monitoring · VPN · Scanning · Security, the same order the GUI Settings
  sidebar uses) sits at the top of the page like the About action row;
  Tab/Shift+Tab walk the sections, Up/Down walk the section's rows,
  Left/Right keep adjusting values. The dashed category headers and the one
  long scrolling list are gone — each section renders alone, two value rows
  per visual row on wide terminals as before.
- **The VPN manager letters are scoped to the VPN tab** — `a` no longer
  opens the folder prompt while the Appearance section is on screen.

### Changed — the SSH island pair (TUI)

- **Server facts get their own island.** On terminals ≥76 columns the top
  area splits side-by-side: SSH (the action buttons) in the narrow ~1/4
  column and SERVER INFORMATION (server/service/listen/client/agent/keys +
  the live sessions) in the wide ~3/4 column, equal heights; Device History
  keeps the full width below. Narrow terminals keep the stacked composition.

### Changed — separated islands & the saved-source fetch

- **The Configs stats moved OUT of the Configs island** into their own
  STATS island pinned above the shortcut footer — the links browser inside
  the main island gets the room back (v0.9.11 `draw_screen_with_islands`).
- **"Fetch remote" fetches the SAVED sources directly** — the same enabled
  remote subscription sources the Settings VPN section manages (exactly
  what the GUI's Remote button fetches), no URL prompt in between. The
  fetch note lands on the Configs page and the fetching state clears when
  the round completes.
- **The local scan runs only from its button.** The GUI's first-visit
  auto-scan effect (v0.9.1) is removed — entering the Configs page never
  starts a filesystem scan by itself, in either frontend (the TUI was
  already button-only).
- **The About diagnostics ride in their OWN island** below the identity
  frame, and the verdict groups are ordered most-attention-first: MISSING,
  then ALTERNATIVE INSTALLED, then AVAILABLE — each under a coloured group
  header with its count.

### Fixed

- **The Kitty About icon survives repeated visits.** Leaving the screen
  deletes the transmitted image data from the terminal's memory, but the
  cached "already transmitted" flag stayed set — so a later visit placed an
  image id the terminal no longer held and the icon never came back. The
  flag now resets on every delete, so each visit re-transmits and re-places.
- **The global CTRL map is themed again.** The chords (`CTRL + f`, the
  digits) render in the theme's bold pink — the same accent the About
  shortcut list and the selected buttons use — while the words and
  separators keep the muted footer gray; the v0.9.8 all-gray map read as
  colourless. Monochrome terminals keep their Reset-only constraint.

## 0.9.10 — The AppImage F1 switch, find-first footer, VPN settings, About diagnostics

PATCH bump from the interface round after 0.9.9: the F1 frontend switch no
longer crashes midway when the app runs from the combined AppImage, the
persistent shortcut footer leads with the global find chord and puts every
page's own keys ABOVE the global map, the About page renders full-width and
carries the Diagnostics manifest, the TUI Settings gains the VPN category
(proxy + scan folders + remote sources) with a sectioned two-column layout,
and the Configs page moves its statistics into a bottom island with the live
state in the title.

### Fixed — the F1 interface switch under AppImage (§21.10)

- **The switch now re-executes the .AppImage FILE, not a binary inside the
  temporary mount.** A process launched from the combined AppImage runs from
  a temporary `/tmp/.mount_*` FUSE mount whose lifetime ends with the
  process tree the AppImage runtime started — the runtime unmounts when
  that tree exits (§14: never depend on a temporary AppImage mount after
  exit). The v0.9.9 vehicle spawned the sibling frontend binary from inside
  that mount and exited immediately after, so the restarted frontend lost
  its mount midway through loading: the switch "crashed in the middle" and
  the GUI never opened. When the `APPIMAGE` environment names the
  still-existing image file, the switch now spawns THE APPIMAGE ITSELF with
  `--gui`/`--tui`: a fresh runtime instance mounts a fresh payload owned by
  the restarted process tree, and the caller's exit can no longer pull the
  rug out from under the destination. Plain installations (cargo target
  dir, copied binaries) keep the v0.9.9 vehicles: the GUI binary directly,
  the launcher for a TUI destination.
- **The AppImage route cannot land in the first-run wizard.** Because the
  image routes through its launcher, the switch refreshes the persisted
  setup record first (the switch already gated the destination's mandatory
  requirements — the exact facts the record persists; the launcher does the
  same for an explicit frontend flag that reaches the product UI).
- **A dying restart leaves a trace.** The spawned vehicle's stderr is
  mirrored into `<cache>/frontend-restart.log` (truncated per restart), so
  a restart that fails on an exotic host is diagnosable instead of
  vanishing into the null stdio.

### Changed — the two-part shortcut footer (every screen)

- **The map leads with the global find chord.** The navigation map now
  reads `CTRL + f find · 1 dashboard · 2 mirrors · 3 configs · 4 speedtest
  · 5 traffic · 6 ssh · 7 settings · 8 about` — the one action that is not
  a page destination is advertised exactly where every chord is listed
  (Ctrl+F stays the first entry of the shared registry the Shortcuts
  reference page renders).
- **The page's own keys sit ABOVE the global map.** The two-part area that
  closes every screen now renders the screen's contextual row FIRST and the
  global CTRL map underneath, so the page-specific shortcuts always sit
  above the persistent global chords (the map is the frame's last row). The
  transient error line replaces the contextual row — the CTRL map itself
  stays visible under every error.

### Added — the About page Diagnostics manifest (§22.17)

- **The About page renders full-width** like every other screen (no more
  centred box) and closes with the DIAGNOSTICS block — the terminal face of
  the GUI About page's Diagnostics island: a summary line (`N of M tools
  available`, counting installed tools plus covered-by-alternative ones
  exactly like the GUI) and one row per optional tool with its
  available/alternative-installed/missing verdict. The manifest is
  collected on screen entry and `r` rechecks it — the GUI page's Recheck
  action.

### Added — the TUI Settings VPN category (§22.9 parity)

- **VPN joins the category row** (Appearance → General → Monitoring → VPN →
  Scanning → Security), mirroring the GUI Settings VPN tab: the NetScope
  proxy rows (hostname / port / type / proxy-for-probes / speed-test proxy
  — the old `ROUTING & DNS` group), the `remove originals after
  converting` switch, the local scan-folder manager and the remote
  subscription-source manager — all through the same `ConfigPreferences`
  persistence the GUI edits.
- **The managers:** `a` adds a scan folder (validated against the
  filesystem), `d` restores the default folders, Enter/`x` removes the
  selected folder; `s` adds a source (name then URL prompts, http/https
  validated), `t` toggles a source, `f` refreshes the selected source, `r`
  refreshes every enabled source (fetches fold their outcome into the
  persisted source status and the extracted links merge into the Configs
  browser, exactly like the GUI refresh), `x` removes the selected source.
- **The settings menu is sectioned and two-column.** Consecutive value rows
  of one category share a visual row (left + right cell) under dashed
  full-width category headers, so the list no longer stretches as one long
  single column down the left edge; Up/Down walk the reading order and
  Left/Right keep adjusting the selected value. Narrow terminals (<80
  columns) fall back to the single column.

### Changed — the Configs page statistics island

- **The live state rides the page title.** The old body state line and its
  `NPVT / NPVS / JSON / YAML subscriptions` caption are gone; the title now
  reads `─ ✿ Configs - ready ───` (scanning/fetching while a run is in
  flight).
- **The statistics close the page inside their own island.** `STATS` moved
  from the top of the page to the very bottom, wrapped in its own framed
  island (two compact rows: links/local/remote/files/converted and
  failed/locked/unsupported/directories), giving the links browser the
  room the top of the page used to spend.

### Fixed — the release build itself

- **Two compile errors in `sakura-netscope-tui`** shipped in the first
  0.9.10 cut: the settings category filter compared `&str` with `&&str`
  (`E0277` — the guard now dereferences the category), and the error-line
  replacement indexed `frame` with a mutable borrow while measuring it
  (`E0502` — the last index is bound to a local first).
- **Three stale tests pinned to pre-0.9.10 shapes** were re-aimed at the
  shipped structure: the dashboard unit test still asserted the
  `CTRL + 1 dashboard` map lead (now `CTRL + f find · 1 dashboard`, with
  the footer-order comments), the §22 multi-frontend Settings contract
  still read the retired 2-tuple ROWS (`("Theme", "appearance")`) and the
  index-based `4 => "GENERAL"` header mapping (it now asserts the same
  invariants against the stable-id rows `(SettingId::…, label, category)`,
  the `CATEGORY_ORDER` sequence appearance → general → monitoring → vpn →
  scanning → security, the NetScope proxy row riding the `vpn` category,
  and keeps the no-duplicate-GUI-window-editors guarantee), and the About
  icon-block test still required the brand row to start with a blank
  (the centred v0.9.9 layout's padding). The full-width frame leads the
  row with the Island border instead, so the test now asserts the exact
  prefix — border, frame padding, the 10 blank reserved icon cells, the
  blossom — before the brand, with the anchor checks unchanged. The whole
  suite (core 238, TUI 88, launcher 5 — the GUI crate is untouched and
  byte-identical to 0.9.9) was compiled and run green before release.

## 0.9.9 — Kitty icon ghosts, the F1 switch wizard hijack, the GUI white flash

PATCH bump from the terminal bug round after 0.9.8: the About icon no longer
paints stray unscaled copies over the text, the F1 interface switch opens the
destination app (never the first-run wizard) and can be repeated indefinitely,
a failed GUI-side switch explains itself on every page, and the GUI window
appears already themed instead of flashing white.

### Fixed — the Kitty About icon (§22.17)

- **The image transmission no longer displays anything.** The transmit action
  was `a=T` — "transmit **and display**" — so every transmission ALSO
  displayed the raw 96×96 image at whatever cell the cursor happened to sit
  on after the frame repaint: unscaled (no `c`/`r` cell sizing) and at the
  default z-index (above the text layer). That painted a stray oversized
  icon over the About fact rows / the screen bottom and left it there —
  the "the image is messed up and stays when I switch pages" report. The
  transmission is now `a=t` (transmit ONLY); the image stays invisible until
  the explicit placement shows it.
- **Placements replace instead of stacking.** The placement now carries a
  fixed placement id (`p=1`): every About repaint REPLACES the previous
  placement instead of adding another one, and when the anchor moves
  (terminal resize, a note row appearing) the old placement is replaced —
  never left behind as a ghost. Leaving the About screen still deletes the
  placement (`a=d,i=71,d=i`).

### Fixed — the F1 interface switch (§21.10)

- **A GUI destination restarts DIRECTLY into the GUI binary.** The switch
  used to spawn the launcher, whose first-run layer hijacked the restart:
  the persisted setup record pinned the exact app version, so after every
  version upgrade (0.9.7 → 0.9.8 → …) the record no longer matched and F1
  opened the Requirements WIZARD instead of the app — closing the wizard
  without completing it left the record stale, so every later switch landed
  in the wizard again ("the switch crashes" / "it gets stuck and never
  changes"). The switch's requirements gate has already validated the
  destination, so the product UI is what opens now.
- **A TUI destination still restarts through the launcher** — without a
  controlling TTY the launcher's validated terminal adapter is what opens
  the Sakura-identified terminal window, and the TUI launch path never
  shows the wizard.
- **The setup record no longer pins the app version.** A version bump alone
  no longer invalidates the record (and no longer re-opens the first-run
  wizard on ordinary launches); only a genuinely NEW mandatory requirement
  id — one the recorded set lacks — re-triggers the screen.
- **A failed GUI-side switch now explains itself on EVERY page.** The error
  note used to render only inside the About page, so an F1 failure triggered
  from the dashboard or any other page was invisible — F1 appeared to do
  nothing. A status toast (bottom of the window, error-coloured,
  click-to-dismiss) now shows the explanation wherever the switch failed;
  the About page keeps its inline note.

### Fixed — the GUI startup white flash

- **The window is created hidden and revealed already themed.** The GTK
  window used to appear with its default white surface for ~250 ms before
  the WebView painted the themed canvas. `main` now creates the window with
  `with_visible(false)` and a `RevealWindow` component — mounted by both
  startup roots (the product shell AND the bootstrap Requirements screen) —
  shows the window once the first themed frame has been painted.

## 0.9.8 — The two-part shortcut footer on every screen

PATCH bump from the terminal test round after 0.9.7: the shortcut footer
becomes a permanent two-row area on EVERY screen, the footer's colour is
one uniform muted gray, the self-invented status echoes are gone, and the
About identity block leads with the program icon at the Island's top-left.

### Changed — the shortcut footer (every screen)

- **The modifier now joins the first chord with `+`.** The navigation map
  reads `CTRL + 1 dashboard · 2 mirrors · 3 configs · 4 speedtest · 5
  traffic · 6 ssh · 7 settings · 8 about` — `CTRL + 1` reads as the chord
  it is, the remaining entries ride the `·` separators. One row whenever
  the map fits; a second (wrapped) row only when it cannot.
- **The map is shown on EVERY screen, not only the dashboard.** Mirrors,
  Configs, Settings, Find, Glossary, Details, Diagnostics, Speed Test,
  Traffic, SSH and About all close with the same two-part area:
  the shared navigation map first, the screen's own contextual row below
  (`r test mirrors   Esc / t back`, `Up/Down select   Left/Right change
  …`, …). The chords are always visible, on every tab.
- **One uniform colour.** The whole shortcut area — map and contextual
  rows — uses the same muted gray the contextual rows always used; the
  old green/cyan accent mix on the map is gone.
- The dashboard gained its own contextual row
  (`Tab panels   Up/Down select   Enter details   Space pause   +/- interval`),
  and every screen's layout math reserves the map's rows so no footer is
  ever pushed off-screen.

### Removed — the footer is shortcuts-only

- The transient status echoes invented in 0.9.7 are gone: the theme name
  on theme switch, the language code, `Refresh interval: …s`,
  `privacy mode ON/off`, `refreshing…` and `nothing selected to copy` no
  longer overwrite the footer. Those changes are visible on screen the
  moment they happen (palette, language, masked addresses), and the
  Settings row shows the theme name.
- The transient line survives as an ERROR-ONLY channel: a blocked or
  failed F1/About/Settings interface switch still explains itself in red
  for three seconds, then the shortcuts return.
- Settings validation errors (`Invalid proxy hostname/port`, the missing
  GPG, the blocked proxy toggle) moved INTO the Settings Island as a red
  note row under the list — where the edit happened — instead of the
  footer.

### Changed — About identity block

- The program icon (Kitty graphics) now owns the Island's TOP-LEFT corner
  with the product brand beside it on the icon block's middle row, and
  the fact rows (Version, Platform, Frontends, Toolkit, Language) below
  the whole block. Previously the icon sat centred above the brand.

## 0.9.7 — Restart-based interface switch, Configs page, Kitty icon

PATCH bump driven by the terminal-frontend test round after 0.9.6: F1's
interface switch becomes a real restart through the launcher, the TUI
footer loses its extra words, the Configs page gets a proper screen, the
About page shows the program icon on Kitty, and the Light appearance fixes
the invisible default-foreground texts and the title-bar colour mismatch.

### Fixes — interface switch (§21.10)

- **F1 is now a restart, not an in-place handoff.** Pressing F1 (or the
  About `Switch to GUI` action, or flipping `Default interface` in Settings)
  runs ONE shared routine: gate the destination, flip and persist the saved
  `default_interface`, spawn the `sakura-netscope` launcher detached, and
  exit the current frontend. The launcher re-reads the saved default and
  opens the destination fresh on its home screen — the app closes once and
  reopens in the new default. The GUI side (F1 / `Switch to TUI`) runs the
  same Core routine in the opposite direction, opening the terminal
  interface in a terminal window through the validated adapter.
- The old inter-process handoff record / acknowledgement / timeout dance is
  gone entirely: no ack files, no 20-second waits, no stuck `in-flight`
  state. A blocked or failed switch explains itself on screen and leaves
  the saved default exactly as it was.

### Fixes — keyboard

- **`Ctrl+3` reaches the Configs page on every terminal.** Two encodings
  were broken: terminals that report modifier chords by their legacy C0
  control code send `Ctrl+3` as the ESC control code (`CSI 27;5u`) — the
  decoder dropped it; and Persian/Arabic-Indic digit layouts deliver the
  layout's own digit glyph, which never matched `is_ascii_digit`. Both now
  decode onto the shared `Digit3` physical code, so the third sidebar
  destination opens from any layout or reporting convention.
- `Ctrl+Space` (the registry's pause chord) was unreachable — the space
  character never mapped onto the `Space` physical code. It resolves now.

### Fixes — Light appearance

- Texts without an explicit foreground (the Find query, results, the frame
  brand, plain rows) were invisible in Light mode on terminals configured
  for a dark session: the terminal's default foreground is light, the
  painted canvas is light. The paint pass now resolves every default-fg
  cell to the theme's text colour in Light mode.
- The panel title strips painted a separate elevated surface and read as a
  differently-coloured box around every title. They now paint the same
  interior (Island) surface as the body rows — one panel, one colour.

### Changed — Dashboard footer

- The two-row footer is now ONE compact row with no extra words:
  `CTRL · 1 dashboard · 2 mirrors · 3 configs · 4 speedtest · 5 traffic · 6
  ssh · 7 settings · 8 about` — the modifier word sits directly beside the
  shortcuts, no brand, no `modifier = …` declaration. The map wraps onto a
  second row only when the entries cannot fit, and only then clips whole
  entries behind an ellipsis. Transient status notes ride the footer row.

### Changed — Configs screen

- The Configs page is a proper screen now, mirroring the GUI page: a live
  state line (READY / SCANNING / FETCHING), a TOOLS action row (scan local /
  fetch remote / copy all / clear) with arrow selection and Enter to run, a
  remote-subscription URL prompt, the full scan statistics (links, local /
  remote, files, converted, failed, locked, unsupported, directories), a
  scrollable extracted-links browser and the per-file conversion results.

### Changed — About

- On Kitty (the declared terminal baseline) the About page shows the
  program's own icon: the appearance-aware embedded artwork is downsampled
  and transmitted through the Kitty graphics protocol, then placed over a
  reserved blank block above the brand — under the text layer but above
  cell backgrounds, so both appearances show it. Terminals without the
  protocol keep the plain text identity block.

## 0.9.6 — TUI shortcut footer, GUI-parity About, real-engine Speed Test

PATCH bump for the terminal-frontend round after 0.9.5: the dashboard's side
Hints Island is retired in favour of a persistent Sakura NetScope shortcut
footer, the About page mirrors the GUI's info block and four-button row, the
Speed Test screen is wired to the same engine features the GUI page drives,
and the terminal Settings list drops the GUI-window-only rows.

### Fixes — frontend handoff, first-run and Light appearance

- Automatic first-run Install/Setup is GUI-only. The TUI now starts directly;
  the explicit `--requirements` command and mandatory-runtime recovery remain
  available when needed.
- `F1` now saves the other frontend as the default for subsequent ordinary
  launches. A failed handoff restores the previous preference; the About page
  switch remains session-only. The source TUI exits as soon as the destination
  acknowledges readiness, instead of waiting for another key event.
- Kitty's app-owned TUI window disables its close confirmation so the frontend
  handoff can close it cleanly.
- TUI Light appearance now paints both the terminal canvas and the text spans
  inside Islands, not only their padding cells.
- Updated stale multi-frontend contract tests to follow the v0.9.6 Blueprint's
  four-action TUI About row and the actual `General` settings group position.
- Made the three TUI frontend-switch source contracts whitespace-insensitive, so
  `rustfmt` line wrapping cannot report false failures for About, F1 or Settings.

### Changed — Dashboard

- The side **Hints Island is gone**. Its place is taken by a persistent
  two-row footer at the very bottom of the screen: row one carries the
  product brand and the modifier declaration (`✿ Sakura NetScope · modifier
  = CTRL`); row two carries the `Ctrl+1…Ctrl+9` destination map
  (`dashboard = 1 · mirrors = 2 · configs = 3 · speedtest = 4 · traffic = 5 ·
  ssh = 6 · settings = 7 · about = 8`), generated from the same canonical
  `sidebar_pages()` registry the GUI sidebar digits use — the TUI now
  advertises exactly the GUI's navigation chords. Narrow terminals clip the
  rows to the measured width; a transient status message rides the brand
  row so the destination row never leaves the screen.
- The bare-letter page mnemonics (`w` speed test, `h` SSH, `v` traffic, `t`
  mirrors, `d` diagnostics, `s` settings) are retired with the hints box —
  every page destination now rides the shared registry chords, exactly like
  the GUI. The non-mnemonic dashboard controls stay: arrows/Enter selection
  and details, Tab panel focus, Space pause, `+`/`-` interval, `p` privacy
  and the sanctioned `q`/`Q` quick-quit alias of `Ctrl+Q`.
- The main box owns the full terminal width again (the 118-column
  Hints-beside split is gone).
- IP-egress rows (`Public IP`, `Direct IP`, `Proxy IP`) show the **location
  name only** — `Tehran, Iran` instead of `Tehran, Iran ~ 2a02:…`; the raw
  address stays reachable through Copy and the details view.
- Panel titles longer than the measured frame are truncated to the frame
  width, so title rows can no longer overflow on 40-column terminals (the
  declared family minimum).

### Changed — About

- The TUI About page mirrors the GUI composition: an identity block (brand,
  version, platform, frontends, toolkit, current language) above a
  **four-button action row** — `Install`, `Uninstall`, `Glossary` and
  `Switch to GUI` — arranged horizontally, moving with the arrows/Tab and
  activating with Enter. The Shortcuts reference remains a full
  registry-backed page, reached through the shared `Ctrl+Shift+S` chord and
  global Find.

### Changed — Speed Test

- The screen is wired to the same engine features the GUI page drives,
  instead of a terminal-only mini presentation: GLOBAL/LOCAL region buttons,
  a live "testing · phase · endpoint · Mbps" indicator, and a result block
  that matches the GUI's rows (scope label from the run itself, download,
  upload, **latency, jitter**, data used with ok/tested counts and the
  completed time).
- The static "Test servers" list is replaced by the **Endpoint Health**
  browser — the same health-file rows the GUI renders (scope, direction,
  host, HTTP code, status), auto-loaded on screen entry, refreshed after
  every run and by `r`; the WORKING/ALL mode chips (toggled with `m`) drive
  the run's candidate selection exactly like the GUI's filter chips.
- The empty scope default is now a real `global` value; the results table
  no longer hardcodes an "INSIDE/LOCAL" label for GLOBAL runs.
- The footer no longer advertises `q` as a back key (it is the app-wide
  quick-quit alias); `Esc` is the back key.

### Changed — Settings

- The GUI-window-only rows (UI scale, density, font family/size, line
  height, native title bars, window controls size/gap/order/style,
  animation level, reduced motion) are removed from the terminal Settings —
  a terminal has no GUI window to configure with them; the GUI Settings
  page remains their single owner. What remains is exactly what the
  terminal frontend and the shared product behaviour consume.

### Changed — documentation

- The family Blueprint's TUI sections (§21.10.3, §22.3–§22.9, §22.17) now
  describe the shortcut footer, the four-button About row, the
  real-engine Speed Test surface and the terminal-owned Settings scope.

## 0.9.5 — Settings order, sliders everywhere, click-for-details traffic rows

PATCH bump for the GUI refinement round after 0.9.4: the settings pages got
a single control order (buttons → toggles → dropdowns → sliders), every
numeric box became a slider, Traffic Watch rows open a full details dialog
on click, and the network-environment hairlines between rows are gone.

### Changed — Settings

- Appearance island order: **Theme & surfaces + Window title bar** share the
  top row, **Typography + Animations** share the second row.
- Every settings island now orders its controls the same way: action
  buttons first (Add folder, Add source, …), then toggles, then dropdowns,
  then sliders. (Theme: theme/mode/density before the UI-scale slider;
  Window: the two title-bar toggles, then style/order/icon-set selects,
  then the size/gap sliders; Animations: reduced-motion before the level.)
- Every numeric setting is a **slider** now — the old type-a-number boxes
  (interval, timeout, degraded RTT, history window, parallel probes, IP
  refresh) all ride `input[type=range]` with the live value in the label.
- Monitoring: the **IP family** selector and the **DNS test host** field
  are removed from the GUI settings (they served no purpose there); the
  saved values, the probe behaviour and the TUI are untouched.

### Changed — VPN settings

- The `×` glyph button on folder and source rows is replaced by a proper
  red **Delete** action button, styled like its siblings.

### Changed — Traffic Watch

- The main table shows **name (left) + route (right)** only — the local /
  destination / state columns and the PID line under each process are gone.
- Clicking a row (or pressing Enter) opens a **details dialog** with the
  full connection record: process, PID, protocol · state, local,
  destination, route, interface and the route explanation. The "Selected
  connection" island below the table is removed.
- Escape closes the details dialog.

### Changed — Dashboard / About / Diagnostics / Sidebar

- Network environment: only the line between each column name and its items
  remains; the hairlines between the label/value rows are gone.
- About: the five action buttons on top have real spacing between them.
- Diagnostics: a missing tool whose **alternative is installed** shows a
  green "Alternative installed" state instead of a warning (xclip/xsel are
  covered by wl-copy and vice versa) and counts toward the summary.
- Sidebar: the product name in the footer is centered.

## 0.9.4 — App icon everywhere, plain-text state, slider, cleaner rows

PATCH bump for the refinement round after 0.9.3: the installed app finally
shows its own artwork everywhere, the Configs state lost its capsule, the
typography settings shrank to one slider, the hairline separators left
every page except Network Environment, and build.sh now produces exactly
one artifact — the AppImage.

### Fixed — application icon

- The About-page install flow now writes the appearance-aware pair
  (`assets/icons/light.png` / `dark.png`) as the desktop-entry artwork —
  the variant matching the desktop's current light/dark scheme — instead of
  the old neutral `assets/icon.png` placeholder, so the launcher, dock and
  desktop shortcut show the app's own icon instead of a generic gear.
- The `.desktop` entry references the installed icon by its absolute path,
  so no icon-theme lookup or cache refresh can stand between the entry and
  the icon; environments that never picked the icon up before render it
  immediately.
- The icon file is REFRESHED whenever its bytes change: re-installing after
  replacing the artwork repairs a stale icon instead of keeping it forever.
- The AppImage built by `build.sh` carries `assets/icons/light.png` (then
  `dark.png`, then the neutral icon) as its top-level icon.

### Changed — Configs page

- The Ready / Scanning / Fetching state in the island heading is plain text
  now — the rounded capsule and its pulsing dot are gone.

### Changed — Settings

- The Font family selector is gone (the saved choice keeps applying; the
  bundled Vazirmatn stays the default when present). Font size is a slider
  whose live value rides its label, with the same 11–20 px range.

### Changed — visual cleanup

- Every thin gray hairline separator left the app: island headings, section
  labels, provider/table/traffic rows, settings rows, glossary entries,
  uninstall rows, modal headings, the About brand/version rows and the
  standalone detail separators. The only place they remain is the Network
  Environment island (`env-pair` / `env-column-head` rows), where the look
  is intentional.

### Changed — build script

- `build.sh` produces exactly one artifact — the AppImage in `dist/`. The
  plain-binary, Windows-zip and macOS-app packaging paths were removed on
  purpose; the test run stays (skip with `--no-test`).

## 0.9.3 — Configs row actions, Clear/Delete, appearance-aware artwork

PATCH bump driven by the refinement round after the 0.9.2 toolbar: the
island heading is now led by the state itself, the file rows gained their own
delete action, and the product artwork follows the light/dark mode.

### Changed — Configs page

- The live indicator (Ready / Scanning / Fetching) REPLACES the "Output"
  island title — the heading leads with the state, sized like a title, and
  the old label text is gone. The output textarea is unchanged.
- **Copy all** loses its primary accent: it now has exactly the same size and
  look as every other button and rides FIRST from the left of the action
  cluster. Order: Copy all, NPV, Remote, Cancel (only while busy), Info,
  Clear.
- **Clear** (new, beside Info) empties the output and the file results in
  one go — links, rows, the Info statistics and the remote-source counters
  all return to their untouched state. Disabled while busy or when there is
  nothing to clear.
- **Delete** (new) appears in each file-results row next to the "Kept" chip
  while the original NPV/NPVT file still exists. It moves that one file to
  the app trash — the same destination the "remove after converting" switch
  uses — and the row flips to "Deleted"; a failure lands in the row's
  message column. The button disappears once the file is gone.

### Changed — application artwork

- The app icon now follows the resolved light/dark mode: the window starts
  with `assets/icons/light.png` or `assets/icons/dark.png` (embedded at
  build time, or a portable `assets/icons/` copy next to the executable) and
  swaps live when the mode changes — through the appearance setting or the
  polled desktop preference while the mode is "system". The neutral
  `assets/icon.png` remains the fallback and the desktop-entry/taskbar
  artwork, so the launcher icon never flickers. The light variant recolours
  the artwork's dark rounded square to the light-theme canvas; the flower
  itself is untouched.
- The sidebar footer keeps the product NAME only — the small image next to
  it is removed. The About page instead opens its Info island with a brand
  block above the application-version rows: the mode-aware artwork on the
  left, the product name large on the right.

### Localization

- New strings (EN + FA): `configs_clear` ("Clear"/"پاک کردن"),
  `configs_delete` ("Delete"/"حذف"), `configs_delete_failed`
  ("Delete failed"/"حذف ناموفق"). `configs_title` ("Output") is removed — the
  island no longer carries a title, and the finding menu indexes the page's
  visible "File results" section instead.

### Compatibility

- `ConfigsPage` gains `on_clear` and `on_delete_file` (a `PathBuf`) event
  props; `AboutPage` gains `appearance`. The delete path reuses
  `configs::move_to_trash`, so nothing new touches the disk format. The GUI
  brand-logo embedding (`assets/logo.png` data URI) is retired in favour of
  the `assets/icons/` pair; `platform::app_icon_bytes()` is unchanged for
  the desktop-entry installer.

## 0.9.2 — Configs island toolbar: one row, manual NPV / Remote back

PATCH bump driven by the toolbar review round: the Configs island keeps a
single header row that holds everything — the live indicator now rides at the
RIGHT of the title, and every action sits beside it. The manual local-scan and
remote-fetch buttons return under shorter names.

### Changed — Configs page

- The live indicator (Ready / Scanning / Fetching) moved from the left of the
  island title to the RIGHT side, leading the island's action cluster.
- The island is renamed from "Configuration links" to **Output**; the extra
  inner "Output" heading above the textarea is gone — the textarea starts
  directly under the island title, and the page body no longer carries a
  second label.
- The manual actions are back in the island header, next to the indicator:
  **NPV** (re-runs the local NPV source scan, the former "Scan local files")
  and **Remote** (fetches every enabled remote source, the former "Fetch
  remote"). Both disable while an operation runs; Cancel still appears only
  while busy. The automatic scan on the first visit per page-open is kept.
- **Select all** is removed — the output area is plain text and Copy all
  already covers the workflow. Copy all moves into the island header (primary
  button, disabled while there is nothing to copy) together with **Info**
  (the statistics dialog, unchanged three-by-three grid).
- The empty state no longer references the removed search box; it now hints
  at the two actions ("Scan local NPV files or fetch remote sources").

### Localization

- New `configs_empty_hint` string (EN + FA); `configs_output_title`,
  `configs_select_all` and `configs_search_placeholder` are removed from the
  shared texts. EN/FA labels: title "Output"/"خروجی", buttons "NPV"/"NPV"
  and "Remote"/"راه دور".

### Compatibility

- `ConfigsPage` gains `on_scan_local` / `on_fetch_remote` event props wired
  to the existing scan and fetch pipelines in the app shell; no settings,
  preferences or core-service changes.

## 0.9.1 — Configs page cleanup, NPV sources control, conversion parity fixes

PATCH bump driven by the follow-up review round: the Configs page sheds its
clutter, the file-safety behaviour becomes a visible user switch, the
settings categories shrink to what is actually used, and the NPV → link
conversion is re-verified against the reference implementation with four
real deviations fixed.

### Fixed — conversion parity with the reference (differential-tested)

- **sing-box Shadowsocks outbounds with SIP003 plugins were lossy.** A
  `plugin` / `plugin_opts` pair is now mapped into the `/?plugin=` URI
  parameter, and unknown sing-box fields fail closed ("Advanced
  Shadowsocks options require native sing-box JSON") instead of silently
  disappearing from the link.
- **VLESS XHTTP `extra` was dropped.** `xhttpSettings.extra` objects are now
  emitted as the `extra=` parameter, and XHTTP outbounds whose
  streamSettings cannot be represented verbatim fail closed ("XHTTP extra
  transport settings require full Xray JSON") exactly like the reference.
- **Hysteria2 node naming.** A generic sing-box tag (`proxy`) no longer
  leaks into the node name; the name resolves candidate → outbound
  name/remarks/tag → fallback, ending on `HYSTERIA2` like the reference.
- Cross-validation harness: containers and profile batteries produced by
  the reference JavaScript engine decrypt/convert to byte-identical links
  in Rust (the only intentional deviation remains the trojan-gRPC
  `serviceName` preservation from the master prompt §6).

### Changed — Configs page

- The HTTP-transport warning line, the Trash footnote, the "N links" count,
  the free-text status line next to the live indicator and the entire
  search/filter row (search box + protocol/origin/source selects) are gone.
- The red live indicator (Ready / Scanning / Fetching) moved to the left of
  the "Configuration links" island title; Cancel appears only while an
  operation runs.
- The Scan local files / Fetch remote / Refresh all / Copy all toolbar is
  removed — the local scan runs automatically every time the page is opened
  (remote sources are refreshed from Settings → VPN).
- The statistics block moved behind an **Info** button next to Select all /
  Copy all, in a dialog laid out as a fixed three-column grid (nine tiles,
  three rows of three).
- The per-link list under the output area is removed; the output textarea
  is substantially larger, and the island is titled simply "Output".
- File results show the trash outcome next to the Converted state —
  **Deleted** (original moved to Trash) or **Kept** — and the rows are
  re-laid out with a roomier grid.

### Changed — Settings

- The **General** category (Default Interface GUI/TUI) is removed from the
  GUI settings; the About action and F1 keep switching frontends.
- The **Proxy** category is removed; its single NetScope proxy island
  (hostname / port / type, monitoring-tests toggle, speed-test proxy mode)
  now sits at the very top of **VPN**.
- "Local directories" is renamed **NPV sources**; the islands stack
  vertically and their entries form two-column grids.
- New **Remove originals after converting** switch in NPV sources
  (default ON). Turning it off keeps converted `.npvt` originals in place;
  the File results list reflects the outcome per file.
- Remote source rows: the action buttons (disable/refresh/info/remove) sit
  horizontally below the status and URL, the status pill carries the real
  error text (e.g. "HTTP 404", or "OK"), and the former Edit button became
  an **Info** dialog combining the editable name/URL with the live details
  (status, last checked, valid/invalid counts, last error, enabled).

### Compatibility

- `ConfigPreferences` gains `remove_after_converting` (serde default true),
  so existing preference files keep the previous behaviour; the scan result
  gains a `trashed` flag. Settings search deep-links for the proxy rows now
  target the VPN category.

## 0.9.0 — Complete NPVT/NPV conversion, Configs operations, Settings → VPN

MINOR bump: the Configs module grows its full verified conversion engine and
the missing management surfaces from the master prompt. The headline fix:
**NPVT and NPV conversion now actually works** — legacy NPVT1/NPVTSUB1
containers are decrypted with the ported white-box cipher and their profiles
are converted into standard share links, end to end.

### Added — shared core conversion engine

- **NPVT1 / NPVTSUB1 legacy container support.** The fixed white-box cipher
  of the NPV Tunnel container format (T-box layers, CTR mode) is ported to
  Rust verbatim from the MIT-licensed reference converter, with keystream
  vectors generated from the reference JavaScript implementation as
  regression locks. Containers are detected by content marker, chunks are
  decrypted locally, and profile payloads flow through the same verified
  pipeline as every other source. Successfully converted `.npvt` originals
  move to the Freedesktop Trash (isolated roots in tests); failed, partial,
  empty, unsupported and locked files are always preserved.
- **NPVO1 open export support.** `NPVO1` documents (including ones using a
  `.npvs` extension) are imported strictly: `npvs1:` fields are decoded
  recursively, every profile must pass the verified field mapping, and
  links are withheld (not faked) when any profile is unmappable.
- **Encrypted NPVS inspection.** Gen-1/Gen-2 envelopes are recognised
  structurally and reported as locked with their advertised unlock methods;
  no password guessing, no key fabrication, no bypass.
- **Xray / V2Ray / sing-box JSON → links.** Outbound configs (`vnext`,
  `servers`, streamSettings incl. REALITY/WS/gRPC/TLS fields, embedded
  `v2rayJson` strings, NPV `v2rayProfile` wrappers, flat profile objects)
  convert into VLESS/VMess/Trojan/Shadowsocks/SOCKS links with a strict
  AnyTLS and Hysteria2 subset. Unmappable fields fail closed with a reason
  instead of being dropped.
- **Restricted Mihomo/Clash YAML + JSON support.** The reference's verified
  YAML subset (no anchors/aliases/tags/tabs) parses `proxies:` documents;
  basic VLESS/VMess/Trojan/SS nodes with TCP or simple WS transport convert
  to links, everything else reports why it cannot.
- **Boundary-aware link extraction + Base64 subscriptions.** `wss://`
  inside JSON can no longer be misread as `ss://`; VMess base64 links,
  2022-blank Shadowsocks userinfo and IPv6 literals survive; deduplication
  folds additional sources into per-link attribution.

### Added — Configs page

- Full operation state machine: scanning/fetching with live progress
  (current directory, directories visited, files discovered/converted/
  failed/locked/unsupported/extracted), cooperative cancellation for both
  scanning and fetching, and success/partial/empty/error/cancelled states.
- A large readonly multiline output area (LTR, one link per line, select
  all), per-link copy buttons, copy-all, live search plus protocol, origin
  and source filters, a runtime statistics grid, and a per-file results
  list with status pills and reasons.
- HTTP (non-TLS) sources show a visible warning.

### Added — Settings → VPN

- **Local Directories:** add via a native folder picker (rfd 0.17 with the
  xdg-portal feature — the exact pin dioxus-desktop already ships), remove,
  restore defaults, availability badges; recursive scanning still covers
  every nesting level.
- **Remote Sources:** add/edit/remove, enable/disable, refresh one, refresh
  all enabled, and live per-source status (ok/partial/empty/error/
  unsupported/not-checked/disabled) with last-checked time, valid/invalid
  counts and error text — persisted after every fetch.

### Tests

- 181 core unit tests (cipher vectors, container round-trips, NPVO1
  strictness, locked NPVS preservation, field preservation, Trash
  fixtures, preference lifecycle) plus 8 remote-source tests against a
  local mock HTTP server, and the existing contract suites.

# Changelog

## 0.8.0 — F1 frontend switch, immediate Default Interface, one window identity

MINOR bump: three owner-requested workflow capabilities on the existing
multi-frontend core, plus the window-identity work that makes both frontends
present ONE application to the desktop.

### Added

- **F1 switches the running frontend (GUI ↔ TUI).** The shared shortcut
  registry binds plain F1 to the new `SwitchInterface` action — the same safe
  §21.10 handoff the About `Switch Interface` action runs (requirements gate,
  view-context record, readiness acknowledgement, rollback on failure), so
  the keyboard path can never fork from the menu path. The TUI resolves F1
  through `TuiKey::shared_action` (the registry's no-modifier lookup for
  character-free function keys) instead of a renderer-local branch; the GUI
  WebView listener dispatches the same binding id. The Shortcuts reference
  page remains reachable on Ctrl+Shift+S and through the About action row.
  A switch request while a handoff is already waiting is ignored
  (`handoff_in_flight` in the TUI, `switch_busy` in the GUI), so an impatient
  second F1 never launches two destination frontends.
- **Changing `Default Interface` switches immediately.** In both frontends
  (GUI Settings → General, TUI Settings → GENERAL), choosing the OTHER
  frontend saves through the shared settings path and then runs the same
  handoff — the new default is persisted before the destination takes over.
  Choosing the currently running frontend only updates the saved default.
  The TUI status line is now rendered on every screen (it replaces the hints
  footer for its 3 s lifetime), so blocked switches explain themselves where
  they were requested, not only on the dashboard.
- **One window identity for both frontends.** `platform::APP_WINDOW_IDENTITY`
  (`sakura-netscope`) is now the single canonical window identity: the GUI
  sets its GTK prgname to it before the first window is realized (GTK3
  derives the Wayland `app_id` and the X11 `WM_CLASS` instance from
  `g_get_prgname()` — verified against `gdkwindow-wayland.c` in gtk-3-24),
  and every terminal emulator the Core can spawn for the TUI receives the
  matching class/app-id flag (`kitty --class`, `alacritty --class`,
  `ghostty --class=`, `foot --app-id=`, `wezterm start --class`,
  `xfce4-terminal`/`mate-terminal`/`gnome-terminal`/`tilix --class=`,
  `xterm -class`, `urxvt -name`). Together with the desktop entry's
  `StartupWMClass=sakura-netscope`, docks and taskbars group BOTH frontend
  windows under the application's own icon instead of the terminal's default
  icon. Terminals without a class override (konsole, kgx, ptyxis,
  x-terminal-emulator) keep their own identity — a documented limitation;
  no terminal is bundled into the AppImage (see the owner discussion: the
  bundled-terminal idea loses the user's own fonts/themes and inflates the
  artifact; the class-based identity is the platform-native mechanism).

### Changed

- The `default_interface_note` setting footnote is now localised (EN/FA)
  instead of inline English, and describes the immediate-switch behaviour.
- `desktop_entry_contents` is public so the multi-frontend contracts can pin
  the StartupWMClass identity.

### Contracts

- `f1_resolves_the_shared_switch_action_in_the_one_registry`,
  `tui_dispatches_f1_through_the_registry_without_a_local_branch`,
  `the_tui_settings_switch_runs_the_shared_handoff_immediately`,
  `the_gui_general_settings_switch_runs_the_same_handoff`,
  `every_frontend_window_carries_the_one_product_identity` pin the new
  behaviour; the 4.1.0 chord-set test now lists `switch-interface`.
- `terminal_windows_carry_the_product_window_identity` pins the per-terminal
  class mapping, including the empty-args terminals.

## 0.7.1 — hermetic handoff decision test, run-from-source docs

PATCH bump: no behaviour change in any shipped binary — one test and the
developer documentation are corrected.

### Fixed

- `services::handoff::tests::switch_decision_blocks_on_missing_gui_runtime`
  depended on the host's installed runtimes and failed on a normal Linux
  desktop with WebKitGTK present: there the requirement gate legitimately
  passes, while the `cargo test` harness binary in `target/debug/deps` has no
  sibling `sakura-netscope-gui` next to it, so `decide_switch` correctly
  returned a `frontend-binary` block the old assertion refused to accept.
  The decision matrix now lives in the hermetic
  `handoff::decide_from(destination, missing, binary)` and is pinned by
  host-independent tests: a missing GUI runtime blocks with the exact
  requirement id even when the destination binary exists; a satisfied gate
  with no sibling binary blocks with `frontend-binary`; a satisfied gate with
  a sibling binary proceeds. `decide_switch` keeps its signature (both
  frontends are untouched) and gains a live coherence test that holds on
  every host.
- Consequence of the above: `cargo test --all-targets` previously aborted at
  the core library binary on WebKitGTK-equipped machines, masking the
  contract, TUI and launcher suites; the full run now completes.

### Documentation

- `PLATFORM_SUPPORT.md` gains a "Running from source" section: the workspace
  is virtual with three co-equal binaries, so a bare `cargo run` cannot pick
  one and Cargo has no `default-run` key for virtual manifests (verified
  against 1.99). Use `cargo run --bin sakura-netscope` (launcher),
  `--bin sakura-netscope-gui` or `--bin sakura-netscope-tui`. Narrowing
  `default-members` to a single crate was rejected: it would silently stop
  root-level `cargo build`/`cargo test` from covering the whole workspace.

## 0.7.0 — Blueprint 4.1.0: equal 1:1 frontends, Requirements screen, Switch Interface

Migrated the product onto the Sakura Multi-Frontend Family Blueprint 4.1.0.
MINOR bump: everything a 0.6.x user had keeps working; the new capabilities
are additive and the persisted settings schema is unchanged.

### Multi-frontend parity (§§0–3, 9.4, 21.6, 22)

- GUI and TUI are now formally equal, 1:1-capability frontends of one
  product: the same pages, panels, settings, actions, dialogs, data,
  validation, Find index and workflows, with only presentation/input
  mechanics adapted. A new `multi_frontend_contracts.rs` test file pins the
  parity surface (About action row, Settings schema, shared chords, Esc
  semantics, first-run gating, handoff) against both frontends' sources.
- One shared shortcut registry now drives both input adapters: the TUI
  decodes Crossterm events onto the same physical-code vocabulary
  (`TuiKey::shared_action` → `chord_action_for`) the GUI's WebView listener
  matches, so a chord can never fork between renderers.
- The cross-frontend chord set is implemented in both frontends:
  `Ctrl+1…Ctrl+9` (canonical page registry destinations), `Ctrl+F` (Find),
  `Ctrl+Q` (safe quit), `Ctrl+0` (About), `Ctrl+,` (Settings), `F1`
  (Shortcuts), `Ctrl+C` (Copy — never SIGINT/cancel in the TUI), `Ctrl+V`
  (Paste into the focused field), `Ctrl+L` (language), `Ctrl+←/→` (theme
  ring) and `Ctrl+↑/↓` (light/dark). `q`/`Q` is the documented TUI
  quick-quit alias of `QuitApplication`, suppressed while a text input owns
  focus (the Find query now types `q` like any other character).
- The TUI's legacy renderer-specific theme keys (`,` `.` `/`) are retired;
  the Hints Island advertises the shared chords instead, and the live theme
  name rides the THEME & SETTINGS separator. The Hints panel height budget
  was fixed so the complete table always renders (the last row was silently
  swallowed before).
- `Esc` now returns exactly one navigation level through a real navigation
  return stack — never an unconditional jump to the dashboard (§9.4).

### About → Switch Interface and the safe handoff (§21.10)

- Both About pages expose the five shared actions in the mandated order:
  `Install → Uninstall → Shortcuts → Learn → Switch to TUI/GUI`.
- The fifth action invokes one shared `switch-frontend` action through the
  new Core handoff service: it verifies the destination frontend's mandatory
  requirements first (a blocked switch keeps the current frontend running
  with the exact missing requirement named), writes a small per-user
  runtime handoff record (XDG runtime dir, owner-only permissions, 60 s
  expiry, one-time consumption, no secrets), starts the destination binary
  of the same installed product, waits for its explicit readiness
  acknowledgement and only then exits the source frontend. Failures roll
  the record back and keep the source usable. The TUI restores the terminal
  (raw mode, cursor, alternate screen) before handing control away, and the
  handoff preserves the theme, appearance, language, current page and Find
  query across the switch. The switch is session-only — it never rewrites
  the saved `Default Interface`.

### First-run Requirements screen (§21.9)

- New Core `services::requirements` module: the typed requirement manifest
  (scope `Shared`/`GUI`/`TUI`/feature, class `MUST BE INSTALLED` /
  `BETTER TO INSTALL` / `OPTIONAL`, detected status with version, purpose,
  per-distribution package hints and copyable install commands — never
  running a package manager itself), frontend availability gates and the
  persisted setup record that invalidates when an update introduces a new
  mandatory dependency.
- `sakura-netscope --requirements` opens the screen explicitly; an ordinary
  no-argument launch opens it before the first-run default-interface choice
  exists. A frontend whose mandatory requirements are missing is never
  silently swapped: the launcher reports the exact missing requirement and
  opens the Requirements recovery route.
- The screen ships in both renderers with the same data: a Ratatui TUI
  bootstrap (`--requirements`, keyboard-operable, Recheck action, gated
  Run GUI / Run TUI, DEFAULT INTERFACE choice saved through the shared
  settings service) and a Dioxus GUI bootstrap window for desktop launches
  without a TTY. When neither renderer can run, the launcher prints a
  concise plain-text diagnostic with no terminal control sequences.

### Settings parity (§22.9)

- The family `General` category is second after `Appearance` in both
  frontends and owns the canonical `Default Interface` setting (`GUI` /
  `TUI`): the same setting id, options, persisted value, validation and
  save operation the launcher and the first-run wizard use. Changing it
  affects the next ordinary launch only.
- The TUI Settings screen now exposes the complete GUI Appearance schema —
  UI scale, density, font family/size, line height, window controls
  (native title bars, built-in controls, size, gap, order, style),
  animation level and reduced motion — each with an explicit
  `· GUI window` scope note instead of being silently omitted, plus the
  previously missing `Parallel probes` monitoring row.

### Other

- The Linux clipboard adapter (wl-copy/xclip/xsel) moved to
  `platform::copy_text_to_clipboard` / `read_text_from_clipboard` as the
  one canonical implementation; the SSH service delegates to it (§0.3).
- The embedded family blueprint copy is now `SAKURA_FAMILY_BLUEPRINT_4.1.0.md`;
  ARCHITECTURE.md's parity matrix documents every page, setting, action and
  capability with its GUI and TUI renderers.

## 0.6.0 — multi-frontend family architecture: shared Core + GUI + TUI

Migrated the product onto the Sakura Multi-Frontend Family Blueprint 4.0.0
(one product, one Core, two frontends). MINOR bump: everything a 0.5.x user
had keeps working; the terminal frontend is the new capability.

### Architecture

- Split the single crate into a Cargo workspace:
  `crates/netscope-core` (all domain logic, services, theme, i18n,
  persistence, shortcuts, Find index, platform adapters — no Dioxus, no
  Ratatui), `crates/netscape-gui` → `crates/netscope-gui` (Dioxus Desktop
  frontend), `crates/netscope-tui` (new Ratatui/Crossterm frontend) and
  `crates/netscope-launcher` (the `sakura-netscope` entry point). One
  workspace SemVer (0.6.0) for every binary and artifact.
- New launcher (Blueprint §21.7): no arguments start the saved default
  interface (GUI default), `--gui`/`--tui` override one invocation without
  rewriting the preference, `--version`/`--help` plus the non-interactive
  commands (`--once`, `--diag`, `--write-config`, `--speedtest`,
  `--list-themes`, `--theme`, `--appearance`, `--privacy`) run through the
  Core. TUI-from-desktop opens a terminal emulator through the validated
  Linux adapter; TUI without any TTY fails with a clear actionable error
  instead of dumping escape sequences into a pipe.
- Internal SSH child modes (`--ssh-terminal`, `--ssh-server-action`) moved
  into the Core (`childmode`) and are honoured by every binary, so
  `current_exe`-based terminal launching keeps working from the GUI, the
  TUI and the launcher.
- `AppPage`, the shared Find index (`search.rs`) and the action registry
  moved into the Core; the GUI re-exports them at their historical paths so
  no GUI behaviour changed.
- New shared settings: `default_interface` (GUI/TUI; editable on the TUI
  Settings screen, honoured by the no-argument launcher) and the TUI-owned
  `tui_glyph_mode` (auto/unicode/ascii). The desktop entry now launches the
  launcher so the saved interface preference is honoured.

### TUI frontend (exact port of the RA-007 terminal profile)

- Visual grammar ported line by line into Ratatui: `box_top`/`box_mid`/
  `box_row`/`box_bottom` frames with embedded titles, `kv` rows, progress
  bars, `── SITES · ACTIVE ──` separators, the Hints panel, the compact
  main box, the privacy grove and the product tree — all in
  grapheme/cell-width-aware layout (unicode-segmentation + unicode-width).
- Dashboard composition with the reference thresholds: 40×10 minimum,
  compact mode below 14 rows, the 118-column Hints-beside layout with the
  50-column panel, 98-column side-by-side panels/mirrors, scrolling
  provider windows with the `1-10/26 ▼` indicator, mirror boxes below.
- The Hints table is the single source of truth for key dispatch (the
  reference's design): q/Tab/Up/Dn/Enter/Space/+-/w/p/h/v/t/d/s plus the
  theme gestures `,` `.` `/` and Ctrl+F for the shared Find view.
- Theme: the shared resolver's tokens quantized onto the terminal's colour
  capability (truecolor/256/16/mono, `NO_COLOR`, `TERM=dumb`, `--color`,
  `--no-color`); Dark keeps the terminal background with reverse-video
  selection, Light paints the Island/Elevated/Input/Hover/Selected
  surfaces — exactly the reference behaviour.
- Screens: provider details, diagnostics, settings (24-row grouped list
  with Left/Right/Enter editing and a bottom-line text editor), glossary
  (the shared localized Learn records), About with the mandated
  Install/Uninstall/Shortcuts/Learn order, the Find view with category
  filters, Traffic Watch with route filters and the Info island, the speed
  test with live progress/cancel and the server list, the SSH screen with
  the two-panel layout and the Device History table, and system mirrors
  with live probe updates.
- Terminal lifecycle is owned by one RAII guard (raw mode, alternate
  screen, hidden cursor, bracketed paste, Kitty keyboard-enhancement push/
  pop) restored on every exit path; the repeat gate suppresses auto-repeat
  bursts while deliberate re-presses stay separate actions.
- 35 unit tests + 21 `TestBackend` renderer tests (representative sizes,
  empty/populated/too-small/privacy/monochrome/ASCII states, both
  appearances, Persian content) plus PTY smoke tests for quit, Ctrl+C,
  navigation and theme stepping.

### Fixes and compatibility

- `key_repeat_gate` port fixes the legacy-terminal quirk where a deliberate
  second press of the same one-shot key was swallowed: a quiet gap now
  re-arms the action.
- Providers template path, asset embedding and family contracts updated for
  the workspace layout; the GUI-structure locks moved into the GUI crate.
- `cargo tree -d` verified: exactly one crossterm line (0.29.0) — no
  duplicate event queues or raw-mode state.

## 0.5.9 — fix logo build-script lifetime error

- Fixed the `E0716` build-script error in `embed_brand_logo`: `OUT_DIR` is now
  stored in an owned `String` before `Path` borrows it to create the logo data
  URI output path.
- Applied the same explicit owned-path pattern to app-icon output for clarity
  and consistency.
- Added a family contract assertion to prevent reintroducing the temporary
  `OUT_DIR` borrow in the brand-logo embedding path.


## 0.5.8 — in-app product logo + explicit Flower chrome defaults

- Added `assets/logo.png` as a dedicated in-app brand image beside the single
  Sakura NetScope name in the sidebar footer. It reuses the current product
  artwork but has its own path so the in-app logo can evolve independently
  from the OS window/taskbar icon.
- Embedded the logo as a build-generated PNG data URI in `OUT_DIR`; the shell
  does not depend on a runtime working directory, external URL or separate
  image file next to the executable. A missing/invalid optional logo falls
  back to the text-only brand identity.
- Kept new-install Sakura window controls enabled by default with the Flower
  style and Flower custom icon set. Existing user-selected settings remain
  respected; unsupported platform adapters continue to use their documented
  native-control fallback.
- Added a family contract for the separate embedded logo asset and retained
  the default-control assertions for On + Flower.

## 0.5.7 — release test compilation fix

- Fixed the SSH service-action contract test: `str::find` is now called on the
  source slice beginning at `action_start`, and the relative offset is converted
  back to an absolute source index. This resolves the E0061 compile error that
  stopped `cargo test` and the AppImage build pipeline.
- Removed the unnecessary `mut` from the SSH action error signal binding.
- Removed the unused `privileged` string-building helper; privileged service
  actions continue to use validated Rust program/argument vectors directly.

## 0.5.6 — native Rust SSH service actions + terminal feedback

- Replaced the SSH server Start/Stop/Enable-at-boot/Disable-at-boot action's
  generated Bash wrapper with a Rust CLI child mode. It launches the native
  terminal through the same argument-vector/PTY path as interactive SSH.
- The child executes `sudo` plus the selected service-manager executable and
  arguments directly, with inherited stdin/stdout/stderr so the sudo password
  prompt and command output remain visible instead of leaving a blinking blank
  terminal. No shell command string is assembled for these service actions.
- Added a result marker written by the Rust child. The GUI waits for that
  marker before refreshing the SSH server state, and shows launch/completion
  failures in the SSH Server island. The old blank/blinking terminal path for
  Enable start at boot is therefore no longer used by this action.
- Added regression tests for systemd action planning, masked-service unmask
  ordering and invalid service-unit rejection.
- Clarified the connection port field: Termux OpenSSH commonly uses port 8022;
  port 2080 belongs to the proxy default in NetScope and is not an SSH default.

## 0.5.5 — interactive SSH terminal + centred dropdowns

- Replaced the SSH connect action's generated shell wrapper with a private
  Rust CLI child mode. The child launches OpenSSH with a separate argument
  vector, inherited terminal input/output/error streams and an explicit
  `-tt` request so remote interactive shells receive a pseudo-terminal.
- Terminal launch failures are now reported inside the SSH page instead of
  being silently discarded. The terminal child reports connection startup
  errors and records successful sessions for the existing SSH history flow.
- Centred the selected Dropdown value and every option label horizontally;
  the caret remains independently anchored to the trailing edge in both LTR
  and RTL layouts.
- Added source-contract checks for SSH TTY/stdio wiring and Dropdown alignment.

## 0.5.4 — animation regression fixes + cross-platform hardening

- **Window-control row now slides instead of snapping.** Toggling the Sakura
  controls (Settings → Appearance) animates the brand row's min/max-height,
  margin and padding together, so the navigation slides up into the freed
  space when the controls go away and slides back down when they return. The
  controls island stays mounted and hides through a class (fade + slide),
  which also keeps its state across toggles.
- **Finding-menu glow restored.** The keyboard-selected row inside the overlay
  carries a soft primary glow ring again, and the row a jump lands on
  (Enter on a provider/process result) plays a short `row-glow` pulse — the
  same pattern the settings rows already used.
- **macOS probe fix.** BSD/macOS `ping` measures `-W` in milliseconds, not
  seconds; the old `-W 2` timed every probe out after ~2 ms, which would have
  shown the whole dashboard as unreachable on macOS. Both ping call sites
  (scanner + environment) now pass milliseconds on macOS.
- **Shortcut registry cached.** `app_shortcuts()` leaked its formatted
  Ctrl+digit label strings on every call (Shortcuts page visits, tests);
  the registry is now built once behind a `OnceLock`.
- `ARCHITECTURE.md` restored (blueprint §0.4 module map), plus
  `PLATFORM_SUPPORT.md` with the current Windows/macOS status matrix.
- Contract tests: `v054_slide_and_glow_restored` covers all of the above.

## 0.5.3 — explicit install flow, layout-independent shortcuts

- Install moved behind an explicit About-page dialog (checkboxes: copy
  AppImage to `~/Applications` or `~/AppImages`, `.desktop` entry, desktop
  shortcut); nothing touches the desktop automatically and the Uninstall
  page reverses exactly those paths.
- Shortcuts match on the physical `KeyboardEvent.code` — keyboard-layout
  independent — and render per language from the same physical key
  (EN `Ctrl+F`, FA `کنترل + ب`). Privacy on plain `Ctrl+P`, language on
  `Ctrl+L`, theme ring on `Ctrl+←/→`, light/dark on `Ctrl+↑/↓`.
- Spotlight renamed to the finding menu; the searchable index covers every
  settings field and section title; dashboard/settings cleanups (providers
  as islands, `scanning`→`proxy`, hover tooltips instead of description
  lines, no search-hint chip, no responding counter).
- Speed-test endpoint health gained a refresh button and a working/all
  filter; the shortcuts page lost its intro copy and top title.

## Earlier versions

0.5.x–0.2.x history is preserved in the source comments (`vX.Y.Z:` markers
throughout `src/`, `assets/main.css`) and the family contract tests in
`tests/family_contracts.rs`, which encode each release's behavioural fixes.

## 0.9.32 — The sort dropdown, honest tooltips, a fuller sidebar, the top-corner chrome

PATCH bump for the v0.9.32 field report — five items. The manage islands
gain a "دسته‌بندی بر اساس" (sort by) dropdown fed by the LIVE scan
metrics, the chrome tooltips move INTO the document (native title
tooltips surfaced behind the borderless window), the sidebar navigation
fills the panel instead of clustering at the top, the window controls
ride a compact top-corner cluster with the collapse toggle beside them,
and the sidebar/content seam is bolder (2px at 85%).

### Settings → Monitoring: the sort dropdown

Every manage island closes with two bottom rows now: the sort dropdown
between the item list and the add actions, and the add-item/add-prefix
buttons themselves (moved down from the top toolbar so every list
operation lives next to the list). The dropdown orders the selected
prefix's items by the live scan metrics — fastest/slowest (mean RTT
over the history window), best/worst ping (the latest probe's RTT),
best/worst reachability (the Up+Degraded ratio over the window, the
same reachability the details dialog shows) and best/worst response
(the latest probe's fastest successful check). "پیش‌فرض" keeps the
catalog's manual order; unmeasured items always sink to the end of a
sorted list, whatever the direction. The selection rides the app shell
(survives page switches, resets on restart) and the dropdown opens
upward over the list it re-orders.

### Tooltips that render where they belong

The window controls, the sidebar collapse toggle and the drag strips
used native `title` tooltips — which WebKitGTK draws as OS tooltips
that can surface BEHIND a borderless window ("it goes under something
else and shows broken", per the report). They now carry `data-tip`
attributes rendered as small in-document bubbles (z-index 96, plain,
no arrow, a .4s hover delay); the corner cluster's bubbles anchor to
the window-side edge and grow INTO the window.

### The sidebar fills its panel

The two nav groups share the panel's vertical space proportionally to
their item counts and spread their items evenly (space-evenly), so the
navigation fills the whole panel — no more clustered items with a void
above the footer. The brand row is name-only and slim (44px) since the
controls left it.

### The top-corner chrome cluster (experimental)

The window controls left the sidebar brand row for a compact cluster at
the TOP corner on the content side — top-LEFT in the RTL interface,
top-right in LTR — riding the drag-strip line, with the sidebar
collapse toggle beside them. Buttons are small (17px) with a tight 2px
gap, per the report; the style, icon-set and order preferences still
shape the cluster, while the size/gap sliders (which described the
retired sidebar placement) left the Appearance page and the search
index. The cluster mounts only while the custom chrome is active; the
collapse toggle stays even with a native title bar.

### The bolder seam

The sidebar/content divider goes from 1px at 62% of the border token to
2px at 85% — clearly bolder, deliberately short of the 3px the report
called "too much".
