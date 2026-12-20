# EditorExportPreset

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorExportPreset.xml)

Экспорт предустановленной конфигурации.

Представляет конфигурацию шаблона экспорта, созданную в диалоговом окне экспорта редактора. Экземпляр [EditorExportPreset](type-EditorExportPreset.md) предназначен для использования в качестве конфигурации, доступной только для чтения, передаваемой методам [EditorExportPlatform](type-EditorExportPlatform.md) при экспорте проекта.

editor · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-1e44809aab55b6"></a>

### `are_advanced_options_enabled() → bool`

[editor_export_preset.cpp, строка 335](../source/editor/d2c119a3babfa5.html#f19)

Модификаторы `const`

Возвращает `true`, если в диалоговом окне экспорта включен переключатель «Дополнительно».

<a id="entry-0dbbec054e4254"></a>

### `get_custom_features() → String`

[editor_export_preset.cpp, строка 507](../source/editor/d2c119a3babfa5.html#f52)

Модификаторы `const`

Возвращает список пользовательских функций, добавленных к этому шаблону, через запятую, в виде строки. Подробнее см. в разделе [Теги функций](../manual/tutorials/export/feature_tags.html) в документации.

<a id="entry-20869b2837e7d7"></a>

### `get_customized_files() → Dictionary`

[editor_export_preset.cpp, строка 272](../source/editor/d2c119a3babfa5.html#f12)

Модификаторы `const`

Возвращает словарь файлов, выбранных на вкладке «Ресурсы» диалогового окна экспорта. Ключами словаря являются пути к файлам, а значениями — соответствующие режимы экспорта: `"strip"`, `"keep"` или `"remove"`. См. также `get_file_export_mode`.

<a id="entry-8d39278b12619e"></a>

### `get_customized_files_count() → int`

[editor_export_preset.cpp, строка 295](../source/editor/d2c119a3babfa5.html#f13)

Модификаторы `const`

Возвращает количество файлов, выбранных на вкладке «Ресурсы» диалогового окна экспорта.

<a id="entry-f047295cef1a5d"></a>

### `get_encrypt_directory() → bool`

Модификаторы `const`

Возвращает `true`, если в диалоговом окне экспорта включено шифрование каталога PCK.

<a id="entry-561f2082d8c110"></a>

### `get_encrypt_pck() → bool`

Модификаторы `const`

Возвращает `true`, если в диалоговом окне экспорта включено шифрование PCK.

<a id="entry-c559a55307d412"></a>

### `get_encryption_ex_filter() → String`

Модификаторы `const`

Возвращает фильтры файлов, которые следует исключить при шифровании PCK.

<a id="entry-74eeec54b0dbeb"></a>

### `get_encryption_in_filter() → String`

Модификаторы `const`

Возвращает фильтры файлов, которые следует включить во время шифрования PCK.

<a id="entry-5bdde448567e25"></a>

### `get_encryption_key() → String`

Модификаторы `const`

Возвращает ключ шифрования PCK.

<a id="entry-88c68db8d59884"></a>

### `get_exclude_filter() → String`

[editor_export_preset.cpp, строка 386](../source/editor/d2c119a3babfa5.html#f29)

Модификаторы `const`

Возвращает фильтры файлов, которые следует исключить при экспорте.

<a id="entry-ebb10bf529497a"></a>

### `get_export_filter() → int`

[editor_export_preset.cpp, строка 353](../source/editor/d2c119a3babfa5.html#f23)

Модификаторы `const`

Перечисление результата `EditorExportPreset.ExportFilter`

Возвращает режим фильтра файла экспорта, выбранный на вкладке «Ресурсы» диалогового окна экспорта.

<a id="entry-3a8e023780467f"></a>

### `get_export_path() → String`

[editor_export_preset.cpp, строка 377](../source/editor/d2c119a3babfa5.html#f27)

Модификаторы `const`

Возвращает целевой путь экспорта.

<a id="entry-2ac13791cbbe33"></a>

### `get_file_export_mode(path: String, default: int = 0) → int`

[editor_export_preset.cpp, строка 413](../source/editor/d2c119a3babfa5.html#f34)

Модификаторы `const`

Перечисление результата `EditorExportPreset.FileExportMode`

Аргумент `default` · Перечисление `EditorExportPreset.FileExportMode`

Возвращает режим экспорта файла для указанного файла.

<a id="entry-7db6f6c0fe841c"></a>

### `get_files_to_export() → PackedStringArray`

[editor_export_preset.cpp, строка 256](../source/editor/d2c119a3babfa5.html#f9)

Модификаторы `const`

Возвращает массив файлов для экспорта.

<a id="entry-95f0edc16694c5"></a>

### `get_include_filter() → String`

[editor_export_preset.cpp, строка 362](../source/editor/d2c119a3babfa5.html#f25)

Модификаторы `const`

Возвращает фильтры файлов для включения во время экспорта.

<a id="entry-b9f7968e22c91f"></a>

### `get_or_env(name: StringName, env_var: String) → Variant`

[editor_export_preset.cpp, строка 574](../source/editor/d2c119a3babfa5.html#f67)

Модификаторы `const`

Возвращает значение параметра экспорта или значение переменной среды, если она задана.

<a id="entry-8db384f4d221da"></a>

### `get_patches() → PackedStringArray`

[editor_export_preset.cpp, строка 453](../source/editor/d2c119a3babfa5.html#f40)

Модификаторы `const`

Возвращает список пакетов, на основе которых будет выполнен экспорт патча.

<a id="entry-b10d9010b0b537"></a>

### `get_preset_name() → String`

Модификаторы `const`

Возвращает имя этого экспортного пресета.

<a id="entry-4a30922779a51a"></a>

### `get_project_setting(name: StringName) → Variant`

[editor_export_preset.cpp, строка 69](../source/editor/d2c119a3babfa5.html#f2)

Возвращает значение параметра, идентифицированного `name`, используя переопределения тега предустановленных функций экспорта вместо текущих функций ОС.

<a id="entry-78cd7a22db4101"></a>

### `get_script_export_mode() → int`

[editor_export_preset.cpp, строка 570](../source/editor/d2c119a3babfa5.html#f66)

Модификаторы `const`

Перечисление результата `EditorExportPreset.ScriptExportMode`

Возвращает режим экспорта, используемый файлами GDScript. `0` для «Текста», `1` для «Двоичных токенов» и `2` для «Сжатых двоичных токенов (файлы меньшего размера)».

<a id="entry-028d776d53baa0"></a>

### `get_version(name: StringName, windows_version: bool) → String`

[editor_export_preset.cpp, строка 595](../source/editor/d2c119a3babfa5.html#f69)

Модификаторы `const`

Возвращает номер версии предустановки или возвращается к настройке проекта `ProjectSettings.application/config/version`, если задана пустая строка.
Если `windows_version` равен `true`, форматирует возвращаемый номер версии для совместимости с метаданными исполняемого файла Windows.

<a id="entry-507074e38742e9"></a>

### `has(property: StringName) → bool`

[editor_export_preset.h, строка 120](../source/editor/4cf30a5f58c27b.html#f0)

Модификаторы `const`

Возвращает `true`, если у пресета есть свойство с именем `property`.

<a id="entry-55280fa734ea82"></a>

### `has_export_file(path: String) → bool`

[editor_export_preset.cpp, строка 400](../source/editor/d2c119a3babfa5.html#f32)

Возвращает `true`, если файл по указанному `path` будет экспортирован.

<a id="entry-4c1953e3bce8d4"></a>

### `is_dedicated_server() → bool`

[editor_export_preset.cpp, строка 344](../source/editor/d2c119a3babfa5.html#f21)

Модификаторы `const`

Возвращает `true`, если в диалоговом окне экспорта выбран режим экспорта выделенного сервера.

<a id="entry-2000657afec866"></a>

### `is_runnable() → bool`

[editor_export_preset.cpp, строка 331](../source/editor/d2c119a3babfa5.html#f18)

Модификаторы `const`

Возвращает `true`, если в диалоговом окне экспорта включен переключатель «Работающий» (Runnable).

## Константы и перечисления

<a id="entry-fa0ce556e30ead"></a>

### `EXPORT_ALL_RESOURCES`

Значение `0` · Перечисление `ExportFilter`

Пресет включает все ресурсы проекта.

<a id="entry-a992a14f38e07a"></a>

### `EXPORT_SELECTED_SCENES`

Значение `1` · Перечисление `ExportFilter`

Основой набора экспорта служат выбранные сцены и требуемые ими зависимости.

<a id="entry-c06cec07f273db"></a>

### `EXPORT_SELECTED_RESOURCES`

Значение `2` · Перечисление `ExportFilter`

Основой набора экспорта служат выбранные ресурсы и требуемые ими зависимости.

<a id="entry-6c5a35e9d3bf1e"></a>

### `EXCLUDE_SELECTED_RESOURCES`

Значение `3` · Перечисление `ExportFilter`

Исключает выбранные ресурсы из общего набора проекта.

<a id="entry-32a13927d96ff4"></a>

### `EXPORT_CUSTOMIZED`

Значение `4` · Перечисление `ExportFilter`

Использует индивидуальные правила экспорта файлов и каталогов.

<a id="entry-d94918f82d33b0"></a>

### `MODE_FILE_NOT_CUSTOMIZED`

Значение `0` · Перечисление `FileExportMode`

Для файла не задано индивидуальное переопределение режима экспорта.

<a id="entry-9375060d9cd03a"></a>

### `MODE_FILE_STRIP`

Значение `1` · Перечисление `FileExportMode`

Выбирает обработку strip для ресурса при подготовке экспортируемых данных.

<a id="entry-48ec4e63411619"></a>

### `MODE_FILE_KEEP`

Значение `2` · Перечисление `FileExportMode`

Сохраняет файл в настраиваемом наборе экспорта.

<a id="entry-5fb2d5e607eb44"></a>

### `MODE_FILE_REMOVE`

Значение `3` · Перечисление `FileExportMode`

Убирает файл из настраиваемого набора экспорта.

<a id="entry-58a4d2a4550f1b"></a>

### `MODE_SCRIPT_TEXT`

Значение `0` · Перечисление `ScriptExportMode`

Сохраняет GDScript как текст.

<a id="entry-9edcfecb648021"></a>

### `MODE_SCRIPT_BINARY_TOKENS`

Значение `1` · Перечисление `ScriptExportMode`

Сохраняет токены GDScript в двоичном представлении.

<a id="entry-fedc005f00003b"></a>

### `MODE_SCRIPT_BINARY_TOKENS_COMPRESSED`

Значение `2` · Перечисление `ScriptExportMode`

Сохраняет токены GDScript в сжатом двоичном представлении.

## Реализация в исходниках

- [editor/export/editor_export_preset.compat.inc](../source/editor/01d444443e06f7.html)
- [editor/export/editor_export_preset.cpp](../source/editor/d2c119a3babfa5.html)
- [editor/export/editor_export_preset.h](../source/editor/4cf30a5f58c27b.html)
