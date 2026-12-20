# EditorExportPlatformWindows

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [EditorExportPlatformPC](type-EditorExportPlatformPC.md) → [EditorExportPlatform](type-EditorExportPlatform.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/platform/windows/doc_classes/EditorExportPlatformWindows.xml)

Экспортер для Windows.

Экспортер Windows настраивает способ обработки сборки Windows. В окне «Экспорт» редактора он создается при добавлении нового пресета «Windows».

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Exporting for Windows](../manual/tutorials/export/exporting_for_windows.html)

## Свойства

<a id="entry-8d6407e89ef4f4"></a>

### `application/company_name`

Тип `String`

Компания, выпустившая приложение. Обязательно. См. [StringFileInfo](https://learn.microsoft.com/en-us/windows/win32/menurc/stringfileinfo-block).

<a id="entry-e9003cf2a11386"></a>

### `application/console_wrapper_icon`

Тип `String`

Файл значка оболочки консоли. Если оставить пустым, то будет использоваться `application/icon`, затем `ProjectSettings.application/config/windows_native_icon` и, наконец, `ProjectSettings.application/config/icon`.

<a id="entry-b5d97eef87eb12"></a>

### `application/copyright`

Тип `String`

Уведомление об авторских правах для пакета, видимого пользователю. Необязательно. См. [StringFileInfo](https://learn.microsoft.com/en-us/windows/win32/menurc/stringfileinfo-block).

<a id="entry-f6d48d93a9686d"></a>

### `application/d3d12_agility_sdk_multiarch`

Тип `bool`

Если `true` и задано `application/export_d3d12`, то библиотеки DLL Agility SDK будут храниться в подкаталогах, специфичных для архитектуры.

<a id="entry-3d647426e166cd"></a>

### `application/export_angle`

Тип `int`

Если установлено значение `1`, библиотеки ANGLE экспортируются вместе с экспортированным приложением. Если установлено значение `0`, библиотеки ANGLE экспортируются только в том случае, если `ProjectSettings.rendering/gl_compatibility/driver` установлено значение `"opengl3_angle"`.

<a id="entry-56f61fde9d5f21"></a>

### `application/export_d3d12`

Тип `int`

Если установлено значение `1`, библиотеки времени выполнения Direct3D 12 (Agility SDK, PIX) экспортируются вместе с экспортированным приложением. Если установлено значение `0`, библиотеки Direct3D 12 экспортируются только в том случае, если `ProjectSettings.rendering/rendering_device/driver` установлено значение `"d3d12"`.

<a id="entry-d84f634d90ba1d"></a>

### `application/file_description`

Тип `String`

Описание файла, которое будет представлено пользователям. Обязательно. См. [StringFileInfo](https://learn.microsoft.com/en-us/windows/win32/menurc/stringfileinfo-block).

<a id="entry-0c9f5a1aa03937"></a>

### `application/file_version`

Тип `String`

Номер версии файла. Возвращается к `ProjectSettings.application/config/version`, если оставить пустым. См. [StringFileInfo](https://learn.microsoft.com/en-us/windows/win32/menurc/stringfileinfo-block).

<a id="entry-cbc460e62a6317"></a>

### `application/icon`

Тип `String`

Файл значка приложения. Если оставить пустым, то он будет возвращаться к `ProjectSettings.application/config/windows_native_icon`, а затем к `ProjectSettings.application/config/icon`.

<a id="entry-5d1bfacec35dca"></a>

### `application/icon_interpolation`

Тип `int`

Метод интерполяции, используемый для изменения размера значка приложения.

<a id="entry-328e6027c6c68b"></a>

### `application/modify_resources`

Тип `bool`

Если этот параметр включен, значок и метаданные экспортированного исполняемого файла задаются в соответствии с другими значениями `application/*`.

<a id="entry-54e3e5b6363d2b"></a>

### `application/product_name`

Тип `String`

Имя приложения. Обязательно. См. [StringFileInfo](https://learn.microsoft.com/en-us/windows/win32/menurc/stringfileinfo-block).

<a id="entry-48fc8586d7a639"></a>

### `application/product_version`

Тип `String`

Версия приложения видна пользователю. Возвращается к `ProjectSettings.application/config/version`, если оставить пустым. См. [StringFileInfo](https://learn.microsoft.com/en-us/windows/win32/menurc/stringfileinfo-block).

<a id="entry-335eaf8cc7d72a"></a>

### `application/trademarks`

Тип `String`

Товарные знаки и зарегистрированные товарные знаки, которые применяются к файлу. Необязательно. См. [StringFileInfo](https://learn.microsoft.com/en-us/windows/win32/menurc/stringfileinfo-block).

<a id="entry-8d6c0c805850c4"></a>

### `binary_format/architecture`

Тип `String`

Архитектура исполняемого приложения.
Поддерживаемые архитектуры: `x86_32`, `x86_64` и `arm64`.

<a id="entry-a9c71a91e15094"></a>

### `binary_format/embed_pck`

Тип `bool`

Если `true`, ресурсы проекта внедряются в исполняемый файл.

<a id="entry-056dc9af3ea444"></a>

### `codesign/custom_options`

Тип `PackedStringArray`

Массив дополнительных аргументов командной строки, переданных в инструмент подписи кода. См. [Инструмент подписи](https://learn.microsoft.com/en-us/dotnet/framework/tools/signtool-exe).

<a id="entry-6606213c94a88c"></a>

### `codesign/description`

Тип `String`

Описание подписанного контента. См. [Инструмент подписи](https://learn.microsoft.com/en-us/dotnet/framework/tools/signtool-exe).

<a id="entry-61076adb3c23eb"></a>

### `codesign/digest_algorithm`

Тип `int`

Алгоритм дайджеста для использования при создании подписи. См. [Инструмент подписи](https://learn.microsoft.com/en-us/dotnet/framework/tools/signtool-exe).

<a id="entry-39ed526e04e447"></a>

### `codesign/enable`

Тип `bool`

Если `true`, подпись исполняемого файла включена.

<a id="entry-80082e9663ffbf"></a>

### `codesign/identity`

Тип `String`

Файл сертификата PKCS #12, используемый для подписи исполняемого файла или хэша сертификата SHA-1 (если `codesign/identity_type` установлен на «Использовать хранилище сертификатов»). См. [Инструмент подписи](https://learn.microsoft.com/en-us/dotnet/framework/tools/signtool-exe).
Можно переопределить с помощью переменной среды `GODOT_WINDOWS_CODESIGN_IDENTITY`.

<a id="entry-38961aac52e15e"></a>

### `codesign/identity_type`

Тип `int`

Тип используемого удостоверения. См. [Инструмент подписи](https://learn.microsoft.com/en-us/dotnet/framework/tools/signtool-exe).
Можно переопределить с помощью переменной среды `GODOT_WINDOWS_CODESIGN_IDENTITY_TYPE`.

<a id="entry-4cde4f225e0cff"></a>

### `codesign/password`

Тип `String`

Пароль для файла сертификата, используемого для подписи исполняемого файла. См. [Sign Tool](https://learn.microsoft.com/en-us/dotnet/framework/tools/signtool-exe).
Можно переопределить с помощью переменной среды `GODOT_WINDOWS_CODESIGN_PASSWORD`.

<a id="entry-a97a3b8fc20c6b"></a>

### `codesign/timestamp`

Тип `bool`

Если `true`, к подписи добавляется временная метка. См. [Sign Tool](https://learn.microsoft.com/en-us/dotnet/framework/tools/signtool-exe).

<a id="entry-990f1e2d71c9b8"></a>

### `codesign/timestamp_server_url`

Тип `String`

URL сервера отметок времени. Если оставить пустым, будет использоваться сервер по умолчанию. См. [Sign Tool](https://learn.microsoft.com/en-us/dotnet/framework/tools/signtool-exe).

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

Если `true`, исполняемый файл оболочки консоли экспортируется вместе с основным исполняемым файлом, что позволяет запустить проект с включенным выводом на консоль.

<a id="entry-0e82a621e45b5f"></a>

### `shader_baker/enabled`

Тип `bool`

Если `true`, шейдеры будут скомпилированы и встроены в приложение. Эта опция поддерживается только при использовании рендереров Forward+ и Mobile.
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

<a id="entry-926c2ad5348a15"></a>

### `texture_format/etc2_astc`

Тип `bool`

Если `true`, текстуры проекта экспортируются в формате ETC2/ASTC.

<a id="entry-b6b3a4362dccf8"></a>

### `texture_format/s3tc_bptc`

Тип `bool`

Если `true`, текстуры проекта экспортируются в формате S3TC/BPTC.

## Реализация в исходниках

- [platform/windows/export/export_plugin.cpp](../source/platform/e4526647615f35.html)
