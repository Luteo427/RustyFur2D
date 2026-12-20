# EditorExportPlatformMacOS

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [EditorExportPlatform](type-EditorExportPlatform.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/platform/macos/doc_classes/EditorExportPlatformMacOS.xml)

Экспортер для macOS.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Exporting for macOS](../manual/tutorials/export/exporting_for_macos.html)
- [Running Godot apps on macOS](https://github.com/godotengine/godot-docs/tree/9adca4c1c72917bfe1b7be3108abed5ce26696a6/tutorials//export/running_on_macos.rst)

## Свойства

<a id="entry-993fdeffe6391d"></a>

### `application/additional_plist_content`

Тип `String`

Дополнительные данные, добавленные в корневой раздел `<dict>` файла [Info.plist](https://developer.apple.com/documentation/bundleresources/information_property_list). Значение должно быть разделом XML с парами элементов «ключ-значение», например:


```
<key>key_name</key>
<string>value</string>
```

<a id="entry-309d0f04409438"></a>

### `application/app_category`

Тип `String`

Категория приложений для App Store.

<a id="entry-7ee773468beb1f"></a>

### `application/bundle_identifier`

Тип `String`

Уникальный идентификатор приложения в формате обратного DNS может содержать только буквенно-цифровые символы (`A-Z`, `a-z` и `0-9`), дефисы (`-`) и точки (`.`).

<a id="entry-b5d97eef87eb12"></a>

### `application/copyright`

Тип `String`

Уведомление об авторских правах на комплект, видимое пользователю (на английском языке).

<a id="entry-b942a72d7d1598"></a>

### `application/copyright_localized`

Тип `Dictionary`

Уведомление об авторских правах на комплект, видимое пользователю (локализованное).

<a id="entry-3d647426e166cd"></a>

### `application/export_angle`

Тип `int`

Если установлено значение `1`, библиотеки ANGLE экспортируются вместе с экспортированным приложением. Если установлено значение `0`, библиотеки ANGLE экспортируются только в том случае, если `ProjectSettings.rendering/gl_compatibility/driver` установлено значение `"opengl3_angle"`.

<a id="entry-cbc460e62a6317"></a>

### `application/icon`

Тип `String`

Файл значка приложения. Если оставить пустым, то он будет возвращаться к `ProjectSettings.application/config/macos_native_icon`, а затем к `ProjectSettings.application/config/icon`.

<a id="entry-5d1bfacec35dca"></a>

### `application/icon_interpolation`

Тип `int`

Метод интерполяции, используемый для изменения размера значка приложения.

<a id="entry-82d18d14ecda73"></a>

### `application/liquid_glass_icon`

Тип `String`

Исходный файл иконки Liquid Glass для macOS 26. Используйте [Icon Composer](https://developer.apple.com/icon-composer/) для создания иконок Liquid Glass.
**Примечание:** Поддерживается только при экспорте из macOS, требуется Xcode 26+.
**Примечание:** Иконки Liquid Glass поддерживаются только в macOS 26, используйте `application/icon` для установки иконки для более старых версий macOS.

<a id="entry-3ea7edf6f31d9c"></a>

### `application/min_macos_version_arm64`

Тип `String`

Минимальная версия macOS, необходимая для запуска этого приложения на компьютерах Apple Silicon Mac, в формате `major.minor.patch` или `major.minor` может содержать только числовые символы (`0-9`) и точки (`.`).

<a id="entry-cc8d6e88c0701f"></a>

### `application/min_macos_version_x86_64`

Тип `String`

Минимальная версия macOS, необходимая для запуска этого приложения на компьютерах Mac с процессором Intel, в формате `major.minor.patch` или `major.minor` может содержать только числовые символы (`0-9`) и точки (`.`).

<a id="entry-88dddc7a916961"></a>

### `application/short_version`

Тип `String`

Версия приложения видна пользователю. Может содержать только цифры (`0-9`) и точки (`.`). Если оставить пустым, возвращается к `ProjectSettings.application/config/version`.
**Примечание:** Это значение используется для параметра *Identity > Version* в сгенерированном проекте Xcode.

<a id="entry-a720ae3705a32f"></a>

### `application/signature`

Тип `String`

Четырехзначный код создателя, относящийся к конкретному пакету. Необязательно.

<a id="entry-4d2660e0b118d0"></a>

### `application/version`

Тип `String`

Машиночитаемая версия приложения в формате `major.minor.patch`. Может содержать только цифры (`0-9`) и точки (`.`). Необходимо увеличивать версию с каждой новой версией, публикуемой в App Store. Если оставить её пустой, возвращается к `ProjectSettings.application/config/version`.
**Примечание:** Это значение используется для параметра *Identity > Build* в сгенерированном проекте Xcode.

<a id="entry-8d6c0c805850c4"></a>

### `binary_format/architecture`

Тип `String`

Архитектура исполняемого файла приложения.
Поддерживаемые архитектуры: `x86_64`, `arm64` и `universal` (`x86_64 + arm64`).
Официальные шаблоны экспорта включают только двоичные файлы `universal`.

<a id="entry-05057bb80f3e70"></a>

### `codesign/apple_team_id`

Тип `String`

Apple Team ID, уникальная строка из 10 символов. Чтобы найти свой Team ID, проверьте раздел «Сведения о членстве» на панели управления учетной записью разработчика Apple или «Организационное подразделение» вашего сертификата подписи кода. См. [Найдите свой Team ID](https://developer.apple.com/help/account/manage-your-team/locate-your-team-id).

<a id="entry-b5605fae3c1e46"></a>

### `codesign/certificate_file`

Тип `String`

Файл сертификата PKCS #12, используемый для подписи пакета `.app`.
Можно переопределить с помощью переменной среды `GODOT_MACOS_CODESIGN_CERTIFICATE_FILE`.

<a id="entry-d707ff7acaf611"></a>

### `codesign/certificate_password`

Тип `String`

Пароль для файла сертификата, используемого для подписи пакета `.app`.
Можно переопределить с помощью переменной среды `GODOT_MACOS_CODESIGN_CERTIFICATE_PASSWORD`.

<a id="entry-d2a5fdf72ecea0"></a>

### `codesign/codesign`

Тип `int`

Инструмент для подписи кода.

<a id="entry-056dc9af3ea444"></a>

### `codesign/custom_options`

Тип `PackedStringArray`

Массив дополнительных аргументов командной строки, переданных инструменту подписи кода.

<a id="entry-fff75c2bdb26b6"></a>

### `codesign/entitlements/additional`

Тип `String`

Дополнительные данные, добавленные в корневой раздел `<dict>` файла [.entitlements](https://developer.apple.com/documentation/bundleresources/entitlements). Значение должно быть разделом XML с парами элементов ключ-значение, например:


```
<key>key_name</key>
<string>value</string>
```

<a id="entry-dfe8358cf2402f"></a>

### `codesign/entitlements/address_book`

Тип `bool`

Включите, чтобы разрешить доступ к контактам в адресной книге пользователя, если эта опция включена, вы также должны предоставить сообщение об использовании в параметре `privacy/address_book_usage_description`. См. [com.apple.security.personal-information.addressbook](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_personal-information_addressbook).

<a id="entry-f6d572514ce4d8"></a>

### `codesign/entitlements/allow_dyld_environment_variables`

Тип `bool`

Позволяет приложению использовать динамические переменные среды компоновщика для внедрения кода. Если вы используете надстройки с динамическим или самомодифицирующимся собственным кодом, включите их в соответствии с документацией надстройки. См. [com.apple.security.cs.allow-dyld-environment-variables](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_cs_allow-dyld-environment-variables).

<a id="entry-f09c95a75144b7"></a>

### `codesign/entitlements/allow_jit_code_execution`

Тип `bool`

Позволяет создавать записываемую и исполняемую память для JIT-кода. Если вы используете надстройки с динамическим или самомодифицирующимся собственным кодом, включите их в соответствии с документацией надстройки. См. [com.apple.security.cs.allow-jit](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_cs_allow-jit).

<a id="entry-6c5747a3c772d5"></a>

### `codesign/entitlements/allow_unsigned_executable_memory`

Тип `bool`

Позволяет создавать записываемую и исполняемую память без ограничений JIT. Если вы используете надстройки с динамическим или самомодифицирующимся собственным кодом, включите их в соответствии с документацией надстройки. См. [com.apple.security.cs.allow-unsigned-executable-memory](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_cs_allow-unsigned-executable-memory).

<a id="entry-bf3544b2e951f6"></a>

### `codesign/entitlements/app_sandbox/device_bluetooth`

Тип `bool`

Включите, чтобы разрешить приложению взаимодействовать с устройствами Bluetooth. Это разрешение требуется для использования беспроводных контроллеров. См. [com.apple.security.device.bluetooth](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_device_bluetooth).

<a id="entry-0b9aac983e993e"></a>

### `codesign/entitlements/app_sandbox/device_usb`

Тип `bool`

Включите, чтобы разрешить приложению взаимодействовать с USB-устройствами. Это разрешение требуется для использования проводных контроллеров. См. [com.apple.security.device.usb](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_device_usb).

<a id="entry-c755575eae9605"></a>

### `codesign/entitlements/app_sandbox/enabled`

Тип `bool`

Включает App Sandbox. App Sandbox ограничивает доступ к пользовательским данным, сетевым подключениям и устройствам. Изолированные приложения не могут получить доступ к большей части файловой системы, не могут использовать настраиваемые диалоговые окна файлов и выполнять двоичные файлы вне пакета .app. См. [App Sandbox](https://developer.apple.com/documentation/security/app_sandbox).
**Примечание:** Чтобы распространять приложение через App Store, необходимо включить App Sandbox.

<a id="entry-32dd87b0dfacbe"></a>

### `codesign/entitlements/app_sandbox/files_downloads`

Тип `int`

Позволяет читать или записывать в папку «Загрузки» пользователя. См. [com.apple.security.files.downloads.read-write](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_files_downloads_read-write).

<a id="entry-101edec1a82751"></a>

### `codesign/entitlements/app_sandbox/files_movies`

Тип `int`

Позволяет читать или записывать в папку "Фильмы" ("Movies") пользователя. См. [com.apple.security.files.movies.read-write](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_assets_movies_read-write).

<a id="entry-5e94381d11462b"></a>

### `codesign/entitlements/app_sandbox/files_music`

Тип `int`

Позволяет читать или записывать в папку пользователя «Музыка» (Music). См. [com.apple.security.files.music.read-write](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_assets_music_read-write).

<a id="entry-7d66cec5e7e32c"></a>

### `codesign/entitlements/app_sandbox/files_pictures`

Тип `int`

Позволяет читать или записывать в папку "Фотографии" ("Pictures") пользователя. См. [com.apple.security.files.pictures.read-write](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_assets_pictures_read-write).

<a id="entry-aaad71f86c3b7d"></a>

### `codesign/entitlements/app_sandbox/files_user_selected`

Тип `int`

Позволяет читать или записывать доступ к расположениям, выбранным пользователем с помощью собственного диалогового окна файла. См. [com.apple.security.files.user-selected.read-write](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_files_user-selected_read-write).

<a id="entry-0ab180d2a43ab0"></a>

### `codesign/entitlements/app_sandbox/helper_executables`

Тип `Array`

Список вспомогательных исполняемых файлов для встраивания в пакет приложения. Изолированные приложения ограничены выполнением только этих исполняемых файлов. См. [Встраивание инструмента командной строки в изолированное приложение](https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app).

<a id="entry-627a5060788c7c"></a>

### `codesign/entitlements/app_sandbox/network_client`

Тип `bool`

Включите, чтобы разрешить приложению устанавливать исходящие сетевые соединения. См. [com.apple.security.network.client](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_network_client).

<a id="entry-c33ed633ca3c28"></a>

### `codesign/entitlements/app_sandbox/network_server`

Тип `bool`

Включите, чтобы разрешить приложению прослушивать входящие сетевые подключения. См. [com.apple.security.network.server](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_network_server).

<a id="entry-a4351c79ee2343"></a>

### `codesign/entitlements/apple_events`

Тип `bool`

Включите, чтобы разрешить приложению отправлять события Apple в другие приложения. См. [com.apple.security.automation.apple-events](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_automation_apple-events).

<a id="entry-ecce52f931868b"></a>

### `codesign/entitlements/audio_input`

Тип `bool`

Включите, если вам нужно использовать микрофон или другие источники аудиовхода, если он включен, вы также должны предоставить сообщение об использовании в параметре `privacy/microphone_usage_description`. См. [com.apple.security.device.audio-input](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_device_audio-input).

<a id="entry-814a5ed3306565"></a>

### `codesign/entitlements/calendars`

Тип `bool`

Включите, чтобы разрешить доступ к календарю пользователя, если он включен, вы также должны предоставить сообщение об использовании в параметре `privacy/calendar_usage_description`. См. [com.apple.security.personal-information.calendars](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_personal-information_calendars).

<a id="entry-2fe269f5cc2784"></a>

### `codesign/entitlements/camera`

Тип `bool`

Включите, если вам нужно использовать камеру, если она включена, вы также должны предоставить сообщение об использовании в параметре `privacy/camera_usage_description`. См. [com.apple.security.device.camera](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_device_camera).

<a id="entry-362ff8cd1614ab"></a>

### `codesign/entitlements/custom_file`

Тип `String`

Файл пользовательских прав `.plist`, если он указан, остальные права в конфигурации экспорта игнорируются.

<a id="entry-db414740528c67"></a>

### `codesign/entitlements/debugging`

Тип `bool`

Вы можете временно включить это право, чтобы использовать собственный отладчик (GDB, LLDB) с экспортированным приложением. Это право должно быть отключено для экспорта в производство. См. [Внедрение инструмента командной строки в изолированное приложение](https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app).

<a id="entry-f32f77cab69976"></a>

### `codesign/entitlements/disable_library_validation`

Тип `bool`

Позволяет приложению загружать произвольные библиотеки и фреймворки (не подписанные тем же Team ID, что и основной исполняемый файл или Apple). Включите его, если вы используете надстройки GDExtension или ad-hoc-подписывание, или хотите поддерживать внешние надстройки, предоставляемые пользователем. См. [com.apple.security.cs.disable-library-validation](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_cs_disable-library-validation).

<a id="entry-cc0a4b25d3533c"></a>

### `codesign/entitlements/location`

Тип `bool`

Включите, если вам нужно использовать информацию о местоположении из служб определения местоположения, если она включена, вы также должны предоставить сообщение об использовании в параметре `privacy/location_usage_description`. См. [com.apple.security.personal-information.location](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_personal-information_location).

<a id="entry-ff813d98a9ff4c"></a>

### `codesign/entitlements/photos_library`

Тип `bool`

Включите, чтобы разрешить доступ к библиотеке фотографий пользователя, если она включена, вы также должны предоставить сообщение об использовании в параметре `privacy/photos_library_usage_description`. См. [com.apple.security.personal-information.photos-library](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_security_personal-information_photos-library).

<a id="entry-80082e9663ffbf"></a>

### `codesign/identity`

Тип `String`

«Полное имя», «Общее имя» или хэш SHA-1 подписи удостоверения, используемого для подписания пакета `.app`.

<a id="entry-ecdaf4edfdff57"></a>

### `codesign/installer_identity`

Тип `String`

«Полное имя», «Общее имя» или хэш SHA-1 подписи удостоверения, используемого для подписи пакета установщика `.pkg` для распространения через App Store, используйте удостоверение `3rd Party Mac Developer Installer: `.

<a id="entry-a8783e9aa427c6"></a>

### `codesign/provisioning_profile`

Тип `String`

Файл профиля обеспечения, загруженный из панели управления учетной записью разработчика Apple. См. [Редактирование, загрузка или удаление профилей обеспечения](https://developer.apple.com/help/account/manage-profiles/edit-download-or-delete-profiles).
Можно переопределить с помощью переменной среды `GODOT_MACOS_CODESIGN_PROVISIONING_PROFILE`.

<a id="entry-1fe4e48b158a58"></a>

### `custom_template/debug`

Тип `String`

Путь к пользовательскому шаблону экспорта. Если оставить пустым, будет использоваться шаблон по умолчанию.

<a id="entry-87bd24991d8bff"></a>

### `custom_template/release`

Тип `String`

Путь к пользовательскому шаблону экспорта. Если оставить пустым, будет использоваться шаблон по умолчанию.

<a id="entry-e8818147987ff5"></a>

### `debug/export_console_wrapper`

Тип `int`

Если этот параметр включен, то вместе с экспортированным приложением создается оболочка, которую можно использовать для запуска приложения с выводом на консоль.

<a id="entry-fabefda34538c3"></a>

### `display/high_res`

Тип `bool`

Если `true`, приложение отображается с собственным разрешением дисплея, в противном случае оно всегда отображается с разрешением loDPI и масштабируется ОС при необходимости.

<a id="entry-603ed43b6f63a2"></a>

### `export/distribution_type`

Тип `int`

Цель распространения приложения.

<a id="entry-43625de7dec10d"></a>

### `notarization/api_key`

Тип `String`

Файл ключа эмитента API Apple App Store Connect.
Можно переопределить с помощью переменной среды `GODOT_MACOS_NOTARIZATION_API_KEY`.

<a id="entry-847a56c95ea389"></a>

### `notarization/api_key_id`

Тип `String`

Идентификатор ключа издателя API App Store Connect от Apple.
Можно переопределить с помощью переменной среды `GODOT_MACOS_NOTARIZATION_API_KEY_ID`.

<a id="entry-dc15ca2c513e6c"></a>

### `notarization/api_uuid`

Тип `String`

UUID издателя API Apple App Store Connect.
Можно переопределить с помощью переменной среды `GODOT_MACOS_NOTARIZATION_API_UUID`.

<a id="entry-ef00d118a6082c"></a>

### `notarization/apple_id_name`

Тип `String`

Имя учетной записи Apple ID (адрес электронной почты).
Можно переопределить с помощью переменной среды `GODOT_MACOS_NOTARIZATION_APPLE_ID_NAME`.

<a id="entry-dfed2fc19dd919"></a>

### `notarization/apple_id_password`

Тип `String`

Пароль приложения Apple ID.
Можно переопределить с помощью переменной среды `GODOT_MACOS_NOTARIZATION_APPLE_ID_PASSWORD`.

<a id="entry-84000c591c90f7"></a>

### `notarization/notarization`

Тип `int`

Инструмент для нотариального заверения.

<a id="entry-e7ad547f9ad473"></a>

### `privacy/address_book_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к контактам пользователя (на английском языке).

<a id="entry-bec2845311b890"></a>

### `privacy/address_book_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к контактам пользователя (локализовано).

<a id="entry-922abc5261bbd1"></a>

### `privacy/calendar_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к данным календаря пользователя (на английском языке).

<a id="entry-c3a7301c541744"></a>

### `privacy/calendar_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к данным календаря пользователя (локализовано).

<a id="entry-75fe25e6ad9a88"></a>

### `privacy/camera_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к камере устройства (на английском языке).

<a id="entry-6c16342b4c210e"></a>

### `privacy/camera_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к камере устройства (локализовано).

<a id="entry-90589dac52ecc1"></a>

### `privacy/collected_data/advertising_data/collected`

Тип `bool`

Указывает, собирает ли ваше приложение рекламные данные.

<a id="entry-8b0bbcb7ff129a"></a>

### `privacy/collected_data/advertising_data/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает рекламные данные. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-3e14e14d9e5d25"></a>

### `privacy/collected_data/advertising_data/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение рекламные данные с личностью пользователя.

<a id="entry-bbc07a3a2379c2"></a>

### `privacy/collected_data/advertising_data/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение рекламные данные для отслеживания.

<a id="entry-6ee3e83271ee65"></a>

### `privacy/collected_data/audio_data/collected`

Тип `bool`

Указывает, собирает ли ваше приложение аудиоданные.

<a id="entry-09b7c8c6ab7dd8"></a>

### `privacy/collected_data/audio_data/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает аудиоданные. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-926f600b8df75a"></a>

### `privacy/collected_data/audio_data/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение аудиоданные с личностью пользователя.

<a id="entry-582abde4d8bf34"></a>

### `privacy/collected_data/audio_data/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение аудиоданные для отслеживания.

<a id="entry-455dc3720b8e2c"></a>

### `privacy/collected_data/browsing_history/collected`

Тип `bool`

Указывает, собирает ли ваше приложение историю просмотров.

<a id="entry-90f9ba63dd0d48"></a>

### `privacy/collected_data/browsing_history/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает историю просмотров. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-743baf584c2f75"></a>

### `privacy/collected_data/browsing_history/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение историю просмотров с личностью пользователя.

<a id="entry-9905401130f3f5"></a>

### `privacy/collected_data/browsing_history/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение историю просмотров для отслеживания.

<a id="entry-61aabfd57e82d3"></a>

### `privacy/collected_data/coarse_location/collected`

Тип `bool`

Указывает, собирает ли ваше приложение приблизительные данные о местоположении.

<a id="entry-21824953389801"></a>

### `privacy/collected_data/coarse_location/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает грубые данные о местоположении. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-0b0ebaf1dd5812"></a>

### `privacy/collected_data/coarse_location/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение общие данные о местоположении с личностью пользователя.

<a id="entry-fdc5908b5d3102"></a>

### `privacy/collected_data/coarse_location/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение грубые данные о местоположении для отслеживания.

<a id="entry-c7b5cc9d0612e3"></a>

### `privacy/collected_data/contacts/collected`

Тип `bool`

Указывает, собирает ли ваше приложение контакты.

<a id="entry-33142545f4135b"></a>

### `privacy/collected_data/contacts/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает контакты. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-60288b8b58b96a"></a>

### `privacy/collected_data/contacts/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение контакты с личностью пользователя.

<a id="entry-a11439c04aab74"></a>

### `privacy/collected_data/contacts/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение контакты для отслеживания.

<a id="entry-cb2da121a5d9de"></a>

### `privacy/collected_data/crash_data/collected`

Тип `bool`

Указывает, собирает ли ваше приложение данные о сбоях.

<a id="entry-e41d7bb767f646"></a>

### `privacy/collected_data/crash_data/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает данные о сбоях. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-b08999d7f3e593"></a>

### `privacy/collected_data/crash_data/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение данные о сбоях с личностью пользователя.

<a id="entry-c69709f042e61c"></a>

### `privacy/collected_data/crash_data/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение данные о сбоях для отслеживания.

<a id="entry-f30bcc20e4903c"></a>

### `privacy/collected_data/credit_info/collected`

Тип `bool`

Указывает, собирает ли ваше приложение кредитную информацию.

<a id="entry-cb886d7a0a548c"></a>

### `privacy/collected_data/credit_info/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает кредитную информацию. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-55e389ab527ffc"></a>

### `privacy/collected_data/credit_info/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение кредитную информацию с личностью пользователя.

<a id="entry-745b38b5d6f971"></a>

### `privacy/collected_data/credit_info/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение кредитную информацию для отслеживания.

<a id="entry-fd201eb4cc5a1c"></a>

### `privacy/collected_data/customer_support/collected`

Тип `bool`

Указывает, собирает ли ваше приложение данные о поддержке клиентов.

<a id="entry-b620e901f53bfd"></a>

### `privacy/collected_data/customer_support/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает данные поддержки клиентов. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-58e94e6efcba30"></a>

### `privacy/collected_data/customer_support/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение данные службы поддержки клиентов с личностью пользователя.

<a id="entry-1dc3b71f157592"></a>

### `privacy/collected_data/customer_support/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение данные службы поддержки клиентов для отслеживания.

<a id="entry-b0b3418ae3623d"></a>

### `privacy/collected_data/device_id/collected`

Тип `bool`

Указывает, собирает ли ваше приложение идентификаторы устройств.

<a id="entry-8fa353dceb6f6e"></a>

### `privacy/collected_data/device_id/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает идентификаторы устройств. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-987f2c61254966"></a>

### `privacy/collected_data/device_id/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение идентификаторы устройств с личностью пользователя.

<a id="entry-6c2d6ff1c25a39"></a>

### `privacy/collected_data/device_id/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение идентификаторы устройств для отслеживания.

<a id="entry-c1a6413c4c5d31"></a>

### `privacy/collected_data/email_address/collected`

Тип `bool`

Указывает, собирает ли ваше приложение адреса электронной почты.

<a id="entry-2df418426bdcfd"></a>

### `privacy/collected_data/email_address/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает адрес электронной почты. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-d8cbac848f7aa1"></a>

### `privacy/collected_data/email_address/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение адрес электронной почты с личностью пользователя.

<a id="entry-e6eb4929f5348b"></a>

### `privacy/collected_data/email_address/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение адрес электронной почты для отслеживания.

<a id="entry-77c7c32e95d30a"></a>

### `privacy/collected_data/emails_or_text_messages/collected`

Тип `bool`

Указывает, собирает ли ваше приложение электронные письма или текстовые сообщения.

<a id="entry-f969a1abc0b82a"></a>

### `privacy/collected_data/emails_or_text_messages/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает электронные письма или текстовые сообщения. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-28b16438646144"></a>

### `privacy/collected_data/emails_or_text_messages/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение электронные письма или текстовые сообщения с личностью пользователя.

<a id="entry-b05de3bdd409b9"></a>

### `privacy/collected_data/emails_or_text_messages/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение для отслеживания электронные письма или текстовые сообщения.

<a id="entry-99ff5d949db7c4"></a>

### `privacy/collected_data/environment_scanning/collected`

Тип `bool`

Указывает, собирает ли ваше приложение данные сканирования среды.

<a id="entry-9618755be57ed4"></a>

### `privacy/collected_data/environment_scanning/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает данные сканирования среды. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-873d64e2f73fd4"></a>

### `privacy/collected_data/environment_scanning/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение данные сканирования среды с личностью пользователя.

<a id="entry-bee3e38ad65e57"></a>

### `privacy/collected_data/environment_scanning/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение данные сканирования среды для отслеживания.

<a id="entry-3d16dd4cb9754e"></a>

### `privacy/collected_data/fitness/collected`

Тип `bool`

Указывает, собирает ли ваше приложение данные о фитнесе и упражнениях.

<a id="entry-215dc78cea4496"></a>

### `privacy/collected_data/fitness/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает данные о фитнесе и упражнениях. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-23191a322f5c9e"></a>

### `privacy/collected_data/fitness/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение данные о фитнесе и упражнениях с личностью пользователя.

<a id="entry-7ebeaefd1e3192"></a>

### `privacy/collected_data/fitness/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение данные о фитнесе и упражнениях для отслеживания.

<a id="entry-0d6066ded9b36a"></a>

### `privacy/collected_data/gameplay_content/collected`

Тип `bool`

Указывает, собирает ли ваше приложение игровой контент.

<a id="entry-a3aab998979c57"></a>

### `privacy/collected_data/gameplay_content/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает игровой контент. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-339b318b63da08"></a>

### `privacy/collected_data/gameplay_content/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение игровой контент с личностью пользователя.

<a id="entry-a1e178669674ec"></a>

### `privacy/collected_data/gameplay_content/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение игровой контент для отслеживания.

<a id="entry-4a20d902bc5e25"></a>

### `privacy/collected_data/hands/collected`

Тип `bool`

Указывает, собирает ли ваше приложение данные о строении и движениях рук пользователя.

<a id="entry-959189acebca4f"></a>

### `privacy/collected_data/hands/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает структуру и движения рук пользователя. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-b05adfc4ae82c8"></a>

### `privacy/collected_data/hands/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение строение руки и движения руки пользователя с его личностью.

<a id="entry-04650320b27d5d"></a>

### `privacy/collected_data/hands/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение строение руки пользователя и его движения для отслеживания.

<a id="entry-ac6f5a4c149982"></a>

### `privacy/collected_data/head/collected`

Тип `bool`

Указывает, регистрирует ли ваше приложение движения головы пользователя.

<a id="entry-3660ed308b9eb7"></a>

### `privacy/collected_data/head/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает движения головы пользователя. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-0844fdfd561a44"></a>

### `privacy/collected_data/head/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение движение головы пользователя с его личностью.

<a id="entry-8eee5021432502"></a>

### `privacy/collected_data/head/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение движение головы пользователя для отслеживания.

<a id="entry-f0e04ed9b7920c"></a>

### `privacy/collected_data/health/collected`

Тип `bool`

Указывает, собирает ли ваше приложение данные о состоянии здоровья и медицинские данные.

<a id="entry-979453d8f01124"></a>

### `privacy/collected_data/health/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает данные о здоровье и медицине. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-3f7d4340343890"></a>

### `privacy/collected_data/health/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение данные о состоянии здоровья и медицинские данные с личностью пользователя.

<a id="entry-f133ee6e012533"></a>

### `privacy/collected_data/health/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение данные о состоянии здоровья и медицинские данные для отслеживания.

<a id="entry-3f65233fb045d6"></a>

### `privacy/collected_data/name/collected`

Тип `bool`

Указывает, собирает ли ваше приложение имя пользователя.

<a id="entry-8cf67b0b831587"></a>

### `privacy/collected_data/name/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает имя пользователя. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-92397b1740135e"></a>

### `privacy/collected_data/name/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение имя пользователя с его личностью.

<a id="entry-3ee17d2f8a28c2"></a>

### `privacy/collected_data/name/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение имя пользователя для отслеживания.

<a id="entry-16d5d91fab8ec8"></a>

### `privacy/collected_data/other_contact_info/collected`

Тип `bool`

Указывает, собирает ли ваше приложение какую-либо другую контактную информацию.

<a id="entry-7897d593ea66c7"></a>

### `privacy/collected_data/other_contact_info/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает любую другую контактную информацию. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-3889643e9ef510"></a>

### `privacy/collected_data/other_contact_info/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение какую-либо другую контактную информацию с личностью пользователя.

<a id="entry-f4a3f89d182944"></a>

### `privacy/collected_data/other_contact_info/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение какую-либо другую контактную информацию для отслеживания.

<a id="entry-89af20e6d4b825"></a>

### `privacy/collected_data/other_data_types/collected`

Тип `bool`

Указывает, собирает ли ваше приложение какие-либо другие данные.

<a id="entry-9428c501eb933c"></a>

### `privacy/collected_data/other_data_types/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает любые другие данные. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-6eeb075ae1811e"></a>

### `privacy/collected_data/other_data_types/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение какие-либо другие данные с личностью пользователя.

<a id="entry-8eb9a274ee5048"></a>

### `privacy/collected_data/other_data_types/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение какие-либо другие данные для отслеживания.

<a id="entry-aee61cd9f84ded"></a>

### `privacy/collected_data/other_diagnostic_data/collected`

Тип `bool`

Указывает, собирает ли ваше приложение какие-либо другие диагностические данные.

<a id="entry-a80de2c5c7c5d9"></a>

### `privacy/collected_data/other_diagnostic_data/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает любые другие диагностические данные. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-97ef8d2b558f31"></a>

### `privacy/collected_data/other_diagnostic_data/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение какие-либо другие диагностические данные с личностью пользователя.

<a id="entry-13fb9d63bac328"></a>

### `privacy/collected_data/other_diagnostic_data/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение какие-либо другие диагностические данные для отслеживания.

<a id="entry-0b614cc73e731f"></a>

### `privacy/collected_data/other_financial_info/collected`

Тип `bool`

Указывает, собирает ли ваше приложение какую-либо другую финансовую информацию.

<a id="entry-4b963c6420d026"></a>

### `privacy/collected_data/other_financial_info/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает любую другую финансовую информацию. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-6593c883247b5e"></a>

### `privacy/collected_data/other_financial_info/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение какую-либо другую финансовую информацию с личностью пользователя.

<a id="entry-903b385a0d7ffc"></a>

### `privacy/collected_data/other_financial_info/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение какую-либо другую финансовую информацию для отслеживания.

<a id="entry-753e57ea4c8829"></a>

### `privacy/collected_data/other_usage_data/collected`

Тип `bool`

Указывает, собирает ли ваше приложение какие-либо другие данные об использовании.

<a id="entry-202b1ebbfb4b09"></a>

### `privacy/collected_data/other_usage_data/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает любые другие данные об использовании. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-33678b29ca0cf5"></a>

### `privacy/collected_data/other_usage_data/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение какие-либо другие данные об использовании с личностью пользователя.

<a id="entry-5b4f79d613d41e"></a>

### `privacy/collected_data/other_usage_data/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение какие-либо другие данные об использовании для отслеживания.

<a id="entry-e8c050b9973b71"></a>

### `privacy/collected_data/other_user_content/collected`

Тип `bool`

Указывает, собирает ли ваше приложение какой-либо другой пользовательский контент.

<a id="entry-4a7b9590d8c22c"></a>

### `privacy/collected_data/other_user_content/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает любой другой контент, созданный пользователем. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-3df52353ece008"></a>

### `privacy/collected_data/other_user_content/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение какой-либо другой пользовательский контент с личностью пользователя.

<a id="entry-525944521ea81b"></a>

### `privacy/collected_data/other_user_content/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение какой-либо другой пользовательский контент для отслеживания.

<a id="entry-ba6559e37968f8"></a>

### `privacy/collected_data/payment_info/collected`

Тип `bool`

Указывает, собирает ли ваше приложение платежную информацию.

<a id="entry-b12d15f4b8cfd5"></a>

### `privacy/collected_data/payment_info/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает платежную информацию. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-659388dd586abc"></a>

### `privacy/collected_data/payment_info/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение платежную информацию с личностью пользователя.

<a id="entry-b1549a8fe93246"></a>

### `privacy/collected_data/payment_info/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение платежную информацию для отслеживания.

<a id="entry-6d31306ffaea9c"></a>

### `privacy/collected_data/performance_data/collected`

Тип `bool`

Указывает, собирает ли ваше приложение данные о производительности.

<a id="entry-3104dc050fb706"></a>

### `privacy/collected_data/performance_data/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает данные о производительности. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-73cf8ac3a6aaf3"></a>

### `privacy/collected_data/performance_data/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение данные о производительности с личностью пользователя.

<a id="entry-bac701ba7a3aaa"></a>

### `privacy/collected_data/performance_data/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение данные о производительности для отслеживания.

<a id="entry-0470497c9b3c92"></a>

### `privacy/collected_data/phone_number/collected`

Тип `bool`

Указывает, собирает ли ваше приложение номер телефона.

<a id="entry-712fe32dfbcdcb"></a>

### `privacy/collected_data/phone_number/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает номер телефона. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-3d781f9a1a750b"></a>

### `privacy/collected_data/phone_number/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение номер телефона с личностью пользователя.

<a id="entry-f8805e5677f6b0"></a>

### `privacy/collected_data/phone_number/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение номер телефона для отслеживания.

<a id="entry-0e08b887b078df"></a>

### `privacy/collected_data/photos_or_videos/collected`

Тип `bool`

Указывает, собирает ли ваше приложение фотографии или видео.

<a id="entry-7dff067f003fa9"></a>

### `privacy/collected_data/photos_or_videos/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает фотографии или видео. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-f44ededdd2218d"></a>

### `privacy/collected_data/photos_or_videos/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение фотографии или видео с личностью пользователя.

<a id="entry-f19686c04d0fa4"></a>

### `privacy/collected_data/photos_or_videos/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение фотографии или видео для отслеживания.

<a id="entry-5944b3be57713d"></a>

### `privacy/collected_data/physical_address/collected`

Тип `bool`

Указывает, собирает ли ваше приложение физический адрес.

<a id="entry-aec0d6591ab5b0"></a>

### `privacy/collected_data/physical_address/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает физический адрес. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-f4d1af967b43f9"></a>

### `privacy/collected_data/physical_address/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение физический адрес с личностью пользователя.

<a id="entry-abc704598a0e25"></a>

### `privacy/collected_data/physical_address/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение физический адрес для отслеживания.

<a id="entry-55e01f5d9a57dd"></a>

### `privacy/collected_data/precise_location/collected`

Тип `bool`

Указывает, собирает ли ваше приложение точные данные о местоположении.

<a id="entry-2c1594442fb3fb"></a>

### `privacy/collected_data/precise_location/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает точные данные о местоположении. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-a260885e2ca08c"></a>

### `privacy/collected_data/precise_location/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение точные данные о местоположении с личностью пользователя.

<a id="entry-f1ff4016517ef5"></a>

### `privacy/collected_data/precise_location/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение точные данные о местоположении для отслеживания.

<a id="entry-852f62253c5faf"></a>

### `privacy/collected_data/product_interaction/collected`

Тип `bool`

Указывает, собирает ли ваше приложение данные о взаимодействии с продуктом.

<a id="entry-6fda08f19d445a"></a>

### `privacy/collected_data/product_interaction/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает данные о взаимодействии с продуктом. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-c211788c621221"></a>

### `privacy/collected_data/product_interaction/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение данные о взаимодействии с продуктом с личностью пользователя.

<a id="entry-8688975fd457a6"></a>

### `privacy/collected_data/product_interaction/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение данные о взаимодействии с продуктом для отслеживания.

<a id="entry-20c191c124e768"></a>

### `privacy/collected_data/purchase_history/collected`

Тип `bool`

Указывает, собирает ли ваше приложение историю покупок.

<a id="entry-c1b3172bcf3c86"></a>

### `privacy/collected_data/purchase_history/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает историю покупок. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-f6f901167490a5"></a>

### `privacy/collected_data/purchase_history/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение историю покупок с личностью пользователя.

<a id="entry-276c544239005a"></a>

### `privacy/collected_data/purchase_history/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение историю покупок для отслеживания.

<a id="entry-9c9fe7e9d17919"></a>

### `privacy/collected_data/search_history/collected`

Тип `bool`

Указывает, собирает ли ваше приложение историю поиска.

<a id="entry-e6a762bddf9ea6"></a>

### `privacy/collected_data/search_history/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает историю поиска. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-8dc778a9a49b3c"></a>

### `privacy/collected_data/search_history/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение историю поиска с личностью пользователя.

<a id="entry-98322ab32b964e"></a>

### `privacy/collected_data/search_history/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение историю поиска для отслеживания.

<a id="entry-4485f3459268c6"></a>

### `privacy/collected_data/sensitive_info/collected`

Тип `bool`

Указывает, собирает ли ваше приложение конфиденциальную информацию пользователя.

<a id="entry-c8c3806a9d44e2"></a>

### `privacy/collected_data/sensitive_info/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает конфиденциальную информацию пользователя. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-ce3f2a0d5f00d6"></a>

### `privacy/collected_data/sensitive_info/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение конфиденциальную информацию пользователя с его личностью.

<a id="entry-cb8f7ace95852a"></a>

### `privacy/collected_data/sensitive_info/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение конфиденциальную информацию пользователя для отслеживания.

<a id="entry-4bb2d56de37157"></a>

### `privacy/collected_data/user_id/collected`

Тип `bool`

Указывает, собирает ли ваше приложение идентификаторы пользователей.

<a id="entry-f3ddd712fb129c"></a>

### `privacy/collected_data/user_id/collection_purposes`

Тип `int`

Причины, по которым ваше приложение собирает идентификаторы пользователей. См. [Описание использования данных в манифестах конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_data_use_in_privacy_manifests).

<a id="entry-512cc0189e3edb"></a>

### `privacy/collected_data/user_id/linked_to_user`

Тип `bool`

Указывает, связывает ли ваше приложение идентификаторы пользователей с личностью пользователя.

<a id="entry-06d27d5fb22d8c"></a>

### `privacy/collected_data/user_id/used_for_tracking`

Тип `bool`

Указывает, использует ли ваше приложение идентификаторы пользователей для отслеживания.

<a id="entry-5c72df148beb33"></a>

### `privacy/desktop_folder_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к папке «Рабочий стол» пользователя (на английском языке).

<a id="entry-c2e9537129b3c0"></a>

### `privacy/desktop_folder_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к папке «Рабочий стол» пользователя (локализовано).

<a id="entry-6ab60b5b780fd2"></a>

### `privacy/documents_folder_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к папке «Документы» пользователя (на английском языке).

<a id="entry-c69a13f9129996"></a>

### `privacy/documents_folder_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к папке «Документы» пользователя (локализовано).

<a id="entry-a16329a191c0bb"></a>

### `privacy/downloads_folder_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к папке «Загрузки» пользователя (на английском языке).

<a id="entry-2a013dd515f61c"></a>

### `privacy/downloads_folder_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к папке «Загрузки» пользователя (локализовано).

<a id="entry-fa8e6aa56f47f3"></a>

### `privacy/location_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к информации о местоположении пользователя (на английском языке).

<a id="entry-782d97aa09dc77"></a>

### `privacy/location_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к информации о местоположении пользователя (локализовано).

<a id="entry-04f9de573990d1"></a>

### `privacy/microphone_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к микрофону устройства (на английском языке).

<a id="entry-3b1b794d9094f4"></a>

### `privacy/microphone_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к микрофону устройства (локализовано).

<a id="entry-7a9ed584c16b68"></a>

### `privacy/network_volumes_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к сетевым дискам пользователя (на английском языке).

<a id="entry-c175118e54f2dd"></a>

### `privacy/network_volumes_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к сетевым дискам пользователя (локализовано).

<a id="entry-f47c3b933d96fa"></a>

### `privacy/photos_library_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к библиотеке фотографий пользователя (на английском языке).

<a id="entry-135a29e5b9ed7c"></a>

### `privacy/photos_library_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к библиотеке фотографий пользователя (локализовано).

<a id="entry-d48c71fed03ad9"></a>

### `privacy/removable_volumes_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к съемным дискам пользователя (на английском языке).

<a id="entry-a43d5d61ba1327"></a>

### `privacy/removable_volumes_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к съемным дискам пользователя (локализовано).

<a id="entry-0f2de45b8721e0"></a>

### `privacy/tracking_domains`

Тип `PackedStringArray`

Список интернет-доменов, к которым подключается ваше приложение, которые занимаются отслеживанием. См. [Файлы манифеста конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files).

<a id="entry-1f973bfd07f210"></a>

### `privacy/tracking_enabled`

Тип `bool`

Указывает, использует ли ваше приложение данные для отслеживания. См. [Файлы манифеста конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files).

<a id="entry-0e82a621e45b5f"></a>

### `shader_baker/enabled`

Тип `bool`

Если `true`, шейдеры будут скомпилированы и встроены в приложение. Эта опция поддерживается только при использовании рендереров Forward+ или Mobile.
**Примечание:** При экспорте в качестве выделенного сервера запекатель шейдеров всегда отключен, поскольку рендеринг не выполняется.

<a id="entry-df51040277305c"></a>

### `ssh_remote_deploy/cleanup_script`

Тип `String`

Код скрипта для выполнения на удаленном хосте после завершения работы приложения.
В скрипте можно использовать следующие переменные:
- `{temp_dir}` - Путь к временной папке на удаленном компьютере, в которую загружаются приложение и скрипты.
- `{archive_name}` - Имя ZIP-архива, содержащего загруженное приложение.
- `{exe_name}` - Имя исполняемого файла приложения.
- `{cmd_args}` - Массив аргументов командной строки для приложения.

<a id="entry-faec99d0490a0a"></a>

### `ssh_remote_deploy/enabled`

Тип `bool`

Позволяет выполнять удаленное развертывание с использованием SSH/SCP.

<a id="entry-c2f7f73cf527cc"></a>

### `ssh_remote_deploy/extra_args_scp`

Тип `String`

Массив дополнительных аргументов командной строки, переданных SCP.

<a id="entry-7430b7220dd4c9"></a>

### `ssh_remote_deploy/extra_args_ssh`

Тип `String`

Массив дополнительных аргументов командной строки, переданных в SSH.

<a id="entry-36973d144267d9"></a>

### `ssh_remote_deploy/host`

Тип `String`

Имя пользователя и адрес SSH удаленного хоста в формате `user@address`.

<a id="entry-0646b148a47b5a"></a>

### `ssh_remote_deploy/port`

Тип `String`

Номер порта SSH удаленного хоста.

<a id="entry-77a5941d6104d8"></a>

### `ssh_remote_deploy/run_script`

Тип `String`

Код скрипта для выполнения на удаленном хосте при запуске приложения.
В скрипте можно использовать следующие переменные:
- `{temp_dir}` - Путь к временной папке на удаленном компьютере, в которую загружаются приложение и скрипты.
- `{archive_name}` - Имя ZIP-архива, содержащего загруженное приложение.
- `{exe_name}` - Имя исполняемого файла приложения.
- `{cmd_args}` - Массив аргументов командной строки для приложения.

<a id="entry-c4b2d9ea3ea535"></a>

### `xcode/platform_build`

Тип `String`

Номер сборки macOS, используемый для сборки исполняемого файла приложения.

<a id="entry-ce1aca08b6dd7a"></a>

### `xcode/sdk_build`

Тип `String`

Номер сборки macOS SDK, используемый для сборки исполняемого файла приложения.

<a id="entry-b615d448009fd7"></a>

### `xcode/sdk_name`

Тип `String`

Имя macOS SDK, используемое для сборки исполняемого файла приложения.

<a id="entry-e88aeda718c7c1"></a>

### `xcode/sdk_version`

Тип `String`

Версия macOS SDK, используемая для сборки исполняемого файла приложения в формате `major.minor`.

<a id="entry-7386d74850b5e2"></a>

### `xcode/xcode_build`

Тип `String`

Номер сборки Xcode, используемый для сборки исполняемого файла приложения.

<a id="entry-1a51dae73e459f"></a>

### `xcode/xcode_version`

Тип `String`

Версия Xcode, используемая для сборки исполняемого файла приложения.

## Реализация в исходниках

- [platform/macos/export/export_plugin.cpp](../source/platform/72b5d6bdf8391a.html)
- [platform/macos/export/export_plugin.h](../source/platform/84f32ff7b4bb64.html)
