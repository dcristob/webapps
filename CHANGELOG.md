# Changelog

All notable changes to WebApps are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-02

### Bug Fixes

- Increase dialog height and make it transient to main window ([6eb4b92](https://github.com/dcristob/webapps/commit/6eb4b923f457d97838c9da94d367ee401ba9b5d0))
- Apply COSMIC desktop GTK theme to window decorations ([856bca3](https://github.com/dcristob/webapps/commit/856bca365122466d03c76aa03ad47cc8d112f04a))
- **ci:** Set NO_STRIP for Linux AppImage build ([a4e26e4](https://github.com/dcristob/webapps/commit/a4e26e498c1e8303cdb91c9c995344f80ce3a301))
- Scope app webview capabilities and tighten SSO domain matching ([a110fc2](https://github.com/dcristob/webapps/commit/a110fc28c99f9d6de29a69821c06deeb7b053e97))
- Replace deprecated shell.open with open crate directly ([c117f61](https://github.com/dcristob/webapps/commit/c117f61d71c82a48fdd336e80bb29606ed2b66af))
- Clean up pending permission and capture state on close/sleep ([e2aa4b2](https://github.com/dcristob/webapps/commit/e2aa4b26f7a49415e322bd4409f151a4f560218b))
- Emit media-permission-cancelled when cleaning up pending request ([a54d03f](https://github.com/dcristob/webapps/commit/a54d03f9efaab1424103f3064ee671afed3ae497))
- Reload webview when blocking an active capture ([7330409](https://github.com/dcristob/webapps/commit/7330409a511485e8d4402ee13b26d11bfc08a8ab))
- Clear svelte-check warnings in dialogs ([f1378e9](https://github.com/dcristob/webapps/commit/f1378e9f5eab04f398c0dff0a8c5cea18cdbaf87))
- Resolve OneDrive auth loop and Google Drive popup freeze ([c0e53f9](https://github.com/dcristob/webapps/commit/c0e53f917ae1232036008c9032388bf2bb979ec0))
- **favicon:** Reset capture guard for repeat refetch, atomic guard, earlier view restore ([795bac8](https://github.com/dcristob/webapps/commit/795bac8702235a1fbbed47d7721cdb9926803df0))
- **linux:** Self-heal WebKitGTK DMA-BUF renderer crashes on startup ([fef473b](https://github.com/dcristob/webapps/commit/fef473b46e4bf02bb77ac434f069adcccf810be3))
- **install:** Drop grep -q in embed check to avoid pipefail SIGPIPE ([f156c9d](https://github.com/dcristob/webapps/commit/f156c9dbd2cc87f1f118cb8b781e188c97b698f8))
- **shortcuts:** Focus switched apps, sync sidebar, populate palette, persist sidebar ([3d5ef5d](https://github.com/dcristob/webapps/commit/3d5ef5d48f78424f6a697e3bb71d17b0fd3c926e))
- **shortcuts:** Persist sidebar, previous-app on Ctrl+W, sync topbar space ([52d586a](https://github.com/dcristob/webapps/commit/52d586a4bfa636fea0d8ae07623f9909870062c2))
- **shortcuts:** Rely on GTK packing for app layout, not explicit set_size ([b2b679d](https://github.com/dcristob/webapps/commit/b2b679dc90737b4b8a2fe66ae893587758ac6a71))
- **shortcuts:** Defer sidebar hide to after map on Wayland ([336db50](https://github.com/dcristob/webapps/commit/336db508167bc1bf7c85fb0155643820aa562ac6))
- **ci:** Match macOS .dmg under target/<triple>/ for universal build (#3) ([6224ad1](https://github.com/dcristob/webapps/commit/6224ad18b023e5cc48a2a18792615129fc080ecc))
- Disable service workers to prevent WebKitGTK context-closed errors ([8d63711](https://github.com/dcristob/webapps/commit/8d63711706fb758ecef8fd9283ed8601a1fa101a))
- **linux:** Self-heal WebKitGTK GPU freezes and PipeWire mic crashes ([0a408d3](https://github.com/dcristob/webapps/commit/0a408d3e3e3f3b6324516bb800f19b827ece98d0))
- **webview:** Advertise Safari 26 so Gmail stops flagging the browser ([a7e3bdb](https://github.com/dcristob/webapps/commit/a7e3bdb83cd948306fbe5435001bfaa149318254))
- **clipboard:** Make pasting from other apps work in Outlook on the web ([abd11f7](https://github.com/dcristob/webapps/commit/abd11f733efe4b68b6fb9a01de6bae17b626ed07))

### Continuous Integration

- Add GitHub Actions workflow for automated builds ([b45cc9a](https://github.com/dcristob/webapps/commit/b45cc9ab985fca964d9a6402619f7d2eaf895bf3))
- Add automatic release creation on main branch pushes ([c57edae](https://github.com/dcristob/webapps/commit/c57edae9de07626435fbe6b6985f73fbd95e42ed))
- Restructure workflow (test/build/continuous/release jobs) (#2) ([1a2569c](https://github.com/dcristob/webapps/commit/1a2569c23a68491f5fa00aaa77f8dbc866d08ba7))

### Documentation

- Add design document, requirements, and CLAUDE.md ([654dd7b](https://github.com/dcristob/webapps/commit/654dd7b6aad02f1a190af7246dee1066ec6f2eea))
- Add Phase 1 implementation plan with 13 tasks ([df99cc9](https://github.com/dcristob/webapps/commit/df99cc97eaa10fade655a2c6265035c98ad5296d))
- Update CLAUDE.md with actual project structure ([27c3c66](https://github.com/dcristob/webapps/commit/27c3c66497f0788583dc69e132b27063fffcc826))
- Add README with project overview and development instructions ([8829c57](https://github.com/dcristob/webapps/commit/8829c5776f7db51eb8c14a39099462134a2fa821))
- Add external links in default browser design spec ([61f2088](https://github.com/dcristob/webapps/commit/61f2088672a295ab1e14a3c81018e2fb03c5f8f2))
- Add external links implementation plan ([7691472](https://github.com/dcristob/webapps/commit/7691472c96e829ef3cf663ed23f6b1b1804baa34))
- Add camera and microphone permissions design spec ([bce66e3](https://github.com/dcristob/webapps/commit/bce66e3c41828e3e898a03828a256c7c614ce817))
- Add camera and microphone permissions implementation plan ([1a8bd58](https://github.com/dcristob/webapps/commit/1a8bd5852c5404f084be209de851b981f4456999))
- Document production build and local install workflow ([f11dee5](https://github.com/dcristob/webapps/commit/f11dee573e4b0983b4a9da19aca6d28d35dcf7b2))
- Spec for authenticated icon refetch ([2c4cca2](https://github.com/dcristob/webapps/commit/2c4cca2eff37e66a39e7185a8397586bdc7bf3fe))
- Implementation plan for authenticated icon refetch ([da01253](https://github.com/dcristob/webapps/commit/da012534215d828d9a46e72c840dead0e5734330))
- Fix Task 3 test assertion to match generated JS ('return 10') ([04439ac](https://github.com/dcristob/webapps/commit/04439acdbec066f7657ca675e79127a052df289b))
- Add install script design spec ([0d644f1](https://github.com/dcristob/webapps/commit/0d644f1df4b3a0d1a4bf1891117c8aa73475af7b))
- **readme:** Add Installation section for scripts/install.sh ([4e9b57d](https://github.com/dcristob/webapps/commit/4e9b57dbc79da7e4a93fa70624e6bcce279a518e))
- **keyboard-shortcuts:** Add design spec ([8be8cb0](https://github.com/dcristob/webapps/commit/8be8cb0026f7ef4be64729c3b77dab6677c279ef))
- **keyboard-shortcuts:** Add implementation plan ([9592edd](https://github.com/dcristob/webapps/commit/9592eddba5941ee4133a3a6e5a17024a2e8d4ee5))
- Add keyboard shortcuts reference to README ([11a8abb](https://github.com/dcristob/webapps/commit/11a8abbb905ba9bd820688c2ad566e3916f7d5e4))
- Add releases design spec ([494f530](https://github.com/dcristob/webapps/commit/494f530e11961bed76c3c00b9d9cb8e698fa3efc))
- Document release flow in CLAUDE.md ([8d31b7d](https://github.com/dcristob/webapps/commit/8d31b7dade95cee2fc7bd66535b4572918921250))
- **releases:** Add CI implementation plan ([a7fa987](https://github.com/dcristob/webapps/commit/a7fa9879f175dee027f992a2e1905c45dc94145d))
- Design for desktop notifications with per-app silence ([fba86ce](https://github.com/dcristob/webapps/commit/fba86cec7210df4a5f15477256b0d54ac925fd1a))
- Implementation plan for desktop notifications ([6cdef68](https://github.com/dcristob/webapps/commit/6cdef68a17c37051a800a0c2cf2ea910b0e6e732))

### Features

- Add config data models and TOML storage module ([06acd29](https://github.com/dcristob/webapps/commit/06acd2959f6149508300786e9d573fc07d945d15))
- Add app state, space and app management IPC commands ([0af39e5](https://github.com/dcristob/webapps/commit/0af39e5827c83cb1aa839ae851ec7aed33412b66))
- Add webview lifecycle and favicon fetching commands ([bf263b8](https://github.com/dcristob/webapps/commit/bf263b8904eed0e04090527b3b425f2c9fcb319a))
- Add TypeScript types and Tauri API wrapper ([8feced2](https://github.com/dcristob/webapps/commit/8feced210f4f32251f9fe0ec5a142d0640b22ea7))
- Add Svelte stores for spaces and apps state ([0cf7762](https://github.com/dcristob/webapps/commit/0cf7762d29a5c9ec27a2efce406c0258ae3f12de))
- Add sidebar UI with space switcher, app list, add-app dialog, and drag-and-drop ([1f34acb](https://github.com/dcristob/webapps/commit/1f34acb0b6c3dbe5feee450c167e85120f40f432))
- Add topbar with navigation buttons, dialogs, and context menus ([e6b55ff](https://github.com/dcristob/webapps/commit/e6b55ff6ecac57bedd3df3ba7c31a3a7dd6a35ad))
- Add Edit item to app context menu and emit app data ([05b655a](https://github.com/dcristob/webapps/commit/05b655a7c0078b8d404e2f7c93a895570c1ff6ab))
- Extend show_dialog to accept extra URL params ([d7dfb57](https://github.com/dcristob/webapps/commit/d7dfb57033d3fb9551f5257f531dbf71755e3cc0))
- Create EditAppDialog component with icon picker ([c7e7951](https://github.com/dcristob/webapps/commit/c7e7951de5c1e9ccad8a3121412596dbd898fee2))
- Wire up edit-app dialog routing and sidebar event listener ([8d6ab5a](https://github.com/dcristob/webapps/commit/8d6ab5a65cb293eccbf6a23bd0da6a4974d50ec7))
- Add image validation to favicon downloads and regenerate icons ([371d16f](https://github.com/dcristob/webapps/commit/371d16f3864e5004918ee8baf8ebe2be8de2d5b4))
- Sleep idle webviews to reduce memory usage ([bf01c10](https://github.com/dcristob/webapps/commit/bf01c10f6c604b055ae9a3d34cc9f1b66585fb57))
- Add space editing, color customization, and reordering ([88642b8](https://github.com/dcristob/webapps/commit/88642b8472e75221321e5ec913e0add130be028d))
- Add app webview capability for shell:allow-open ([142510e](https://github.com/dcristob/webapps/commit/142510e4e594788b2521b1f1627fcba7803750d2))
- Add open_in_browser Tauri command ([c27f022](https://github.com/dcristob/webapps/commit/c27f022ff667bc7f8b16a00b4cf1af134ca07df4))
- Inject JS click interceptor for external links ([0f187a9](https://github.com/dcristob/webapps/commit/0f187a91a21f6ea564ace2c97157252abe779635))
- Open external window.open URLs in default browser ([7c49a68](https://github.com/dcristob/webapps/commit/7c49a6877af6bad9f0329b7fafd0ed36648de89b))
- Add per-app camera/microphone permission state ([80ae9b3](https://github.com/dcristob/webapps/commit/80ae9b3bcde6ec9f2090abee998f423183a8a901))
- Add runtime state for pending media permissions and captures ([73e1316](https://github.com/dcristob/webapps/commit/73e1316aec548eb849e59109d5c17394ae2994a0))
- Add set_app_permission and get_app_permissions commands ([924408e](https://github.com/dcristob/webapps/commit/924408ebdd9a74ce4c226a2b21970b9ae64d57e5))
- Add respond_media_permission command to resolve pending requests ([fd76570](https://github.com/dcristob/webapps/commit/fd765700db4baf17d2cebf1c31b14d71f463c1c3))
- Intercept WebKit media permission requests and route to user ([cecea09](https://github.com/dcristob/webapps/commit/cecea09bf6555e22984e4886faa0476a8425eae7))
- Emit capture-state changes from WebKit signals ([04fcc05](https://github.com/dcristob/webapps/commit/04fcc053e0a716a2ed0ea8d7c1cb44695d7f7dab))
- Add frontend types and API wrappers for media permissions ([aad0e64](https://github.com/dcristob/webapps/commit/aad0e641e8cdca7023c3b1bb4bec029fb34999c1))
- Add Svelte store for media permissions and captures ([287598e](https://github.com/dcristob/webapps/commit/287598e851dbd9e8851868f84edce458d6d8d412))
- Subscribe sidebar shell to media permission events ([67fae90](https://github.com/dcristob/webapps/commit/67fae90bf73dc725ea627e9116f0084c1ba5be0f))
- Inject in-app permission banner via JS eval ([4ae7e7c](https://github.com/dcristob/webapps/commit/4ae7e7cb8057db24beace46841c74516223dc1ff))
- Add camera/mic permission icons to topbar ([9bef265](https://github.com/dcristob/webapps/commit/9bef2651b53ecc3298b124512a367bd3b19dc5df))
- Enforce camera/mic blocks via JS guard and release devices on revoke ([9b62c62](https://github.com/dcristob/webapps/commit/9b62c629caacc13e04d16f623bea3436ddadcaa9))
- Open same-site links in in-app popups instead of the browser ([2e1564b](https://github.com/dcristob/webapps/commit/2e1564bd37f76f003cfb1f70c38a58f05c80d014))
- **state:** Add pending_icon_captures for icon refetch ([c005864](https://github.com/dcristob/webapps/commit/c00586429439b46fd1bfb3306d80855429a00036))
- **favicon:** Add build_favicon_capture_js for authenticated DOM capture ([858d29d](https://github.com/dcristob/webapps/commit/858d29d4a4a88bda5047234055a5c7f4d499dba3))
- **favicon:** Add capture_favicon_done bridge and on_page_load injection ([460b8fd](https://github.com/dcristob/webapps/commit/460b8fd061b0053d014d031b573294d68385be9c))
- **favicon:** Add refetch_app_icon to capture authenticated favicon ([75104d8](https://github.com/dcristob/webapps/commit/75104d880cf883fb1753d4c962c629b88db54eb0))
- **ui:** Use authenticated refetch for Edit dialog Re-fetch button ([2f0f549](https://github.com/dcristob/webapps/commit/2f0f549c0d6b87057fea779da6edfbd6fe8421b6))
- **install:** Add scripts/install.sh for build, install, and uninstall ([5b74eb6](https://github.com/dcristob/webapps/commit/5b74eb68e12f07e63bb938ba7474f4a3d9ce39c8))
- **shortcuts:** Add pure cycle/jump/neighbor index helpers ([771de84](https://github.com/dcristob/webapps/commit/771de84b8a9ac5515c7fdf3370fbba02ffacbaf6))
- **config:** Add persisted sidebar_visible setting ([631bd54](https://github.com/dcristob/webapps/commit/631bd54abc2a35d842c624cb0080e2872cf67e12))
- **shortcuts:** Add injected app-webview keydown listener builder ([320f806](https://github.com/dcristob/webapps/commit/320f80638bda1386300c00274d20f8d9ad27f17b))
- **shortcuts:** Add toggle_sidebar + app-webview reposition helper ([5853a7d](https://github.com/dcristob/webapps/commit/5853a7d19ba0a3595cb43f12c640224c524b0c84))
- **shortcuts:** Add space-switcher + focus-active-app commands ([9e4ed9c](https://github.com/dcristob/webapps/commit/9e4ed9c452f038ea28b58181711ee36b95df204a))
- **shortcuts:** Add handle_shortcut dispatch command ([7074c32](https://github.com/dcristob/webapps/commit/7074c32cbec59b29faa00741214d88bb62285f31))
- **shortcuts:** Inject keydown listener into app webviews ([bd18f16](https://github.com/dcristob/webapps/commit/bd18f1694f262cebe81c51c05ef4bc2e22c4410a))
- **shortcuts:** Add shell keydown listener for sidebar/topbar ([f62b1fb](https://github.com/dcristob/webapps/commit/f62b1fbaa92fd2dbd3f6020eb1f34a6affe8bbfc))
- **shortcuts:** Add searchable space-switcher palette ([1d02d27](https://github.com/dcristob/webapps/commit/1d02d27c52249e0ef89431d92dce4de0be2a3c65))
- **shortcuts:** Auto-open app on space enter; palette selects active space ([0b2e0e8](https://github.com/dcristob/webapps/commit/0b2e0e8fbdfa26fd369df69e3dfd6a788862c9fc))
- **release:** Add bump-version.sh and git-cliff config ([c0088d2](https://github.com/dcristob/webapps/commit/c0088d2d276101ad71376ba8eb4db78962659780))
- New purple 'W' app icon ([ce8e8d0](https://github.com/dcristob/webapps/commit/ce8e8d0023f1561426df61da8266a6691c86a8c3))
- **config:** Add per-app NotificationSetting (default Allowed) ([b6cd121](https://github.com/dcristob/webapps/commit/b6cd121838f7ff81387258ae1044fae49de208f5))
- **commands:** Add set_app_notifications command ([74c9ecc](https://github.com/dcristob/webapps/commit/74c9eccd3922ab7c3ec49c53a00380d0632408eb))
- **notifications:** Grant + display web notifications via WebKitGTK signals ([a1276ba](https://github.com/dcristob/webapps/commit/a1276ba38271bf2ad98a8b1440cea8637a31e3cd))
- **ui:** Add TopBar bell toggle for per-app notifications ([43c8a7f](https://github.com/dcristob/webapps/commit/43c8a7f6f540516a7cde96091069efdda3a7df73))
- **ui:** Focus + switch to app when its notification is clicked ([056f836](https://github.com/dcristob/webapps/commit/056f836e7b87fbab663b9cf8d008eb422689af9f))

### Miscellaneous

- Scaffold Tauri v2 + Svelte + TypeScript project ([1d0d2f3](https://github.com/dcristob/webapps/commit/1d0d2f3df02356d4066be87ab3496fdb4cdfda3a))
- Add tauri-plugin-dialog for file picker support ([755cb07](https://github.com/dcristob/webapps/commit/755cb07262509a9fa5a0c9534f3bb369f14311bd))
- Add .worktrees to gitignore ([b02574b](https://github.com/dcristob/webapps/commit/b02574b8de2baa7d53a48642d6132e6c1f6b709e))
- Add space editing design doc ([8ab24db](https://github.com/dcristob/webapps/commit/8ab24db87ab5234c4a724454b97ff1319f9da66d))
- Add MIT license ([67196f1](https://github.com/dcristob/webapps/commit/67196f19565881ce0e125247f5864e001b855bcf))

### Refactor

- Unify AddAppDialog and EditAppDialog into single AppDialog component ([69350fb](https://github.com/dcristob/webapps/commit/69350fb7b6e183b2768b4d5f7826f50baa7aa79d))
- **favicon:** Extract download_first_favicon helper ([68cece9](https://github.com/dcristob/webapps/commit/68cece99e1e9be1b3514711eb77b49a2c616cb39))
- **webviews:** Extract ensure_app_open from open_app ([c698dab](https://github.com/dcristob/webapps/commit/c698dab75ff2c2557ede38078ebe0cb25c96906b))
- **shortcuts:** Use handleShortcut api wrapper; strengthen listener-js test ([5507ee2](https://github.com/dcristob/webapps/commit/5507ee2b5952f09004fe9bc5dd50ab60ec35218f))

