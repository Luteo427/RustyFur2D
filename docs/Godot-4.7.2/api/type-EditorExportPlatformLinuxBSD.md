# EditorExportPlatformLinuxBSD

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [EditorExportPlatformPC](type-EditorExportPlatformPC.md) → [EditorExportPlatform](type-EditorExportPlatform.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/platform/linuxbsd/doc_classes/EditorExportPlatformLinuxBSD.xml)

Экспортер для Linux/BSD.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Exporting for Linux](../manual/tutorials/export/exporting_for_linux.html)

## Свойства

<a id="entry-8d6c0c805850c4"></a>

### `binary_format/architecture`

Тип `String`

Архитектура исполняемого файла приложения.
Поддерживаемые архитектуры: `x86_32`, `x86_64`, `arm64`, `arm32`, `rv64`, `ppc64` и `loongarch64`.
Официальные шаблоны экспорта включают только двоичные файлы `x86_32`, `x86_64`, `arm32` и `arm64`.

<a id="entry-a9c71a91e15094"></a>

### `binary_format/embed_pck`

Тип `bool`

Если `true`, ресурсы проекта внедряются в исполняемый файл.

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

Если `true`, то консольная оболочка экспортируется вместе с основным исполняемым файлом, что позволяет запустить проект с включенным консольным выводом.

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

<a id="entry-926c2ad5348a15"></a>

### `texture_format/etc2_astc`

Тип `bool`

Если `true`, текстуры проекта экспортируются в формате ETC2/ASTC.

<a id="entry-b6b3a4362dccf8"></a>

### `texture_format/s3tc_bptc`

Тип `bool`

Если `true`, текстуры проекта экспортируются в формате S3TC/BPTC.

## Реализация в исходниках

- [platform/linuxbsd/export/export_plugin.cpp](../source/platform/351fcb5551b788.html)
