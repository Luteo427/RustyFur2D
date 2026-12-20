# EditorExportPlatformAndroid

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [EditorExportPlatform](type-EditorExportPlatform.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/platform/android/doc_classes/EditorExportPlatformAndroid.xml)

Экспортер для ОС Android.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Exporting for Android](../manual/tutorials/export/exporting_for_android.html)
- [Gradle builds for Android](../manual/tutorials/export/android_gradle_build.html)
- [Android plugins documentation index](../manual/tutorials/platform/index.html)

## Свойства

<a id="entry-0689ba7571e71b"></a>

### `architectures/arm64-v8a`

Тип `bool`

Если `true`, двоичные файлы `arm64` включаются в экспортируемый проект.

<a id="entry-a65c45f2ee1cfa"></a>

### `architectures/armeabi-v7a`

Тип `bool`

Если `true`, двоичные файлы `arm32` включаются в экспортируемый проект.

<a id="entry-023e6d2d62c892"></a>

### `architectures/x86`

Тип `bool`

Если `true`, двоичные файлы `x86_32` включаются в экспортируемый проект.

<a id="entry-e4d2123fc4df76"></a>

### `architectures/x86_64`

Тип `bool`

Если `true`, двоичные файлы `x86_64` включаются в экспортируемый проект.

<a id="entry-bb108fe5f20efe"></a>

### `command_line/extra_args`

Тип `String`

Список дополнительных аргументов командной строки, разделенных пробелом, которые экспортированный проект получит при запуске.

<a id="entry-1fe4e48b158a58"></a>

### `custom_template/debug`

Тип `String`

Путь к файлу APK для использования в качестве пользовательского шаблона экспорта для экспорта отладки. Если оставить пустым, будет использоваться шаблон по умолчанию.
**Примечание:** Используется только если `EditorExportPlatformAndroid.gradle_build/use_gradle_build` отключен.

<a id="entry-87bd24991d8bff"></a>

### `custom_template/release`

Тип `String`

Путь к файлу APK для использования в качестве пользовательского шаблона экспорта для экспорта релиза. Если оставить пустым, будет использоваться шаблон по умолчанию.
**Примечание:** Используется только если `EditorExportPlatformAndroid.gradle_build/use_gradle_build` отключен.

<a id="entry-46ff4884104128"></a>

### `gesture/swipe_to_dismiss`

Тип `bool`

