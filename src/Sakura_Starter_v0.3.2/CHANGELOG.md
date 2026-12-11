# Sakura Starter — Changelog

The bilingual release notes the updater's popup embeds (each section:
Persian title | English title; one `- fa:` / `- en:` bullet pair per change,
newest first). The update center cuts its "what's new" list from this file
at build time.

## 0.3.2 (قانونِ مالکیت در فیلترها | The ownership in the filters)

- fa: فیلتر مالکیت اصلاح شد — گزینهٔ «delete copy» در صفحهٔ حذف به جای کپی خودِ اپ، کپی اپ netscope را نشان می‌داد و پاک می‌کرد؛ فیلتر کپی‌ها و شورتکات‌ها حالا فقط AppID خودِ اپ را می‌شناسد (starter)، نه واژهٔ خانوادگی «sakura» — فایل یک اپ دیگر هرگز در صفحهٔ حذف اپ دیگر فهرست نمی‌شود و به‌روزرسانی یک اپ هرگز کپی اپ دیگر را به سطل زباله نمی‌فرستد
- en: the ownership filter was fixed — the Uninstall page's "delete copy" option was listing and deleting the NetScope app's copy instead of the app's own; the copy and shortcut filters now know only the app's own AppID (starter), never the family word "sakura", so one app's file is never listed on another app's Uninstall page and one app's update never trashes another app's copy
- fa: چک زمان‌بندی‌شدهٔ به‌روزرسانی به‌جای «هرگز» حالا به‌صورت دیفالت روزانه است — پاپ‌آپ «چه چیزهایی آپدیت شده» دیگر خاموشِ دیفالت نیست و به محض انتشار ریلیز تازه در ریپوی خانواده ظاهر می‌شود
- en: the scheduled update check now defaults to daily instead of never — the "what's been updated" popup is no longer off by default and appears as soon as a fresh release is published to the family repository

## 0.3.1 (قانون ریپوی خانواده | The family release repository)

- fa: قانون جدید منبع به‌روزرسانی — دیفالت همهٔ اپ‌های ساکورا ریپوی مشترک cherryCTL/SakuraSmollApps است؛ چک لیست ریلیزها را می‌پیماید و ریلیز اپ ساکورای دیگر هرگز نصب نمی‌شود
- en: the new release-source law — every Sakura app's default update check is the shared family repository cherryCTL/SakuraSmollApps; the check walks the release list and a sibling product's release is never installed
- fa: بلوپرینت خانواده ۴.۷.۰ و پک ایجنت ۱.۴.۰ — پوشهٔ agent با همان یک بلوپرینت فعال همگام شد
- en: the family Blueprint 4.7.0 and Agent Pack 1.4.0 — the agent folder synced with the same one active blueprint

## 0.3.0 (منبع به‌روزرسانی زنده و پوشهٔ agent تک‌نسخه‌ای | The live update source and the one-blueprint agent folder)

- fa: منبع به‌روزرسانی از راه دور فعال شد — `RELEASES_LATEST_URL` به مخزن اختصاصی همین محصول (`cherryCTL/SakuraStarter`) اشاره می‌کند و بررسی دستی از About، پاپ‌آپ «به‌روزرسانی موجود است» و بررسی زمان‌بندی‌شدهٔ راه‌اندازی همگی واقعاً گیتهاب را می‌پرسند
- en: the remote update source went live — `RELEASES_LATEST_URL` points at this product's own repository (`cherryCTL/SakuraStarter`), so the About manual check, the "an update is available" popup and the scheduled startup check all actually ask GitHub
- fa: قانون «یک محصول، یک مخزن» — هر محصول ساکورا در مخزن خودش منتشر و بررسی می‌شود چون `releases/latest` برای کل مخزن جواب می‌دهد؛ انتخابگر فایل به‌روزرسانی هم فقط دارایی‌های همین محصول (نام فایل حاوی AppID) را می‌پذیرد تا نصب عرضی یک محصول دیگر هرگز ممکن نباشد
- en: the one-product-one-repository law — every Sakura product releases and checks in its own repository (GitHub's `releases/latest` answers for a whole repository), and the update asset picker accepts only this product's own assets (the file name carries the AppID), so a sibling product's AppImage can never be installed by mistake
- fa: پاک‌سازی پوشهٔ agent — فقط نسخهٔ فعال نقشهٔ خانواده (۴.۶.۰) باقی مانده و نسخه‌های تاریخی (۴.۳.۰ و ۴.۴.۰ و ۴.۵.۰) حذف شدند؛ تاریخچه در جدول نسخه‌های خود بلوپرینت زنده است
- en: the agent-folder cleanup — only the active family Blueprint (4.6.0) remains and the historical revisions (4.3.0, 4.4.0, 4.5.0) were deleted; their history stays alive in the Blueprint's own version table

## 0.2.0 (جزیرهٔ صدا و ویترین | Sound island + the Showcase)

- fa: بخش صدا از محصول مرجع به تنظیمات ظاهر اضافه شد — هم در GUI (جزیرهٔ صدا + صفحهٔ کاستومایز صدا) و هم در TUI (ردیف‌های صدا + ادیتور مسیر کاستوم)
- en: the Sound section was imported from the reference product into the Appearance settings — GUI (the Sound island + the sound customize page) and TUI (the sound rows + the custom-path editor) alike
- fa: تب اول در هر دو رابط از «خانه» به «ویترین» تغییر کرد — یک نمونهٔ زنده از هر المان مشترک (جزیره، دکمه، کلید، اسلایدر، ورودی، دراپ‌داون، استپر، دیالوگ و نوار پیشرفت) با توضیح برای هوش مصنوعی
- en: the first tab in both frontends changed from Home to the Showcase — one live sample of every shared element (island, button, toggle, slider, input, dropdown, stepper, dialog, progress) with AI-facing comments
- fa: قانون AppID — همهٔ شناسه‌های سیستمی (فایل دسکتاپ، آیکون، کلاس پنجره، باینری، پوشهٔ تنظیمات) از بخش دوم نام محصول مشتق می‌شوند تا نصب برنامه‌های ساکورا کنار هم هیچ تداخلی نداشته باشد
- en: the AppID law — every system identity (desktop entry, icon, window class, binary, config folder) derives from the product name's second word, so side-by-side Sakura installs can never collide
- fa: خودترمیمی لانچر — اگر فایل اجرایی هدفِ میانبر حذف یا جابه‌جا شده باشد، هنگام اجرا از AppImage دسکتاپ و شورتکات خودکار بازنویسی می‌شوند
- en: the launcher self-heal — a desktop entry whose Exec target vanished is rewritten automatically on the next AppImage run
- fa: پوشهٔ agent — تمام مستندات هوش مصنوعی در یک پوشهٔ agent مرتب شد و ریشهٔ پروژه فقط فایل‌های انسانی را نگه می‌دارد
- en: the agent folder — every AI-facing document now lives in one tidy agent/ folder and the project root keeps only the human-facing files

## 0.1.0 (پایهٔ ساکورا | Sakura Starter)

- fa: نخستین نسخهٔ پایهٔ مشترک خانوادهٔ ساکورا؛ پوستهٔ مشترک GUI و TUI با تنظیمات ظاهر، درباره، جستجو، به‌روزرسانی، نصب و حذف
- en: first release of the Sakura family's shared base with the GUI and TUI shell, Appearance settings, About, Find, Update, Install and Uninstall
