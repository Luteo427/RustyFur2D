# EditorExportPlatformIOS

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [EditorExportPlatformAppleEmbedded](type-EditorExportPlatformAppleEmbedded.md) → [EditorExportPlatform](type-EditorExportPlatform.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/platform/ios/doc_classes/EditorExportPlatformIOS.xml)

Экспортер для iOS.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Exporting for iOS](../manual/tutorials/export/exporting_for_ios.html)
- [iOS plugins documentation index](../manual/tutorials/platform/ios/index.html)

## Свойства

<a id="entry-993fdeffe6391d"></a>

### `application/additional_plist_content`

Тип `String`

Дополнительные данные, добавленные в корневой раздел `<dict>` файла [Info.plist](https://developer.apple.com/documentation/bundleresources/information_property_list). Значение должно быть разделом XML с парами элементов «ключ-значение», например:


```
<key>key_name</key>
<string>value</string>
```

<a id="entry-a6ec8d157b5256"></a>

### `application/app_store_team_id`

Тип `String`

Apple Team ID, уникальная строка из 10 символов. Чтобы найти свой Team ID, проверьте раздел «Сведения о членстве» на панели управления учетной записью разработчика Apple или «Организационное подразделение» вашего сертификата подписи кода. См. [Найдите свой Team ID](https://developer.apple.com/help/account/manage-your-team/locate-your-team-id).

<a id="entry-7ee773468beb1f"></a>

### `application/bundle_identifier`

Тип `String`

Уникальный идентификатор приложения в формате обратного DNS может содержать только буквенно-цифровые символы (`A-Z`, `a-z` и `0-9`), дефисы (`-`) и точки (`.`).

<a id="entry-d9ff19d8f61a48"></a>

### `application/code_sign_identity_debug`

Тип `String`

«Полное имя», «Общее имя» или хэш SHA-1 подписи удостоверения, используемого для отладочного экспорта.

<a id="entry-977a3668ec3e06"></a>

### `application/code_sign_identity_release`

Тип `String`

«Полное имя», «Общее имя» или хэш SHA-1 подписи удостоверения, используемого для экспорта релиза.

<a id="entry-0ec198a52ee93b"></a>

### `application/delete_old_export_files_unconditionally`

Тип `bool`

Если `true`, существующие «имя проекта» и «имя проекта.xcodeproj» в каталоге назначения экспорта будут безусловно удалены во время экспорта.

<a id="entry-bcc6029302b7bc"></a>

### `application/export_method_debug`

Тип `int`

Цель распространения приложения (экспорт отладки).

<a id="entry-d248f9219d8cd6"></a>

### `application/export_method_release`

Тип `int`

Цель распространения приложения (экспорт релиза).

<a id="entry-986f3f406b2025"></a>

### `application/export_project_only`

Тип `bool`

Если `true`, экспортирует файлы проекта iOS без создания файла XCArchive или `.ipa`. Если `false`, экспортирует файлы проекта iOS и одновременно создает файл XCArchive и `.ipa`. При объединении Godot с Fastlane или другими конвейерами сборки вы можете установить это значение в `true`.

<a id="entry-5d1bfacec35dca"></a>

### `application/icon_interpolation`

Тип `int`

Метод интерполяции, используемый для изменения размера значка приложения.

<a id="entry-ac6b4cc3aef702"></a>

### `application/min_ios_version`

Тип `String`

Минимальная версия iOS, необходимая для запуска этого приложения в формате `major.minor.patch` или `major.minor`, может содержать только числовые символы (`0-9`) и точки (`.`).

<a id="entry-3314f883ff89b9"></a>

### `application/provisioning_profile_specifier_debug`

Тип `String`

Имя профиля подготовки. Устанавливает Xcode PROVISIONING_PROFILE_SPECIFIER для отладки. [Используется для ручной подготовки](https://developer.apple.com/documentation/xcode/build-settings-reference#Provisioning-Profile).
Можно переопределить с помощью переменной среды `GODOT_APPLE_PLATFORM_PROFILE_SPECIFIER_DEBUG`.

<a id="entry-4027e6d08ebeea"></a>

### `application/provisioning_profile_specifier_release`

Тип `String`

Имя профиля подготовки. Устанавливает Xcode PROVISIONING_PROFILE_SPECIFIER для выпуска. [Используется для ручной подготовки](https://developer.apple.com/documentation/xcode/build-settings-reference#Provisioning-Profile).
Можно переопределить с помощью переменной среды `GODOT_APPLE_PLATFORM_PROFILE_SPECIFIER_RELEASE`.

<a id="entry-112f03cf7e5c9f"></a>

### `application/provisioning_profile_uuid_debug`

Тип `String`

UUID профиля обеспечения. Если оставить пустым, Xcode автоматически загрузит или создаст профиль обеспечения. См. [Редактирование, загрузка или удаление профилей обеспечения](https://developer.apple.com/help/account/manage-profiles/edit-download-or-delete-profiles).
Можно переопределить с помощью переменной среды `GODOT_APPLE_PLATFORM_PROVISIONING_PROFILE_UUID_DEBUG`.

<a id="entry-4eb7083d05c0d5"></a>

### `application/provisioning_profile_uuid_release`

Тип `String`

UUID профиля обеспечения. Если оставить пустым, Xcode автоматически загрузит или создаст профиль обеспечения. См. [Редактирование, загрузка или удаление профилей обеспечения](https://developer.apple.com/help/account/manage-profiles/edit-download-or-delete-profiles).
Можно переопределить с помощью переменной среды `GODOT_APPLE_PLATFORM_PROVISIONING_PROFILE_UUID_RELEASE`.

<a id="entry-88dddc7a916961"></a>

### `application/short_version`

Тип `String`

Версия приложения видна пользователю. Может содержать только цифры (`0-9`) и точки (`.`). Если оставить пустым, возвращается к `ProjectSettings.application/config/version`.
**Примечание:** Это значение используется для параметра *Identity > Version* в сгенерированном проекте Xcode.

<a id="entry-a720ae3705a32f"></a>

### `application/signature`

Тип `String`

Четырехзначный код создателя, относящийся к конкретному пакету. Необязательно.

<a id="entry-5c67f4ebe5555a"></a>

### `application/targeted_device_family`

Тип `int`

Поддерживаемое семейство устройств.

<a id="entry-4d2660e0b118d0"></a>

### `application/version`

Тип `String`

Машиночитаемая версия приложения в формате `major.minor.patch`. Может содержать только цифры (`0-9`) и точки (`.`). Необходимо увеличивать версию с каждой новой версией, публикуемой в App Store. Если оставить её пустой, возвращается к `ProjectSettings.application/config/version`.
**Примечание:** Это значение используется для параметра *Identity > Build* в сгенерированном проекте Xcode.

<a id="entry-fff2b39e5193cb"></a>

### `architectures/arm64`

Тип `bool`

Если `true`, двоичные файлы `arm64` включаются в экспортируемый проект.

<a id="entry-3b798b708f4988"></a>

### `capabilities/access_wifi`

Тип `bool`

Если `true`, сетевые функции, связанные с доступом Wi-Fi, включены. См. [Требуемые возможности устройства](https://developer.apple.com/support/required-device-capabilities/).

<a id="entry-ac1c4d9a608c97"></a>

### `capabilities/additional`

Тип `PackedStringArray`

Дополнительные данные добавлены в массив `UIRequiredDeviceCapabilities` файла `Info.plist`.

<a id="entry-e66c2f53019f8d"></a>

### `capabilities/performance_a12`

Тип `bool`

Требует графической производительности и функций чипов A12 Bionic и более поздних версий (устройств, поддерживающих все функции рендерера Vulkan).
Включение этой опции ограничивает поддерживаемые устройства: iPhone XS, iPhone XR, iPad Mini (5-го поколения), iPad Air (3-го поколения), iPad (8-го поколения) и новее.

<a id="entry-7b07c7f4d8590c"></a>

### `capabilities/performance_gaming_tier`

Тип `bool`

Требует графической производительности и функций чипов A17 Pro и более поздних версий. 
Включение этой опции ограничивает поддерживаемые устройства: iPhone 15 Pro и новее.

<a id="entry-1fe4e48b158a58"></a>

### `custom_template/debug`

Тип `String`

Путь к пользовательскому шаблону экспорта. Если оставить пустым, будет использоваться шаблон по умолчанию.

<a id="entry-87bd24991d8bff"></a>

### `custom_template/release`

Тип `String`

Путь к пользовательскому шаблону экспорта. Если оставить пустым, будет использоваться шаблон по умолчанию.

<a id="entry-d01dc2d6888e1a"></a>

### `entitlements/additional`

Тип `String`

Дополнительные данные, добавленные в корневой раздел `<dict>` файла [.entitlements](https://developer.apple.com/documentation/bundleresources/entitlements). Значение должно быть разделом XML с парами элементов ключ-значение, например:


```
<key>key_name</key>
<string>value</string>
```

<a id="entry-46c65a0def870f"></a>

### `entitlements/game_center`

Тип `bool`

Если `true`, разрешает доступ к функциям Game Center. См. [com.apple.developer.game-center](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_developer_game-center).

<a id="entry-d24eee5ba11fff"></a>

### `entitlements/increased_memory_limit`

Тип `bool`

Если `true`, это намекает, что приложение может работать лучше с более высоким лимитом памяти. См. [com.apple.developer.kernel.increased-memory-limit](https://developer.apple.com/documentation/bundleresources/entitlements/com_apple_developer_kernel_increased-memory-limit).

<a id="entry-63af3342dcebc7"></a>

### `entitlements/push_notifications`

Тип `String`

Среда для службы Apple Push Notification. См. [aps-environment](https://developer.apple.com/documentation/bundleresources/entitlements/aps-environment).

<a id="entry-3c6cb6d960cec7"></a>

### `icons/app_store_1024x1024`

Тип `String`

Файл значка приложения App Store. Если оставить пустым, он будет возвращаться к `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-ece4fb238b88ae"></a>

### `icons/app_store_1024x1024_dark`

Тип `String`

Файл значка приложения App Store, темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-5abe06bac660e1"></a>

### `icons/app_store_1024x1024_tinted`

Тип `String`

Файл значка приложения App Store, тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-f19b907f9c2065"></a>

### `icons/icon_1024x1024`

Тип `String`

Базовый значок приложения, используемый для генерации других значков. Если оставить пустым, он будет возвращаться к `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-b1abf03178c764"></a>

### `icons/icon_1024x1024_dark`

Тип `String`

Базовая иконка приложения, используемая для генерации других иконок, темная версия. См. [Иконки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-a08575ea683fba"></a>

### `icons/icon_1024x1024_tinted`

Тип `String`

Базовый значок приложения, используемый для генерации других значков, тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-ec67cb003f0fda"></a>

### `icons/ios_128x128`

Тип `String`

Файл значка приложения iOS 64x64 (2x DPI). Если оставить пустым, будет использоваться `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-fd50bf99820590"></a>

### `icons/ios_128x128_dark`

Тип `String`

Файл значка приложения iOS 64x64 (2x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-47b12a32afc526"></a>

### `icons/ios_128x128_tinted`

Тип `String`

Файл значка приложения iOS 64x64 (2x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-c9d0bb5e6d0d0b"></a>

### `icons/ios_136x136`

Тип `String`

Файл значка приложения iOS 68x68 (2x DPI). Если оставить пустым, будет использоваться `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-320b4ca6408aed"></a>

### `icons/ios_136x136_dark`

Тип `String`

Файл иконки приложения iOS 68x68 (2x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-c4a8e4b4e0d501"></a>

### `icons/ios_136x136_tinted`

Тип `String`

Файл значка приложения iOS 68x68 (2x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-96ff6f99fd9418"></a>

### `icons/ios_192x192`

Тип `String`

Файл значка приложения iOS 64x64 (3x DPI). Если оставить пустым, будет использоваться `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-7cb5408eced690"></a>

### `icons/ios_192x192_dark`

Тип `String`

Файл значка приложения iOS 64x64 (3x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-cb7f0c34bd024b"></a>

### `icons/ios_192x192_tinted`

Тип `String`

Файл значка приложения iOS 64x64 (3x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-556f2c3ef215d0"></a>

### `icons/ipad_152x152`

Тип `String`

Файл значка приложения домашнего экрана на iPad (2x DPI). Если оставить пустым, то будет использоваться `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-b9ad64c4ac428d"></a>

### `icons/ipad_152x152_dark`

Тип `String`

Файл значка приложения домашнего экрана на iPad (2x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-a47acd8aeb324a"></a>

### `icons/ipad_152x152_tinted`

Тип `String`

Файл значка приложения домашнего экрана на iPad (2x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-d597efec7619fb"></a>

### `icons/ipad_167x167`

Тип `String`

Файл значка приложения домашнего экрана на iPad (3x DPI). Если оставить пустым, то будет использоваться `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-64d15cc8020f97"></a>

### `icons/ipad_167x167_dark`

Тип `String`

Файл значка приложения домашнего экрана на iPad (3x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-7effa8bc0cf46f"></a>

### `icons/ipad_167x167_tinted`

Тип `String`

Файл значка приложения домашнего экрана на iPad (3x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-8ecb44f8800c3b"></a>

### `icons/iphone_120x120`

Тип `String`

Файл значка приложения на главном экране iPhone (2x DPI). Если оставить его пустым, он будет возвращен к `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-cf8551c0d5fe48"></a>

### `icons/iphone_120x120_dark`

Тип `String`

Файл значка приложения домашнего экрана на iPhone (2x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-9395556137f733"></a>

### `icons/iphone_120x120_tinted`

Тип `String`

Файл значка приложения на главном экране iPhone (2x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-d30a6737245d27"></a>

### `icons/iphone_180x180`

Тип `String`

Файл значка приложения на главном экране iPhone (3x DPI). Если оставить его пустым, он будет возвращен к `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-267ed6e5725843"></a>

### `icons/iphone_180x180_dark`

Тип `String`

Файл значка приложения домашнего экрана на iPhone (3x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-f3ba001c6f3a71"></a>

### `icons/iphone_180x180_tinted`

Тип `String`

Файл значка приложения на главном экране iPhone (3x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-f97f9b3a67ec0b"></a>

### `icons/notification_40x40`

Тип `String`

Файл значка уведомления на iPad и iPhone (2x DPI). Если оставить пустым, он будет возвращен к `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-cce59acb1f6106"></a>

### `icons/notification_40x40_dark`

Тип `String`

Файл значка уведомления на iPad и iPhone (2x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-823e5856e337a3"></a>

### `icons/notification_40x40_tinted`

Тип `String`

Файл значка уведомления на iPad и iPhone (2x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-1a4cb40822776c"></a>

### `icons/notification_60x60`

Тип `String`

Файл значка уведомления на iPhone (3x DPI). Если оставить пустым, он будет возвращаться к `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-7941041440b8b6"></a>

### `icons/notification_60x60_dark`

Тип `String`

Файл значка уведомления на iPhone (3x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-808479ee0e9bc8"></a>

### `icons/notification_60x60_tinted`

Тип `String`

Файл значка уведомления на iPhone (3x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-f9a50183a085af"></a>

### `icons/notification_76x76`

Тип `String`

Файл значка уведомления на iPad и iPhone (2x DPI). Если оставить пустым, он будет возвращен к `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-25b4ed9f4d88eb"></a>

### `icons/notification_76x76_dark`

Тип `String`

Файл значка уведомления на iPad и iPhone (2x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-c231d7f0f61c78"></a>

### `icons/notification_76x76_tinted`

Тип `String`

Файл значка уведомления на iPad и iPhone (2x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-9691bfa46f35da"></a>

### `icons/notification_114x114`

Тип `String`

Файл значка уведомления на iPad и iPhone (3x DPI). Если оставить пустым, он будет возвращен к `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-7d6bfa9f0bac3a"></a>

### `icons/notification_114x114_dark`

Тип `String`

Файл значка уведомления на iPad и iPhone (3x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-9960edf09db2da"></a>

### `icons/notification_114x114_tinted`

Тип `String`

Файл значка уведомления на iPad и iPhone (3x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-416e473662dd67"></a>

### `icons/settings_58x58`

Тип `String`

Файл значка настроек приложения на iPad и iPhone (2x DPI). Если оставить пустым, то будет использоваться `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-88338bbcf19e32"></a>

### `icons/settings_58x58_dark`

Тип `String`

Файл значка настроек приложения на iPad и iPhone (2x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-2c5592219e4d86"></a>

### `icons/settings_58x58_tinted`

Тип `String`

Файл значка настроек приложения на iPad и iPhone (2x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-ff9a0d5a5c3422"></a>

### `icons/settings_87x87`

Тип `String`

Файл значка настроек приложения на iPhone (3x DPI). Если оставить его пустым, он будет возвращен к `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-7e05633fff2598"></a>

### `icons/settings_87x87_dark`

Тип `String`

Файл значка настроек приложения на iPhone (3x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-c77994d30b1c07"></a>

### `icons/settings_87x87_tinted`

Тип `String`

Файл значка настроек приложения на iPhone (3x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-e8cc9a329ada60"></a>

### `icons/spotlight_80x80`

Тип `String`

Файл значка Spotlight на iPad и iPhone (2x DPI). Если оставить пустым, то будет использоваться `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-999aa0aa63ae3a"></a>

### `icons/spotlight_80x80_dark`

Тип `String`

Файл значка Spotlight на iPad и iPhone (2x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-6f1cf1e55cf7e6"></a>

### `icons/spotlight_80x80_tinted`

Тип `String`

Файл значка Spotlight на iPad и iPhone (2x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-b3502add690d3f"></a>

### `icons/spotlight_120x120`

Тип `String`

Файл значка Spotlight на iPad и iPhone (3x DPI). Если оставить пустым, то будет использоваться `ProjectSettings.application/config/icon`. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-92fae79e2df56e"></a>

### `icons/spotlight_120x120_dark`

Тип `String`

Файл значка Spotlight на iPad и iPhone (3x DPI), темная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-a613d64b1515bb"></a>

### `icons/spotlight_120x120_tinted`

Тип `String`

Файл значка Spotlight на iPad и iPhone (3x DPI), тонированная версия. См. [Значки приложений](https://developer.apple.com/design/human-interface-guidelines/foundations/app-icons).

<a id="entry-0274af1570c4b7"></a>

### `modules/camera`

Тип `bool`

Если `true`, модуль [CameraServer](type-CameraServer.md) добавляется в экспортированный проект.

<a id="entry-a853ee28309400"></a>

### `privacy/active_keyboard_access_reasons`

Тип `int`

Причины, по которым ваше приложение использует API активной клавиатуры. См. [Описание использования API требуемой причины](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_use_of_required_reason_api).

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

<a id="entry-46670f7f8b5cbf"></a>

### `privacy/disk_space_access_reasons`

Тип `int`

Причины, по которым ваше приложение использует API свободного дискового пространства. См. [Описание использования API требуемой причины](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_use_of_required_reason_api).

<a id="entry-f5b616407a7d14"></a>

### `privacy/file_timestamp_access_reasons`

Тип `int`

Причины, по которым ваше приложение использует API временной метки/метаданных файла. См. [Описание использования API требуемой причины](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_use_of_required_reason_api).

<a id="entry-04f9de573990d1"></a>

### `privacy/microphone_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к микрофону устройства (на английском языке).

<a id="entry-3b1b794d9094f4"></a>

### `privacy/microphone_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к микрофону устройства (локализовано).

<a id="entry-3fb7705ec71b8d"></a>

### `privacy/photolibrary_usage_description`

Тип `String`

Сообщение, отображаемое при запросе доступа к библиотеке фотографий пользователя (на английском языке).

<a id="entry-6149e54770b9fc"></a>

### `privacy/photolibrary_usage_description_localized`

Тип `Dictionary`

Сообщение, отображаемое при запросе доступа к библиотеке фотографий пользователя (локализовано).

<a id="entry-d617c8f4b0e1f0"></a>

### `privacy/system_boot_time_access_reasons`

Тип `int`

Причины, по которым ваше приложение использует API системного времени загрузки/абсолютного времени. См. [Описание использования API требуемой причины](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_use_of_required_reason_api).

<a id="entry-0f2de45b8721e0"></a>

### `privacy/tracking_domains`

Тип `PackedStringArray`

Список интернет-доменов, к которым подключается ваше приложение, которые занимаются отслеживанием. См. [Файлы манифеста конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files).

<a id="entry-1f973bfd07f210"></a>

### `privacy/tracking_enabled`

Тип `bool`

Указывает, использует ли ваше приложение данные для отслеживания. См. [Файлы манифеста конфиденциальности](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files).

<a id="entry-fc6ee94ace2514"></a>

### `privacy/user_defaults_access_reasons`

Тип `int`

Причины, по которым ваше приложение использует API по умолчанию пользователя. См. [Описание использования API требуемой причины](https://developer.apple.com/documentation/bundleresources/privacy_manifest_files/describing_use_of_required_reason_api).

<a id="entry-0e82a621e45b5f"></a>

### `shader_baker/enabled`

Тип `bool`

Если `true`, шейдеры будут скомпилированы и встроены в приложение. Эта опция поддерживается только при использовании рендереров Forward+ или Mobile.
**Примечание:** При экспорте в качестве выделенного сервера запекатель шейдеров всегда отключен, поскольку рендеринг не выполняется.

<a id="entry-5394598a91dbe5"></a>

### `storyboard/custom_bg_color`

Тип `Color`

Пользовательский цвет фона экрана запуска раскадровки.

<a id="entry-24e3f00f253374"></a>

### `storyboard/custom_image@2x`

Тип `String`

Файл изображения экрана запуска приложения (2x DPI). Если оставить пустым, то будет использован `ProjectSettings.application/boot_splash/image`.

<a id="entry-96a6375e39ea3f"></a>

### `storyboard/custom_image@3x`

Тип `String`

Файл изображения экрана запуска приложения (3x DPI). Если оставить пустым, то будет использован `ProjectSettings.application/boot_splash/image`.

<a id="entry-528be58a726df6"></a>

### `storyboard/image_scale_mode`

Тип `int`

Запустить режим масштабирования изображения на экране.

<a id="entry-621b32bc363348"></a>

### `storyboard/use_custom_bg_color`

Тип `bool`

Если `true`, `storyboard/custom_bg_color` используется в качестве цвета фона экрана запуска, в противном случае используется настройка проекта `application/boot_splash/bg_color`.

<a id="entry-9b29c0bf78960c"></a>

### `user_data/accessible_from_files_app`

Тип `bool`

Если `true`, папка приложения «Документы» может быть доступна через приложение «Файлы». См. [LSSupportsOpeningDocumentsInPlace](https://developer.apple.com/documentation/bundleresources/information_property_list/lssupportsopeningdocumentsinplace).

<a id="entry-8e3b6134b14e80"></a>

### `user_data/accessible_from_itunes_sharing`

Тип `bool`

Если `true`, папка приложения «Документы» может быть доступна через общий доступ к файлам iTunes. См. [UIFileSharingEnabled](https://developer.apple.com/documentation/bundleresources/information_property_list/uifilesharingenabled).

## Реализация в исходниках

- [platform/ios/export/export_plugin.cpp](../source/platform/8e7537a6612e8d.html)
- [platform/ios/export/export_plugin.h](../source/platform/3d65243a5b51e7.html)