Если `true`, [Проведите пальцем, чтобы закрыть](https://developer.android.com/design/ui/wear/guides/components/swipe-to-dismiss) будет включено.
Эта функция предназначена для умных часов и, как правило, игнорируется на стандартных устройствах Android. Однако некоторые устройства могут не игнорировать ее. Поэтому рекомендуется отключать эту функцию для стандартных приложений Android, чтобы избежать непредвиденного поведения.
**Примечание:** По умолчанию это `false`. Чтобы включить это поведение, требуется `EditorExportPlatformAndroid.gradle_build/use_gradle_build`.

<a id="entry-7fe5eba94d19dc"></a>

### `gradle_build/android_source_template`

Тип `String`

Путь к ZIP-файлу, содержащему исходный код для шаблона экспорта, используемого в сборке Gradle. Если оставить пустым, будет использоваться шаблон по умолчанию.

<a id="entry-06765fddbb7a7b"></a>

### `gradle_build/compress_native_libraries`

Тип `bool`

Если `true`, нативные библиотеки сжимаются при сборке Gradle.
**Примечание:** Хотя включение сжатия может уменьшить размер исполняемого файла, оно может привести к более медленному запуску приложения, поскольку нативные библиотеки необходимо извлечь перед использованием, а не загружать напрямую.
Если вы распространяете приложение через Play Маркет, обычно рекомендуется оставить этот параметр `false`, см. [официальную документацию](https://developer.android.com/build/releases/past-releases/agp-3-6-0-release-notes#extractNativeLibs).

<a id="entry-79675699456853"></a>

### `gradle_build/custom_theme_attributes`

Тип `Dictionary`

Словарь пользовательских атрибутов темы для включения в экспортируемый проект Android. Каждая запись определяет имя атрибута темы и его значение и будет добавлена в **GodotAppMainTheme**.
Например, ключ `android:windowSwipeToDismiss` со значением `false` разрешается в `<item name="android:windowSwipeToDismiss">false</item>`.
**Примечание:** Чтобы добавить пользовательский атрибут в **GodotAppSplashTheme**, добавьте к имени атрибута префикс `[splash]`.
**Примечание:** Зарезервированные атрибуты, настроенные с помощью других параметров экспорта или настроек проекта, не могут быть переопределены с помощью `custom_theme_attributes` и пропускаются во время экспорта.

<a id="entry-5749f05f834f7a"></a>

### `gradle_build/export_format`

Тип `int`

Формат экспорта приложения (*.apk или *.aab).

<a id="entry-0c0267d83e628b"></a>

### `gradle_build/gradle_build_directory`

Тип `String`

Путь к каталогу сборки Gradle. Если оставить пустым, то будет использоваться `res://android`.

<a id="entry-427d88772cf80b"></a>

### `gradle_build/min_sdk`

Тип `String`

Минимальный уровень API Android, необходимый для запуска приложения (используется во время сборки Gradle). См. [android:minSdkVersion](https://developer.android.com/guide/topics/manifest/uses-sdk-element#uses).

<a id="entry-b66f59be36bbb6"></a>

### `gradle_build/target_sdk`

Тип `String`

Уровень API Android, на котором приложение предназначено для работы (используется во время сборки Gradle). См. [android:targetSdkVersion](https://developer.android.com/guide/topics/manifest/uses-sdk-element#uses).

<a id="entry-e8d8d9756b371e"></a>

### `gradle_build/use_gradle_build`

Тип `bool`

Если `true`, то вместо предварительно собранного APK используется сборка Gradle.

<a id="entry-f7486cef1bb12a"></a>

### `graphics/opengl_debug`

Тип `bool`

Если `true`, будет создан контекст отладки OpenGL ES (дополнительная проверка во время выполнения, валидация и протоколирование).

<a id="entry-55359e321e85af"></a>

### `keystore/debug`

Тип `String`

Путь к файлу хранилища ключей отладки.
Можно переопределить с помощью переменной среды `GODOT_ANDROID_KEYSTORE_DEBUG_PATH`.
Откат к `EditorSettings.export/android/debug_keystore`, если пусто.

<a id="entry-c0f670e352c06e"></a>

### `keystore/debug_password`

Тип `String`

Пароль для файла хранилища ключей отладки.
Можно переопределить с помощью переменной среды `GODOT_ANDROID_KEYSTORE_DEBUG_PASSWORD`.
Откат к `EditorSettings.export/android/debug_keystore_pass`, если и он, и `keystore/debug` пусты.

<a id="entry-af71ab048c87e1"></a>

### `keystore/debug_user`

Тип `String`

Имя пользователя для файла хранилища ключей отладки.
Можно переопределить с помощью переменной среды `GODOT_ANDROID_KEYSTORE_DEBUG_USER`.
Откат к `EditorSettings.export/android/debug_keystore_user`, если и он, и `keystore/debug` пусты.

<a id="entry-2d624b4f6dfd44"></a>

### `keystore/release`

Тип `String`

Путь к файлу хранилища ключей релиза.
Можно переопределить с помощью переменной среды `GODOT_ANDROID_KEYSTORE_RELEASE_PATH`.

<a id="entry-5cdab0f1f4ba5a"></a>

### `keystore/release_password`

Тип `String`

Пароль для файла хранилища ключей релиза.
Можно переопределить с помощью переменной среды `GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD`.

<a id="entry-489a4459f8376f"></a>

### `keystore/release_user`

Тип `String`

Имя пользователя для файла хранилища ключей выпуска.
Можно переопределить с помощью переменной среды `GODOT_ANDROID_KEYSTORE_RELEASE_USER`.

<a id="entry-04897298976c3f"></a>

### `launcher_icons/adaptive_background_432x432`

Тип `String`

Фоновый слой файла адаптивной иконки приложения. См. [Разработка адаптивных иконок](https://developer.android.com/develop/ui/views/launch/icon_design_adaptive#design-adaptive-icons).

<a id="entry-c5d0b36a9a7bce"></a>

### `launcher_icons/adaptive_foreground_432x432`

Тип `String`

Фоновый слой файла адаптивной иконки приложения. См. [Разработка адаптивных иконок](https://developer.android.com/develop/ui/views/launch/icon_design_adaptive#design-adaptive-icons).

<a id="entry-11dd12c46d7b54"></a>

### `launcher_icons/adaptive_monochrome_432x432`

Тип `String`

Монохромный слой файла адаптивной иконки приложения. Смотрите [Разработка адаптивных иконок](https://developer.android.com/develop/ui/views/launch/icon_design_adaptive#design-adaptive-icons).

<a id="entry-2582318ffa1f38"></a>

### `launcher_icons/main_192x192`

Тип `String`

Файл значка приложения. Если оставить пустым, то будет использован `ProjectSettings.application/config/icon`.

<a id="entry-10aed8b8059417"></a>

### `package/app_category`

Тип `int`

Категория приложения для Google Play Store. Определяйте это только в том случае, если ваше приложение хорошо подходит под одну из категорий. См. [android:appCategory](https://developer.android.com/guide/topics/manifest/application-element#appCategory).

<a id="entry-c419db57b13517"></a>

### `package/exclude_from_recents`

Тип `bool`

Если `true`, задача, инициированная основной активностью, будет исключена из списка недавно использованных приложений. См. [android:excludeFromRecents](https://developer.android.com/guide/topics/manifest/activity-element#exclude).

<a id="entry-eb9c451a98adde"></a>

### `package/name`

Тип `String`

Название приложения.

<a id="entry-26480cef1779c9"></a>

### `package/retain_data_on_uninstall`

Тип `bool`

Если `true`, когда пользователь удаляет приложение, будет показано приглашение сохранить данные приложения. См. [android:hasFragileUserData](https://developer.android.com/guide/topics/manifest/application-element#fragileuserdata).

<a id="entry-2107b48def6a32"></a>

### `package/show_as_launcher_app`

Тип `bool`

Если `true`, пользователь сможет установить это приложение в качестве системного средства запуска в настройках Android.

<a id="entry-61f49099fc4535"></a>

### `package/show_in_android_tv`

Тип `bool`

Если `true`, это приложение будет отображаться в пользовательском интерфейсе лаунчера Android TV.

<a id="entry-13a4681e0dff5b"></a>

### `package/show_in_app_library`

Тип `bool`

Если `true`, это приложение будет отображаться в библиотеке приложений устройства.
**Примечание:** По умолчанию это `true`.

<a id="entry-e64d69871cd89e"></a>

### `package/signed`

Тип `bool`

Если `true`, подпись пакета включена.

<a id="entry-8c9c0a61a86310"></a>

### `package/unique_name`

Тип `String`

Уникальный идентификатор приложения в формате обратного DNS. Обратный формат DNS должен предпочтительно соответствовать доменному имени, которым вы управляете, но это не является строго обязательным. Например, если вы являетесь владельцем `example.com`, уникальное имя вашего пакета должно предпочтительно иметь вид `com.example.mygame`. Этот идентификатор может содержать только строчные буквенно-цифровые символы (`a-z` и `0-9`), подчеркивания (`_`) и точки (`.`). Каждый компонент обратного формата DNS должен начинаться с буквы: например, `com.example.8game` недопустимо.
Если в значении присутствует `$genname`, оно будет заменено именем проекта, преобразованным в нижний регистр. Если в имени проекта есть недопустимые символы, они будут удалены. Если все символы в имени проекта удалены, `$genname` заменяется на `noname`.
**Примечание:** Изменение имени пакета приведет к тому, что пакет будет считаться новым пакетом со своей собственной установкой и путями к данным. Новый пакет не будет использоваться для обновления существующих установок.
**Примечание:** При публикации в Google Play имя пакета должно быть *глобально* уникальным. Это означает, что никакие другие приложения, опубликованные в Google Play, не должны использовать то же имя пакета, что и ваше. В противном случае вы не сможете опубликовать свое приложение в Google Play.

<a id="entry-57919f9126611c"></a>

### `permissions/access_checkin_properties`

Тип `bool`

Позволяет читать/писать доступ к таблице "properties" в базе данных регистрации. См. [ACCESS_CHECKIN_PROPERTIES](https://developer.android.com/reference/android/Manifest.permission#ACCESS_CHECKIN_PROPERTIES).

<a id="entry-556dcc37954182"></a>

### `permissions/access_coarse_location`

Тип `bool`

Позволяет получить доступ к приблизительной информации о местоположении. См. [ACCESS_COARSE_LOCATION](https://developer.android.com/reference/android/Manifest.permission#ACCESS_COARSE_LOCATION).

<a id="entry-6c0b843c347336"></a>

### `permissions/access_fine_location`

Тип `bool`

Позволяет получить доступ к точной информации о местоположении. См. [ACCESS_FINE_LOCATION](https://developer.android.com/reference/android/Manifest.permission#ACCESS_FINE_LOCATION).

<a id="entry-8aee6b408bf91d"></a>

### `permissions/access_location_extra_commands`

Тип `bool`

Позволяет получить доступ к дополнительным командам поставщика местоположения. См. [ACCESS_LOCATION_EXTRA_COMMANDS](https://developer.android.com/reference/android/Manifest.permission#ACCESS_LOCATION_EXTRA_COMMANDS).

<a id="entry-377a9e25fb864e"></a>

### `permissions/access_media_location`

Тип `bool`

Позволяет приложению получать доступ к любым географическим местоположениям, сохраненным в общей коллекции пользователя. См. [ACCESS_MEDIA_LOCATION](https://developer.android.com/reference/android/Manifest.permission#ACCESS_MEDIA_LOCATION).

<a id="entry-7e44a3db122b3f"></a>

### `permissions/access_mock_location`

Тип `bool`

Позволяет приложению создавать фиктивные поставщики местоположения для тестирования.

<a id="entry-fc51b3e8c45dcc"></a>

### `permissions/access_network_state`

Тип `bool`

Позволяет получить доступ к информации о сетях. См. [ACCESS_NETWORK_STATE](https://developer.android.com/reference/android/Manifest.permission#ACCESS_NETWORK_STATE).

<a id="entry-e9a88e33605b6f"></a>

### `permissions/access_surface_flinger`

Тип `bool`

Позволяет приложению использовать низкоуровневые функции SurfaceFlinger.

<a id="entry-19d1043efab8a1"></a>

### `permissions/access_wifi_state`

Тип `bool`

Позволяет получить доступ к информации о сетях Wi-Fi. См. [ACCESS_WIFI_STATE](https://developer.android.com/reference/android/Manifest.permission#ACCESS_WIFI_STATE).

<a id="entry-0043e53858e71f"></a>

### `permissions/account_manager`

Тип `bool`

Позволяет приложениям вызывать AccountAuthenticators. См. [ACCOUNT_MANAGER](https://developer.android.com/reference/android/Manifest.permission#ACCOUNT_MANAGER).

<a id="entry-38d613a221c855"></a>

### `permissions/add_voicemail`

Тип `bool`

Позволяет приложению добавлять голосовые сообщения в систему. См. [ADD_VOICEMAIL](https://developer.android.com/reference/android/Manifest.permission#ADD_VOICEMAIL).

<a id="entry-389f60bd3f52e7"></a>

### `permissions/authenticate_accounts`

Тип `bool`

Позволяет приложению выступать в качестве AccountAuthenticator для AccountManager.

<a id="entry-dd1a8ba0f6af06"></a>

### `permissions/battery_stats`

Тип `bool`

Позволяет приложению собирать статистику батареи. См. [BATTERY_STATS](https://developer.android.com/reference/android/Manifest.permission#BATTERY_STATS).

<a id="entry-6f52f6a30930b9"></a>

### `permissions/bind_accessibility_service`

Тип `bool`

Должно быть обязательным для AccessibilityService, чтобы гарантировать, что только система может к нему привязаться. См. [BIND_ACCESSIBILITY_SERVICE](https://developer.android.com/reference/android/Manifest.permission#BIND_ACCESSIBILITY_SERVICE).

<a id="entry-c8fc06a43741b6"></a>

### `permissions/bind_appwidget`

Тип `bool`

Позволяет приложению сообщать службе AppWidget, какое приложение может получить доступ к данным AppWidget. См. [BIND_APPWIDGET](https://developer.android.com/reference/android/Manifest.permission#BIND_APPWIDGET).

<a id="entry-3ad58e0427fd13"></a>

### `permissions/bind_device_admin`

Тип `bool`

Должен быть затребован приемником администрирования устройства, чтобы гарантировать, что только система может взаимодействовать с ним. См. [BIND_DEVICE_ADMIN](https://developer.android.com/reference/android/Manifest.permission#BIND_DEVICE_ADMIN).

<a id="entry-e22effd19c3f28"></a>

### `permissions/bind_input_method`

Тип `bool`

Должен быть необходим InputMethodService, чтобы гарантировать, что только система может к нему привязаться. См. [BIND_INPUT_METHOD](https://developer.android.com/reference/android/Manifest.permission#BIND_INPUT_METHOD).

<a id="entry-24f4e1ec7e2e52"></a>

### `permissions/bind_nfc_service`

Тип `bool`

Должен быть необходим HostApduService или OffHostApduService, чтобы гарантировать, что только система может к нему привязаться. См. [BIND_NFC_SERVICE](https://developer.android.com/reference/android/Manifest.permission#BIND_NFC_SERVICE).

<a id="entry-d390a7e835ec11"></a>

### `permissions/bind_notification_listener_service`

Тип `bool`

Должен быть необходим NotificationListenerService, чтобы гарантировать, что только система может привязываться к нему. См. [BIND_NOTIFICATION_LISTENER_SERVICE](https://developer.android.com/reference/android/Manifest.permission#BIND_NOTIFICATION_LISTENER_SERVICE).

<a id="entry-ff842fe842dad2"></a>

### `permissions/bind_print_service`

Тип `bool`

Должно быть обязательным для PrintService, чтобы гарантировать, что только система может к нему привязаться. См. [BIND_PRINT_SERVICE](https://developer.android.com/reference/android/Manifest.permission#BIND_PRINT_SERVICE).

<a id="entry-f31870a831d827"></a>

### `permissions/bind_remoteviews`

Тип `bool`

Должен быть необходим RemoteViewsService, чтобы гарантировать, что только система может к нему привязаться. См. [BIND_REMOTEVIEWS](https://developer.android.com/reference/android/Manifest.permission#BIND_REMOTEVIEWS).

<a id="entry-4658614394f6a5"></a>

### `permissions/bind_text_service`

Тип `bool`

Должно быть обязательным для TextService (например, SpellCheckerService), чтобы гарантировать, что только система может привязываться к нему. См. [BIND_TEXT_SERVICE](https://developer.android.com/reference/android/Manifest.permission#BIND_TEXT_SERVICE).

<a id="entry-534b8572dd497d"></a>

### `permissions/bind_vpn_service`

Тип `bool`

Должен быть необходим VpnService, чтобы гарантировать, что только система может к нему подключиться. См. [BIND_VPN_SERVICE](https://developer.android.com/reference/android/Manifest.permission#BIND_VPN_SERVICE).

<a id="entry-609cd4d1ed3b6f"></a>

### `permissions/bind_wallpaper`

Тип `bool`

Должно быть обязательным для WallpaperService, чтобы гарантировать, что только система может привязываться к нему. См. [BIND_WALLPAPER](https://developer.android.com/reference/android/Manifest.permission#BIND_WALLPAPER).

<a id="entry-19051a0e991114"></a>

### `permissions/bluetooth`

Тип `bool`

Позволяет приложениям подключаться к сопряженным устройствам Bluetooth. См. [BLUETOOTH](https://developer.android.com/reference/android/Manifest.permission#BLUETOOTH).

<a id="entry-5ff1f56bb6fa6e"></a>

### `permissions/bluetooth_admin`

Тип `bool`

Позволяет приложениям обнаруживать и подключать устройства Bluetooth. См. [BLUETOOTH_ADMIN](https://developer.android.com/reference/android/Manifest.permission#BLUETOOTH_ADMIN).

<a id="entry-3a6982b2bd66f5"></a>

### `permissions/bluetooth_privileged`

Тип `bool`

Позволяет приложениям подключать устройства Bluetooth без взаимодействия с пользователем, а также разрешать или запрещать доступ к телефонной книге или сообщениям. См. [BLUETOOTH_PRIVILEGED](https://developer.android.com/reference/android/Manifest.permission#BLUETOOTH_PRIVILEGED).

<a id="entry-69f63545d4a30f"></a>

### `permissions/brick`

Тип `bool`

Необходимо иметь возможность отключить устройство (очень опасно!).

<a id="entry-bbdd5c5e3fe26e"></a>

### `permissions/broadcast_package_removed`

Тип `bool`

Позволяет приложению передавать уведомление об удалении пакета приложения. См. [BROADCAST_PACKAGE_REMOVED](https://developer.android.com/reference/android/Manifest.permission#BROADCAST_PACKAGE_REMOVED).

<a id="entry-7d8496b4cc5039"></a>

### `permissions/broadcast_sms`

Тип `bool`

Позволяет приложению транслировать уведомление о получении SMS. См. [BROADCAST_SMS](https://developer.android.com/reference/android/Manifest.permission#BROADCAST_SMS).

<a id="entry-5c4adbf5bbbc10"></a>

### `permissions/broadcast_sticky`

Тип `bool`

Позволяет приложению транслировать липкие намерения. См. [BROADCAST_STICKY](https://developer.android.com/reference/android/Manifest.permission#BROADCAST_STICKY).

<a id="entry-4c16973614e44c"></a>

### `permissions/broadcast_wap_push`

Тип `bool`

Позволяет приложению транслировать уведомление о получении WAP PUSH. См. [BROADCAST_WAP_PUSH](https://developer.android.com/reference/android/Manifest.permission#BROADCAST_WAP_PUSH).

<a id="entry-9c1a87a0180f59"></a>

### `permissions/call_phone`

Тип `bool`

Позволяет приложению инициировать телефонный звонок без использования пользовательского интерфейса Dialer. См. [CALL_PHONE](https://developer.android.com/reference/android/Manifest.permission#CALL_PHONE).

<a id="entry-baec6deeb93ba7"></a>

### `permissions/call_privileged`

Тип `bool`

Позволяет приложению звонить на любой номер телефона, включая номера экстренных служб, без использования пользовательского интерфейса Dialer. См. [CALL_PRIVILEGED](https://developer.android.com/reference/android/Manifest.permission#CALL_PRIVILEGED).

<a id="entry-8e62a69d3e9787"></a>

### `permissions/camera`

Тип `bool`

Требуется для доступа к устройству камеры. См. [CAMERA](https://developer.android.com/reference/android/Manifest.permission#CAMERA).

<a id="entry-d01e2029b71f5f"></a>

### `permissions/capture_audio_output`

Тип `bool`

Позволяет приложению захватывать аудиовыход. См. [CAPTURE_AUDIO_OUTPUT](https://developer.android.com/reference/android/Manifest.permission#CAPTURE_AUDIO_OUTPUT).

<a id="entry-1c644ab2c025c4"></a>

### `permissions/capture_secure_video_output`

Тип `bool`

Позволяет приложению захватывать защищенный видеовыход.

<a id="entry-e787c0459136c3"></a>

### `permissions/capture_video_output`

Тип `bool`

Позволяет приложению захватывать видеовыход.

<a id="entry-0ddfe38b9d9b64"></a>

### `permissions/change_component_enabled_state`

Тип `bool`

Позволяет приложению изменять, включен ли компонент приложения (кроме его собственного) или нет. См. [CHANGE_COMPONENT_ENABLED_STATE](https://developer.android.com/reference/android/Manifest.permission#CHANGE_COMPONENT_ENABLED_STATE).

<a id="entry-ca08a5a3173d14"></a>

### `permissions/change_configuration`

Тип `bool`

Позволяет приложению изменять текущую конфигурацию, например, локаль. См. [CHANGE_CONFIGURATION](https://developer.android.com/reference/android/Manifest.permission#CHANGE_CONFIGURATION).

<a id="entry-0f89a111040498"></a>

### `permissions/change_network_state`

Тип `bool`

Позволяет приложениям изменять состояние сетевого подключения. См. [CHANGE_NETWORK_STATE](https://developer.android.com/reference/android/Manifest.permission#CHANGE_NETWORK_STATE).

<a id="entry-dfd34494d85010"></a>

### `permissions/change_wifi_multicast_state`

Тип `bool`

Позволяет приложениям входить в режим Wi-Fi Multicast. См. [CHANGE_WIFI_MULTICAST_STATE](https://developer.android.com/reference/android/Manifest.permission#CHANGE_WIFI_MULTICAST_STATE).

<a id="entry-21c4ce43273a08"></a>

### `permissions/change_wifi_state`

Тип `bool`

Позволяет приложениям изменять состояние подключения Wi-Fi. См. [CHANGE_WIFI_STATE](https://developer.android.com/reference/android/Manifest.permission#CHANGE_WIFI_STATE).

<a id="entry-347840d548b62d"></a>

### `permissions/clear_app_cache`

Тип `bool`

Позволяет приложению очищать кэши всех установленных приложений на устройстве. См. [CLEAR_APP_CACHE](https://developer.android.com/reference/android/Manifest.permission#CLEAR_APP_CACHE).

<a id="entry-fdeb492e469d1a"></a>

### `permissions/clear_app_user_data`

Тип `bool`

Позволяет приложению очищать данные пользователя.

<a id="entry-abf2264ebedf54"></a>

### `permissions/control_location_updates`

Тип `bool`

Позволяет включать/отключать уведомления об обновлении местоположения от радио. См. [CONTROL_LOCATION_UPDATES](https://developer.android.com/reference/android/Manifest.permission#CONTROL_LOCATION_UPDATES).

<a id="entry-e8bd2b466f9cdd"></a>

### `permissions/custom_permissions`

Тип `PackedStringArray`

Массив пользовательских строк разрешений.

<a id="entry-ca78e3ea6f78f3"></a>

### `permissions/delete_cache_files`

Тип `bool`

Запрашивает включение разрешения Android DELETE_CACHE_FILES в манифест экспортируемого приложения. Поле относится к настройкам экспорта.

**deprecated** 

<a id="entry-52cd31bdaa53a5"></a>

### `permissions/delete_packages`

Тип `bool`

Позволяет приложению удалять пакеты. См. [DELETE_PACKAGES](https://developer.android.com/reference/android/Manifest.permission#DELETE_PACKAGES).

<a id="entry-da4c040cbdce41"></a>

### `permissions/device_power`

Тип `bool`

Обеспечивает низкоуровневый доступ к управлению питанием.

<a id="entry-d39e15e0afbb74"></a>

### `permissions/diagnostic`

Тип `bool`

Позволяет приложениям выполнять RW к диагностическим ресурсам. См. [DIAGNOSTIC](https://developer.android.com/reference/android/Manifest.permission#DIAGNOSTIC).

<a id="entry-1532dbb5749b6c"></a>

### `permissions/disable_keyguard`

Тип `bool`

Позволяет приложениям отключать блокировку клавиатуры, если она небезопасна. См. [DISABLE_KEYGUARD](https://developer.android.com/reference/android/Manifest.permission#DISABLE_KEYGUARD).

<a id="entry-e385915d54f4ca"></a>

### `permissions/dump`

Тип `bool`

Позволяет приложению извлекать информацию о дампе состояния из системных служб. См. [DUMP](https://developer.android.com/reference/android/Manifest.permission#DUMP).

<a id="entry-1f4367dd4fe02c"></a>

### `permissions/expand_status_bar`

Тип `bool`

Позволяет приложению разворачивать или сворачивать строку состояния. См. [EXPAND_STATUS_BAR](https://developer.android.com/reference/android/Manifest.permission#EXPAND_STATUS_BAR).

<a id="entry-4cdf5a53b2ffb8"></a>

### `permissions/factory_test`

Тип `bool`

Запустить как тестовое приложение производителя, запущенное как пользователь root. См. [FACTORY_TEST](https://developer.android.com/reference/android/Manifest.permission#FACTORY_TEST).

<a id="entry-d8972b4323f292"></a>

### `permissions/flashlight`

Тип `bool`

Обеспечивает доступ к фонарику.

<a id="entry-0c0fa65172d37d"></a>

### `permissions/force_back`

Тип `bool`

Позволяет приложению принудительно выполнить операцию BACK для любого основного действия.

<a id="entry-daf4bda2a31235"></a>

### `permissions/get_accounts`

Тип `bool`

Разрешает доступ к списку аккаунтов в Accounts Service. См. [GET_ACCOUNTS](https://developer.android.com/reference/android/Manifest.permission#GET_ACCOUNTS).

<a id="entry-22da5f578f32c7"></a>

### `permissions/get_package_size`

Тип `bool`

Позволяет приложению узнать, какое пространство использует любой пакет. См. [GET_PACKAGE_SIZE](https://developer.android.com/reference/android/Manifest.permission#GET_PACKAGE_SIZE).

<a id="entry-a070c94bb1e056"></a>

### `permissions/get_tasks`

Тип `bool`

Запрашивает включение разрешения Android GET_TASKS в манифест экспортируемого приложения. Поле относится к настройкам экспорта.

**deprecated** Устарело в API уровня 21.

<a id="entry-c9c608f6fbc617"></a>

### `permissions/get_top_activity_info`

Тип `bool`

Позволяет приложению извлекать конфиденциальную информацию о текущей наиболее активной активности.

<a id="entry-8f2be36e4e37e1"></a>

### `permissions/global_search`

Тип `bool`

Используется поставщиками контента, чтобы разрешить глобальной поисковой системе доступ к их данным. См. [GLOBAL_SEARCH](https://developer.android.com/reference/android/Manifest.permission#GLOBAL_SEARCH).

<a id="entry-6a0b7e19572e8f"></a>

### `permissions/hardware_test`

Тип `bool`

Обеспечивает доступ к периферийным устройствам.

<a id="entry-70b4100f6d6b8e"></a>

### `permissions/inject_events`

Тип `bool`

Позволяет приложению вставлять пользовательские события (клавиши, касания, трекбол) в поток событий и доставлять их в ЛЮБОЕ окно.

<a id="entry-67d3acc10bde52"></a>

### `permissions/install_location_provider`

Тип `bool`

Позволяет приложению устанавливать поставщика местоположения в Location Manager. См. [INSTALL_LOCATION_PROVIDER](https://developer.android.com/reference/android/Manifest.permission#INSTALL_LOCATION_PROVIDER).

<a id="entry-f79cb9a1350f31"></a>

### `permissions/install_packages`

Тип `bool`

Позволяет приложению устанавливать пакеты. См. [INSTALL_PACKAGES](https://developer.android.com/reference/android/Manifest.permission#INSTALL_PACKAGES).

<a id="entry-8806eabc51486e"></a>

### `permissions/install_shortcut`

Тип `bool`

Позволяет приложению устанавливать ярлык в Launcher. См. [INSTALL_SHORTCUT](https://developer.android.com/reference/android/Manifest.permission#INSTALL_SHORTCUT).

<a id="entry-738242326b4672"></a>

### `permissions/internal_system_window`

Тип `bool`

Позволяет приложению открывать окна, предназначенные для использования частями пользовательского интерфейса системы.

<a id="entry-000cba9763bfcd"></a>

### `permissions/internet`

Тип `bool`

Позволяет приложениям открывать сетевые сокеты. См. [INTERNET](https://developer.android.com/reference/android/Manifest.permission#INTERNET).

<a id="entry-7d8bdcc5af53d3"></a>

### `permissions/kill_background_processes`

Тип `bool`

Позволяет приложению вызывать ActivityManager.killBackgroundProcesses(String). См. [KILL_BACKGROUND_PROCESSES](https://developer.android.com/reference/android/Manifest.permission#KILL_BACKGROUND_PROCESSES).

<a id="entry-0af95e3433e979"></a>

### `permissions/location_hardware`

Тип `bool`

Позволяет приложению использовать функции определения местоположения в оборудовании, такие как API геозонирования. См. [LOCATION_HARDWARE](https://developer.android.com/reference/android/Manifest.permission#LOCATION_HARDWARE).

<a id="entry-da19ef10958b00"></a>

### `permissions/manage_accounts`

Тип `bool`

Позволяет приложению управлять списком учетных записей в AccountManager.

<a id="entry-626be69b2bcdc5"></a>

### `permissions/manage_app_tokens`

Тип `bool`

Позволяет приложению управлять (создавать, уничтожать, Z-упорядочивать) токенами приложений в диспетчере окон.

<a id="entry-b100468ac165ca"></a>

### `permissions/manage_documents`

Тип `bool`

Позволяет приложению управлять доступом к документам, обычно как часть средства выбора документов. См. [MANAGE_DOCUMENTS](https://developer.android.com/reference/android/Manifest.permission#MANAGE_DOCUMENTS).

<a id="entry-1c0021a8800d95"></a>

### `permissions/manage_external_storage`

Тип `bool`

Позволяет приложению получить широкий доступ к внешнему хранилищу в хранилище с ограниченной областью действия. См. [MANAGE_EXTERNAL_STORAGE](https://developer.android.com/reference/android/Manifest.permission#MANAGE_EXTERNAL_STORAGE).

<a id="entry-f994ac4146ccd5"></a>

### `permissions/manage_media`

Тип `bool`

Позволяет приложению изменять и удалять медиафайлы на этом устройстве или любом подключенном устройстве хранения без подтверждения пользователя. Для того чтобы это разрешение вступило в силу, приложению должны быть предварительно предоставлены разрешения `READ_EXTERNAL_STORAGE` или `MANAGE_EXTERNAL_STORAGE`. См. [MANAGE_MEDIA](https://developer.android.com/reference/android/Manifest.permission#MANAGE_MEDIA).

<a id="entry-de2ce3f6e8a184"></a>

### `permissions/master_clear`

Тип `bool`

См. [MASTER_CLEAR](https://developer.android.com/reference/android/Manifest.permission#MASTER_CLEAR).

<a id="entry-37a0d6df020d68"></a>

### `permissions/media_content_control`

Тип `bool`

Позволяет приложению знать, какой контент воспроизводится, и управлять его воспроизведением. См. [MEDIA_CONTENT_CONTROL](https://developer.android.com/reference/android/Manifest.permission#MEDIA_CONTENT_CONTROL).

<a id="entry-4123571b934a29"></a>

### `permissions/modify_audio_settings`

Тип `bool`

Позволяет приложению изменять глобальные настройки звука. См. [MODIFY_AUDIO_SETTINGS](https://developer.android.com/reference/android/Manifest.permission#MODIFY_AUDIO_SETTINGS).

<a id="entry-890e8374684d79"></a>

### `permissions/modify_phone_state`

Тип `bool`

Позволяет изменять состояние телефонии — включение питания, mmi и т. д. Не включает совершение вызовов. См. [MODIFY_PHONE_STATE](https://developer.android.com/reference/android/Manifest.permission#MODIFY_PHONE_STATE).

<a id="entry-41fde9c4ba6260"></a>

### `permissions/mount_format_filesystems`

Тип `bool`

Позволяет форматировать файловые системы для съемных носителей. См. [MOUNT_FORMAT_FILESYSTEMS](https://developer.android.com/reference/android/Manifest.permission#MOUNT_FORMAT_FILESYSTEMS).

<a id="entry-10f623f03b1bef"></a>

### `permissions/mount_unmount_filesystems`

Тип `bool`

Позволяет монтировать и демонтировать файловые системы для съемных носителей. См. [MOUNT_UNMOUNT_FILESYSTEMS](https://developer.android.com/reference/android/Manifest.permission#MOUNT_UNMOUNT_FILESYSTEMS).

<a id="entry-8818a26cc35a83"></a>

### `permissions/nfc`

Тип `bool`

Позволяет приложениям выполнять операции ввода-вывода через NFC. См. [NFC](https://developer.android.com/reference/android/Manifest.permission#NFC).

<a id="entry-3ef0d17971672c"></a>

### `permissions/persistent_activity`

Тип `bool`

Позволяет приложению сделать свои действия постоянными.

**deprecated** Устарело в API уровня 15.

<a id="entry-85a2ff53eae12a"></a>

### `permissions/post_notifications`

Тип `bool`

Позволяет приложению публиковать уведомления. Добавлено в API уровня 33. См. [Разрешение на выполнение уведомлений](https://developer.android.com/develop/ui/views/notifications/notification-permission).

<a id="entry-5047e5b7569766"></a>

### `permissions/process_outgoing_calls`

Тип `bool`

Позволяет приложению видеть набираемый номер во время исходящего вызова с возможностью перенаправить вызов на другой номер или вообще отменить вызов. См. [PROCESS_OUTGOING_CALLS](https://developer.android.com/reference/android/Manifest.permission#PROCESS_OUTGOING_CALLS).

**deprecated** Устарело в API уровня 29.

<a id="entry-c6e0d38a565943"></a>

### `permissions/read_calendar`

Тип `bool`

Позволяет приложению читать данные календаря пользователя. См. [READ_CALENDAR](https://developer.android.com/reference/android/Manifest.permission#READ_CALENDAR).

<a id="entry-ef45f9981f4d95"></a>

### `permissions/read_call_log`

Тип `bool`

Позволяет приложению читать журнал вызовов пользователя. См. [READ_CALL_LOG](https://developer.android.com/reference/android/Manifest.permission#READ_CALL_LOG).

<a id="entry-3f2f19392425cb"></a>

### `permissions/read_contacts`

Тип `bool`

Позволяет приложению читать данные контактов пользователя. См. [READ_CONTACTS](https://developer.android.com/reference/android/Manifest.permission#READ_CONTACTS).

<a id="entry-ac16d4083dfdf1"></a>

### `permissions/read_external_storage`

Тип `bool`

Позволяет приложению читать из внешнего хранилища. См. [READ_EXTERNAL_STORAGE](https://developer.android.com/reference/android/Manifest.permission#READ_EXTERNAL_STORAGE).

**deprecated** Устарело в API level 33.

<a id="entry-6a6b72ffa4ee6a"></a>

### `permissions/read_frame_buffer`

Тип `bool`

Позволяет приложению делать снимки экрана и, в более общем плане, получать доступ к данным буфера кадров.

<a id="entry-77fbd4ba21f553"></a>

### `permissions/read_history_bookmarks`

Тип `bool`

Позволяет приложению читать (но не записывать) историю просмотров и закладки пользователя.

<a id="entry-418b3c5ddd857c"></a>

### `permissions/read_input_state`

Тип `bool`

Запрашивает включение разрешения Android READ_INPUT_STATE в манифест экспортируемого приложения. Поле относится к настройкам экспорта.

**deprecated** Устарело в API уровня 16.

<a id="entry-17c7ac8b995225"></a>

### `permissions/read_logs`

Тип `bool`

Позволяет приложению читать файлы системного журнала низкого уровня. См. [READ_LOGS](https://developer.android.com/reference/android/Manifest.permission#READ_LOGS).

<a id="entry-46cf975f040871"></a>

### `permissions/read_media_audio`

Тип `bool`

Позволяет приложению читать аудиофайлы с внешнего хранилища. См. [READ_MEDIA_AUDIO](https://developer.android.com/reference/android/Manifest.permission#READ_MEDIA_AUDIO).

<a id="entry-915e919077bfd0"></a>

### `permissions/read_media_images`

Тип `bool`

Позволяет приложению читать файлы изображений из внешнего хранилища. См. [READ_MEDIA_IMAGES](https://developer.android.com/reference/android/Manifest.permission#READ_MEDIA_IMAGES).

<a id="entry-a13f879f0f3b0a"></a>

### `permissions/read_media_video`

Тип `bool`

Позволяет приложению читать видеофайлы с внешнего хранилища. См. [READ_MEDIA_VIDEO](https://developer.android.com/reference/android/Manifest.permission#READ_MEDIA_VIDEO).

<a id="entry-ed23b8520bfb1c"></a>

### `permissions/read_media_visual_user_selected`

Тип `bool`

Позволяет приложению читать файлы изображений или видео из внешнего хранилища, которые пользователь выбрал с помощью окна выбора фотографий с запросом на разрешение. См. [READ_MEDIA_VISUAL_USER_SELECTED](https://developer.android.com/reference/android/Manifest.permission#READ_MEDIA_VISUAL_USER_SELECTED).

<a id="entry-a5d28366cdcf51"></a>

### `permissions/read_phone_state`

Тип `bool`

Позволяет только читать доступ к состоянию телефона. См. [READ_PHONE_STATE](https://developer.android.com/reference/android/Manifest.permission#READ_PHONE_STATE).

<a id="entry-1e71af70f090f5"></a>

### `permissions/read_profile`

Тип `bool`

Позволяет приложению читать данные личного профиля пользователя.

<a id="entry-77e700c6b64a80"></a>

### `permissions/read_sms`

Тип `bool`

Позволяет приложению читать SMS-сообщения. См. [READ_SMS](https://developer.android.com/reference/android/Manifest.permission#READ_SMS).

<a id="entry-9c1962c66c4d40"></a>

### `permissions/read_social_stream`

Тип `bool`

Позволяет приложению читать из социальной ленты пользователя.

<a id="entry-5ac71586955987"></a>

### `permissions/read_sync_settings`

Тип `bool`

Позволяет приложениям читать настройки синхронизации. См. [READ_SYNC_SETTINGS](https://developer.android.com/reference/android/Manifest.permission#READ_SYNC_SETTINGS).

<a id="entry-7debcb94de89ec"></a>

### `permissions/read_sync_stats`

Тип `bool`

Позволяет приложениям читать статистику синхронизации. См. [READ_SYNC_STATS](https://developer.android.com/reference/android/Manifest.permission#READ_SYNC_STATS).

<a id="entry-1f5e089c49a4be"></a>

### `permissions/read_user_dictionary`

Тип `bool`

Позволяет приложению читать пользовательский словарь.

<a id="entry-57ff47b1f413f0"></a>

### `permissions/reboot`

Тип `bool`

Требуется для возможности перезагрузки устройства. См. [REBOOT](https://developer.android.com/reference/android/Manifest.permission#REBOOT).

<a id="entry-0f3358777f4321"></a>

### `permissions/receive_boot_completed`

Тип `bool`

Позволяет приложению получать Intent.ACTION_BOOT_COMPLETED, который транслируется после завершения загрузки системы. См. [RECEIVE_BOOT_COMPLETED](https://developer.android.com/reference/android/Manifest.permission#RECEIVE_BOOT_COMPLETED).

<a id="entry-906e377543f5ba"></a>

### `permissions/receive_mms`

Тип `bool`

Позволяет приложению отслеживать входящие MMS-сообщения. См. [RECEIVE_MMS](https://developer.android.com/reference/android/Manifest.permission#RECEIVE_MMS).

<a id="entry-76f0d15cecddac"></a>

### `permissions/receive_sms`

Тип `bool`

Позволяет приложению получать SMS-сообщения. См. [RECEIVE_SMS](https://developer.android.com/reference/android/Manifest.permission#RECEIVE_SMS).

<a id="entry-2475a9c584a0ac"></a>

### `permissions/receive_wap_push`

Тип `bool`

Позволяет приложению получать WAP push-сообщения. См. [RECEIVE_WAP_PUSH](https://developer.android.com/reference/android/Manifest.permission#RECEIVE_WAP_PUSH).

<a id="entry-7ba3ddc05254d6"></a>

### `permissions/record_audio`

Тип `bool`

Позволяет приложению записывать звук. См. [RECORD_AUDIO](https://developer.android.com/reference/android/Manifest.permission#RECORD_AUDIO).

<a id="entry-05e31daff3181c"></a>

### `permissions/reorder_tasks`

Тип `bool`

Позволяет приложению изменять Z-порядок задач. См. [REORDER_TASKS](https://developer.android.com/reference/android/Manifest.permission#REORDER_TASKS).

<a id="entry-5e3a38a6a491b7"></a>

### `permissions/restart_packages`

Тип `bool`

Запрашивает включение разрешения Android RESTART_PACKAGES в манифест экспортируемого приложения. Поле относится к настройкам экспорта.

**deprecated** Устарело в API уровня 15.

<a id="entry-fa386345529945"></a>

### `permissions/send_respond_via_message`

Тип `bool`

Позволяет приложению (телефону) отправлять запрос другим приложениям для обработки действия ответа через сообщение во время входящих вызовов. См. [SEND_RESPOND_VIA_MESSAGE](https://developer.android.com/reference/android/Manifest.permission#SEND_RESPOND_VIA_MESSAGE).

<a id="entry-be1b947a0e49a1"></a>

### `permissions/send_sms`

Тип `bool`

Позволяет приложению отправлять SMS-сообщения. См. [SEND_SMS](https://developer.android.com/reference/android/Manifest.permission#SEND_SMS).

<a id="entry-e13e02e0e7f69a"></a>

### `permissions/set_activity_watcher`

Тип `bool`

Позволяет приложению отслеживать и контролировать запуск действий в системе в глобальном масштабе.

<a id="entry-e966ca2892a3e3"></a>

### `permissions/set_alarm`

Тип `bool`

Позволяет приложению транслировать намерение установить будильник для пользователя. См. [SET_ALARM](https://developer.android.com/reference/android/Manifest.permission#SET_ALARM).

<a id="entry-d7fa3616ae8e10"></a>

### `permissions/set_always_finish`

Тип `bool`

Позволяет приложению контролировать, будут ли действия немедленно завершены при переводе в фоновый режим. См. [SET_ALWAYS_FINISH](https://developer.android.com/reference/android/Manifest.permission#SET_ALWAYS_FINISH).

<a id="entry-0e55e7ffdaff96"></a>

### `permissions/set_animation_scale`

Тип `bool`

Позволяет изменять глобальный коэффициент масштабирования анимации. См. [SET_ANIMATION_SCALE](https://developer.android.com/reference/android/Manifest.permission#SET_ANIMATION_SCALE).

<a id="entry-b0b43e847e95f3"></a>

### `permissions/set_debug_app`

Тип `bool`

Настройте приложение для отладки. См. [SET_DEBUG_APP](https://developer.android.com/reference/android/Manifest.permission#SET_DEBUG_APP).

<a id="entry-f46bda6d441ff1"></a>

### `permissions/set_orientation`

Тип `bool`

Обеспечивает низкоуровневый доступ к настройке ориентации (фактически поворота) экрана.

<a id="entry-4994f61d20364e"></a>

### `permissions/set_pointer_speed`

Тип `bool`

Обеспечивает низкоуровневый доступ к настройке скорости указателя.

<a id="entry-c2185f0ad95313"></a>

### `permissions/set_preferred_applications`

Тип `bool`

Запрашивает включение разрешения Android SET_PREFERRED_APPLICATIONS в манифест экспортируемого приложения. Поле относится к настройкам экспорта.

**deprecated** Устарело в API уровня 15.

<a id="entry-2c4bc00483478d"></a>

### `permissions/set_process_limit`

Тип `bool`

Позволяет приложению устанавливать максимальное количество (необязательных) процессов приложения, которые могут быть запущены. См. [SET_PROCESS_LIMIT](https://developer.android.com/reference/android/Manifest.permission#SET_PROCESS_LIMIT).

<a id="entry-9d294aa2591426"></a>

### `permissions/set_time`

Тип `bool`

Позволяет приложениям устанавливать системное время напрямую. См. [SET_TIME](https://developer.android.com/reference/android/Manifest.permission#SET_TIME).

<a id="entry-74d2925e86d692"></a>

### `permissions/set_time_zone`

Тип `bool`

Позволяет приложениям напрямую устанавливать часовой пояс системы. См. [SET_TIME_ZONE](https://developer.android.com/reference/android/Manifest.permission#SET_TIME_ZONE).

<a id="entry-a6988916ba396a"></a>

### `permissions/set_wallpaper`

Тип `bool`

Позволяет приложениям устанавливать обои. См. [SET_WALLPAPER](https://developer.android.com/reference/android/Manifest.permission#SET_WALLPAPER).

<a id="entry-006685bdd849b8"></a>

### `permissions/set_wallpaper_hints`

Тип `bool`

Позволяет приложениям устанавливать подсказки обоев. См. [SET_WALLPAPER_HINTS](https://developer.android.com/reference/android/Manifest.permission#SET_WALLPAPER_HINTS).

<a id="entry-b5b6499a78a1c5"></a>

### `permissions/signal_persistent_processes`

Тип `bool`

Разрешить приложению запрашивать отправку сигнала всем постоянным процессам. См. [SIGNAL_PERSISTENT_PROCESSES](https://developer.android.com/reference/android/Manifest.permission#SIGNAL_PERSISTENT_PROCESSES).

<a id="entry-59f92c37801bb4"></a>

### `permissions/status_bar`

Тип `bool`

Позволяет приложению открывать, закрывать или отключать строку состояния и ее значки. См. [STATUS_BAR](https://developer.android.com/reference/android/Manifest.permission#STATUS_BAR).

<a id="entry-c6c86f6c786caa"></a>

### `permissions/subscribed_feeds_read`

Тип `bool`

Позволяет приложению разрешить доступ к подписанным каналам ContentProvider.

<a id="entry-8d34e666ce06eb"></a>

### `permissions/subscribed_feeds_write`

Тип `bool`

Запрашивает включение разрешения Android SUBSCRIBED_FEEDS_WRITE в манифест экспортируемого приложения. Поле относится к настройкам экспорта.

**deprecated** 

<a id="entry-ced90d589bb96a"></a>

### `permissions/system_alert_window`

Тип `bool`

Позволяет приложению создавать окна с использованием типа WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY, отображаемые поверх всех других приложений. См. [SYSTEM_ALERT_WINDOW](https://developer.android.com/reference/android/Manifest.permission#SYSTEM_ALERT_WINDOW).

<a id="entry-0952cbbbc2d75f"></a>

### `permissions/transmit_ir`

Тип `bool`

Позволяет использовать ИК-передатчик устройства, если он доступен. См. [TRANSMIT_IR](https://developer.android.com/reference/android/Manifest.permission#TRANSMIT_IR).

<a id="entry-732a876c8e731c"></a>

### `permissions/uninstall_shortcut`

Тип `bool`

Запрашивает включение разрешения Android UNINSTALL_SHORTCUT в манифест экспортируемого приложения. Поле относится к настройкам экспорта.

**deprecated** 

<a id="entry-d7715efa8d728b"></a>

### `permissions/update_device_stats`

Тип `bool`

Позволяет приложению обновлять статистику устройства. См. [UPDATE_DEVICE_STATS](https://developer.android.com/reference/android/Manifest.permission#UPDATE_DEVICE_STATS).

<a id="entry-80b7681e7f21bb"></a>

### `permissions/use_credentials`

Тип `bool`

Позволяет приложению запрашивать токены аутентификации у AccountManager.

<a id="entry-9682f3d487cafe"></a>

### `permissions/use_sip`

Тип `bool`

Позволяет приложению использовать службу SIP. См. [USE_SIP](https://developer.android.com/reference/android/Manifest.permission#USE_SIP).

<a id="entry-055f9151831606"></a>

### `permissions/vibrate`

Тип `bool`

Разрешает доступ к вибратору. См. [VIBRATE](https://developer.android.com/reference/android/Manifest.permission#VIBRATE).

<a id="entry-5b4ce8f81d2eaa"></a>

### `permissions/wake_lock`

Тип `bool`

Позволяет использовать PowerManager WakeLocks для предотвращения перехода процессора в спящий режим или затемнения экрана. См. [WAKE_LOCK](https://developer.android.com/reference/android/Manifest.permission#WAKE_LOCK).

<a id="entry-dc1a9969c7a5d4"></a>

### `permissions/write_apn_settings`

Тип `bool`

Позволяет приложениям записывать настройки apn и читать конфиденциальные поля существующих настроек apn, такие как имя пользователя и пароль. См. [WRITE_APN_SETTINGS](https://developer.android.com/reference/android/Manifest.permission#WRITE_APN_SETTINGS).

<a id="entry-a0694570772415"></a>

### `permissions/write_calendar`

Тип `bool`

Позволяет приложению записывать данные календаря пользователя. См. [WRITE_CALENDAR](https://developer.android.com/reference/android/Manifest.permission#WRITE_CALENDAR).

<a id="entry-354f22f376953c"></a>

### `permissions/write_call_log`

Тип `bool`

Позволяет приложению записывать (но не читать) данные журнала вызовов пользователя. См. [WRITE_CALL_LOG](https://developer.android.com/reference/android/Manifest.permission#WRITE_CALL_LOG).

<a id="entry-c99255a355c271"></a>

### `permissions/write_contacts`

Тип `bool`

Позволяет приложению записывать данные контактов пользователя. См. [WRITE_CONTACTS](https://developer.android.com/reference/android/Manifest.permission#WRITE_CONTACTS).

<a id="entry-14f2c8e2a7985f"></a>

### `permissions/write_external_storage`

Тип `bool`

Позволяет приложению записывать данные во внешнее хранилище. См. [WRITE_EXTERNAL_STORAGE](https://developer.android.com/reference/android/Manifest.permission#WRITE_EXTERNAL_STORAGE).

<a id="entry-feb4d7082a0f66"></a>

### `permissions/write_gservices`

Тип `bool`

Позволяет приложению изменять карту сервисов Google. См. [WRITE_GSERVICES](https://developer.android.com/reference/android/Manifest.permission#WRITE_GSERVICES).

<a id="entry-c542359c4528e5"></a>

### `permissions/write_history_bookmarks`

Тип `bool`

Позволяет приложению записывать (но не читать) историю просмотров и закладки пользователя.

<a id="entry-11fec3c18464c3"></a>

### `permissions/write_profile`

Тип `bool`

Позволяет приложению записывать (но не читать) данные личного профиля пользователя.

<a id="entry-c456a49ca77b41"></a>

### `permissions/write_secure_settings`

Тип `bool`

Позволяет приложению читать или записывать настройки защищенной системы. См. [WRITE_SECURE_SETTINGS](https://developer.android.com/reference/android/Manifest.permission#WRITE_SECURE_SETTINGS).

<a id="entry-e236b084b5449f"></a>

### `permissions/write_settings`

Тип `bool`

Позволяет приложению читать или записывать системные настройки. См. [WRITE_SETTINGS](https://developer.android.com/reference/android/Manifest.permission#WRITE_SETTINGS).

<a id="entry-30be870d617174"></a>

### `permissions/write_sms`

Тип `bool`

Позволяет приложению писать SMS-сообщения.

<a id="entry-2448696b15443b"></a>

### `permissions/write_social_stream`

Тип `bool`

Позволяет приложению записывать (но не читать) данные социальной ленты пользователя.

<a id="entry-965678c2ff3c31"></a>

### `permissions/write_sync_settings`

Тип `bool`

Позволяет приложениям записывать настройки синхронизации. См. [WRITE_SYNC_SETTINGS](https://developer.android.com/reference/android/Manifest.permission#WRITE_SYNC_SETTINGS).

<a id="entry-15c4400c75128f"></a>

### `permissions/write_user_dictionary`

Тип `bool`

Позволяет приложению записывать данные в пользовательский словарь.

<a id="entry-062e7d189b68cb"></a>

### `screen/background_color`

Тип `Color`

Цвет фона, используемый для корневого окна. По умолчанию это `Color.BLACK`.

<a id="entry-46a7efa272e3f6"></a>

### `screen/edge_to_edge`

Тип `bool`

Если `true`, это делает панели навигации и состояния полупрозрачными, позволяя содержимому приложения простираться от края до края.
**Примечание:** Необходимо убедиться, что содержимое приложения не перекрыто системными элементами, используя методы `DisplayServer.get_display_safe_area` и `DisplayServer.get_display_cutouts`.

<a id="entry-28d730f2a89be5"></a>

### `screen/immersive_mode`

Тип `bool`

Если `true`, скрывает навигацию и строку состояния. Установите `DisplayServer.window_set_mode`, чтобы изменить это во время выполнения.

<a id="entry-0bac7e08a89ce0"></a>

### `screen/support_large`

Тип `bool`

Указывает, поддерживает ли приложение экраны большего размера.

<a id="entry-f88969335e8c9f"></a>

### `screen/support_normal`

Тип `bool`

Указывает, поддерживает ли приложение «обычные» форм-факторы экрана.

<a id="entry-5d97a2ec5db358"></a>

### `screen/support_small`

Тип `bool`

Указывает, поддерживает ли приложение устройства с меньшим форм-фактором экрана.

<a id="entry-ff3ea9996f658e"></a>

### `screen/support_xlarge`

Тип `bool`

Указывает, поддерживает ли приложение экраны очень большого размера.

<a id="entry-0e82a621e45b5f"></a>

### `shader_baker/enabled`

Тип `bool`

Если `true`, шейдеры будут скомпилированы и встроены в приложение. Эта опция поддерживается только при использовании рендереров Forward+ или Mobile.
**Примечание:** При экспорте в качестве выделенного сервера запекатель шейдеров всегда отключен, поскольку рендеринг не выполняется.

<a id="entry-097800f6b6a602"></a>

### `splash_screen/background_color`

Тип `Color`

Цвет фона, используемый для окна системной заставки.
Если не задано, будет использоваться `EditorExportPlatformAndroid.launcher_icons/adaptive_background_432x432`.
**Примечание:** Это применяется только в том случае, если включен `EditorExportPlatformAndroid.gradle_build/use_gradle_build`.

<a id="entry-814fbadd2c42e9"></a>

### `splash_screen/branding_image`

Тип `String`

Файл изображения для заставки системы. Если оставить пустым, изображение для заставки использоваться не будет. См. [размеры заставки](https://developer.android.com/develop/ui/views/launch/splash-screen#dimensions).
**Примечание:** Можно использовать для установки изображения, которое будет отображаться внизу заставки.

<a id="entry-e466f0463a105b"></a>

### `splash_screen/disable_godot_boot_splash`

Тип `bool`

Если `true`, заставка загрузки Godot не будет отображаться, а системная заставка загрузки останется видимой дольше, пока не запустится основной цикл.

<a id="entry-e9e8502f2be7f4"></a>

### `splash_screen/icon`

Тип `String`

Файл значка системного экрана-заставки. Если оставить его пустым, будет использоваться `EditorExportPlatformAndroid.launcher_icons/adaptive_foreground_432x432`. См. [размеры экрана-заставки](https://developer.android.com/develop/ui/views/launch/splash-screen#dimensions).
**Примечание:** Вы можете указать XML-файл [AnimatedVectorDrawable (AVD)](https://developer.android.com/reference/android/graphics/drawable/AnimatedVectorDrawable). Однако XML-файл будет использоваться только в том случае, если включен `EditorExportPlatformAndroid.gradle_build/use_gradle_build`. В противном случае будет использоваться `EditorExportPlatformAndroid.launcher_icons/adaptive_background_432x432`.

<a id="entry-5031cb3638d88f"></a>

### `user_data_backup/allow`

Тип `bool`

Если `true`, приложение может участвовать в инфраструктуре резервного копирования и восстановления.

<a id="entry-68db06892e4340"></a>

### `version/code`

Тип `int`

Машиночитаемая версия приложения. Она должна увеличиваться для каждого нового релиза, помещаемого в Play Store.

<a id="entry-17fd846f7ad4c7"></a>

### `version/name`

Тип `String`

Версия приложения видна пользователю. Возвращается к `ProjectSettings.application/config/version`, если оставить пустым.

<a id="entry-fb0579ca30c0c8"></a>

### `xr_features/xr_mode`

Тип `int`

Режим расширенной реальности (XR) для этого приложения.

## Реализация в исходниках

- [platform/android/export/export_plugin.cpp](../source/platform/01204824da1352.html)
- [platform/android/export/export_plugin.h](../source/platform/c89ddd6a70c552.html)
