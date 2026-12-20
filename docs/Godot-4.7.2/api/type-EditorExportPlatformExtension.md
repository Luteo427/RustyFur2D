# EditorExportPlatformExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [EditorExportPlatform](type-EditorExportPlatform.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorExportPlatformExtension.xml)

Базовый класс для пользовательских реализаций [EditorExportPlatform](type-EditorExportPlatform.md) (плагинов).

Внешние реализации [EditorExportPlatform](type-EditorExportPlatform.md) должны наследоваться от этого класса.
Чтобы использовать [EditorExportPlatform](type-EditorExportPlatform.md), сначала зарегистрируйте его с помощью метода `EditorPlugin.add_export_platform`.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-71bf3f8836d957"></a>

### `_can_export(preset: EditorExportPreset, debug: bool) → bool`

Модификаторы `virtual const`

Возвращает `true`, если указанный `preset` действителен и может быть экспортирован. Используйте `set_config_error` и `set_config_missing_templates` для установки подробностей ошибки.
Обычные реализации вызывают `_has_valid_export_configuration` и `_has_valid_project_configuration`, чтобы определить, возможен ли экспорт.

<a id="entry-4e09f826a2c3a8"></a>

### `_cleanup() → void`

Модификаторы `virtual`

Вызывается редактором перед отменой регистрации платформы.

<a id="entry-3c8c4a5e85b6cb"></a>

### `_export_pack(preset: EditorExportPreset, debug: bool, path: String, flags: int) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Аргумент `flags` · Перечисление `EditorExportPlatform.DebugFlags` · Битовая маска `true`

Создает архив PCK в `path` для указанного `preset`. 
Этот метод вызывается при нажатии кнопки «Экспорт PCK/ZIP» в диалоговом окне экспорта, при отключенном «Экспортировать как патч», и выборе PCK в качестве типа файла.

<a id="entry-9a5a93f2e5ef1a"></a>

### `_export_pack_patch(preset: EditorExportPreset, debug: bool, path: String, patches: PackedStringArray, flags: int) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Аргумент `flags` · Перечисление `EditorExportPlatform.DebugFlags` · Битовая маска `true`

Создает архив патча PCK в `path` для указанного `preset`, содержащий только файлы, которые были изменены с момента последнего патча.
Этот метод вызывается при нажатии кнопки "Экспорт PCK/ZIP" в диалоговом окне экспорта с включенным "Экспортировать как патч" и выбором PCK в качестве типа файла.
**Примечание:** Патчи, предоставленные в `patches`, уже были загружены при вызове этого метода и просто предоставляются в качестве контекста. Если пусто, вместо этого загружаются патчи, определенные в экспортном пресете.

<a id="entry-8edfd3bbf93a39"></a>

### `_export_project(preset: EditorExportPreset, debug: bool, path: String, flags: int) → int`

Модификаторы `virtual required`

Перечисление результата `Error`

Аргумент `flags` · Перечисление `EditorExportPlatform.DebugFlags` · Битовая маска `true`

Создает полный проект в `path` для указанного `preset`.
Этот метод вызывается при нажатии кнопки «Экспорт» в диалоговом окне экспорта.
Эта реализация метода может вызывать `EditorExportPlatform.save_pack` или `EditorExportPlatform.save_zip` для использования процесса экспорта PCK/ZIP по умолчанию или вызывать `EditorExportPlatform.export_project_files` и реализовывать пользовательский обратный вызов для обработки каждого экспортированного файла.

<a id="entry-9f522bcb046111"></a>

### `_export_zip(preset: EditorExportPreset, debug: bool, path: String, flags: int) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Аргумент `flags` · Перечисление `EditorExportPlatform.DebugFlags` · Битовая маска `true`

Создайте ZIP-архив в `path` для указанного `preset`. 
Этот метод вызывается при нажатии кнопки «Экспорт PCK/ZIP» в диалоговом окне экспорта, при отключенном «Экспортировать как патч», и выборе ZIP в качестве типа файла.

<a id="entry-9b2957f8eeb86c"></a>

### `_export_zip_patch(preset: EditorExportPreset, debug: bool, path: String, patches: PackedStringArray, flags: int) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Аргумент `flags` · Перечисление `EditorExportPlatform.DebugFlags` · Битовая маска `true`

Создайте архив ZIP в `path` для указанного `preset`, содержащий только файлы, которые были изменены с момента последнего исправления.
Этот метод вызывается при нажатии кнопки «Экспорт PCK/ZIP» в диалоговом окне экспорта с включенным «Экспортировать как Патч» и выбором ZIP в качестве типа файла.
**Примечание:** Патчи, предоставленные в `patches`, уже были загружены при вызове этого метода и просто предоставляются в качестве контекста. Если пусто, вместо этого загружаются патчи, определенные в экспортном пресете.

<a id="entry-3cc84df5000228"></a>

### `_get_binary_extensions(preset: EditorExportPreset) → PackedStringArray`

Модификаторы `virtual required const`

Возвращает массив поддерживаемых двоичных расширений для полного экспорта проекта.

<a id="entry-38aeaa369a6cae"></a>

### `_get_debug_protocol() → String`

Модификаторы `virtual const`

Возвращает протокол, используемый для удаленной отладки. Реализация по умолчанию возвращает `tcp://`.

<a id="entry-36038a4b5ba497"></a>

### `_get_device_architecture(device: int) → String`

Модификаторы `virtual const`

Возвращает архитектуру устройства для развертывания в один клик.

<a id="entry-4df2432dea1603"></a>

### `_get_export_option_visibility(preset: EditorExportPreset, option: String) → bool`

Модификаторы `virtual const`

Проверяет `option` и возвращает видимость для указанного `preset`. Реализация по умолчанию возвращает `true` для всех параметров.

<a id="entry-6df7477c5eafd0"></a>

### `_get_export_option_warning(preset: EditorExportPreset, option: StringName) → String`

Модификаторы `virtual const`

Проверяет `option` и возвращает предупреждающее сообщение для указанного `preset`. Реализация по умолчанию возвращает пустую строку для всех параметров.

<a id="entry-803f0627976be6"></a>

### `_get_export_options() → Dictionary[]`

Модификаторы `virtual const`

Возвращает список свойств в виде [Array](type-Array.md) словарей. Каждый [Dictionary](type-Dictionary.md) должен содержать как минимум записи `name: StringName` и `type: Variant.Type`.
Кроме того, поддерживаются следующие ключи:
- `hint: PropertyHint`
- `hint_string: String`
- `usage: PropertyUsageFlags`
- `class_name: StringName`
- `default_value: Variant`, значение свойства по умолчанию.
- `update_visibility: bool`, если установлено значение `true`, `_get_export_option_visibility` вызывается для каждого свойства при изменении этого свойства.
- `required: bool`, если установлено значение `true`, предупреждения этого свойства являются критическими и должны быть разрешены, чтобы сделать экспорт возможным. Это значение является подсказкой для реализации `_has_valid_export_configuration` и не используется движком напрямую.
См. также `Object._get_property_list`.

<a id="entry-7876b9c95008e5"></a>

### `_get_logo() → Texture2D`

Модификаторы `virtual required const`

Возвращает логотип платформы, отображаемый в диалоговом окне экспорта. Размер логотипа должен быть 32×32 пикселя с поправкой на текущий масштаб редактора (см. `EditorInterface.get_editor_scale`).

<a id="entry-29fa2402099301"></a>

### `_get_name() → String`

Модификаторы `virtual required const`

Возвращает имя экспортной платформы.

<a id="entry-470624f4f869a7"></a>

### `_get_option_icon(device: int) → Texture2D`

Модификаторы `virtual const`

Возвращает значок элемента для указанного `device` в меню быстрого развёртывания. Размер значка должен быть 16×16 пикселей с учётом текущего масштаба редактора (см. `EditorInterface.get_editor_scale`).

<a id="entry-1f9fb410693446"></a>

### `_get_option_label(device: int) → String`

Модификаторы `virtual const`

Возвращает метку элемента меню «Развернуть одним щелчком» для указанного `device`.

<a id="entry-e2d0095d5b23d3"></a>

### `_get_option_tooltip(device: int) → String`

Модификаторы `virtual const`

Возвращает всплывающую подсказку элемента меню развертывания одним щелчком для указанного `device`.

<a id="entry-c6550fd04c3ff0"></a>

### `_get_options_count() → int`

Модификаторы `virtual const`

Возвращает количество устройств (или других параметров), доступных в меню развертывания одним щелчком мыши.

<a id="entry-30f6b87bcc09bf"></a>

### `_get_options_tooltip() → String`

Модификаторы `virtual const`

Возвращает подсказку кнопки развертывания меню одним щелчком.

<a id="entry-8183e0c51e286f"></a>

### `_get_os_name() → String`

Модификаторы `virtual required const`

Возвращает имя целевой ОС.

<a id="entry-749edd8ea85f4b"></a>

### `_get_platform_features() → PackedStringArray`

Модификаторы `virtual required const`

Возвращает массив специфичных для платформы функций и возможностей.

<a id="entry-4c5aafbe9ea9f0"></a>

### `_get_preset_features(preset: EditorExportPreset) → PackedStringArray`

Модификаторы `virtual required const`

Возвращает массив специфичных для платформы функций и возможностей для указанного `preset`.

<a id="entry-478ce2a8689290"></a>

### `_get_run_icon() → Texture2D`

Модификаторы `virtual const`

Возвращает значок кнопки быстрого развёртывания меню. Размер значка должен быть 16×16 пикселей с учётом текущего масштаба редактора (см. `EditorInterface.get_editor_scale`).

<a id="entry-9cdb0862eae6e7"></a>

### `_has_valid_export_configuration(preset: EditorExportPreset, debug: bool) → bool`

Модификаторы `virtual required const`

Возвращает `true`, если конфигурация экспорта действительна.

<a id="entry-32c99afd6dd4ca"></a>

### `_has_valid_project_configuration(preset: EditorExportPreset) → bool`

Модификаторы `virtual required const`

Возвращает `true`, если конфигурация проекта действительна.

<a id="entry-75b80fb2beb13d"></a>

### `_initialize() → void`

Модификаторы `virtual`

Инициализирует плагин. Вызывается редактором при регистрации платформы.

<a id="entry-1abce7899ba902"></a>

### `_is_executable(path: String) → bool`

Модификаторы `virtual const`

Возвращает `true`, если указанный файл является допустимым исполняемым файлом (собственным исполняемым файлом или скриптом) для целевой платформы.

<a id="entry-90ca5a6eddce56"></a>

### `_poll_export() → bool`

Модификаторы `virtual`

Возвращает `true`, если параметры развертывания в один клик изменены и интерфейс редактора необходимо обновить.

<a id="entry-f9e63e5710d122"></a>

### `_run(preset: EditorExportPreset, device: int, debug_flags: int) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Аргумент `debug_flags` · Перечисление `EditorExportPlatform.DebugFlags` · Битовая маска `true`

Этот метод вызывается, когда выбрана опция меню развертывания одним щелчком `device`. 
Реализация должна экспортировать проект во временное местоположение, загрузить и запустить его на определенном `device` или выполнить другое действие, связанное с элементом меню.

<a id="entry-2e3fc05b2f72a4"></a>

### `_should_update_export_options() → bool`

Модификаторы `virtual`

Возвращает `true`, если список параметров экспорта изменен и предустановки должны быть обновлены.

<a id="entry-7a12c355fd054e"></a>

### `get_config_error() → String`

[editor_export_platform_extension.h, строка 114](../source/editor/bc75284903e988.html#f1)

Модификаторы `const`

Возвращает текст сообщения об ошибке текущей конфигурации. Этот метод следует вызывать только из реализаций `_can_export`, `_has_valid_export_configuration` или `_has_valid_project_configuration`.

<a id="entry-1aeeb857972b15"></a>

### `get_config_missing_templates() → bool`

[editor_export_platform_extension.h, строка 121](../source/editor/bc75284903e988.html#f3)

Модификаторы `const`

Возвращает `true`, если в текущей конфигурации отсутствуют шаблоны экспорта. Этот метод следует вызывать только из реализаций `_can_export`, `_has_valid_export_configuration` или `_has_valid_project_configuration`.

<a id="entry-5001f818413feb"></a>

### `set_config_error(error_text: String) → void`

[editor_export_platform_extension.h, строка 111](../source/editor/bc75284903e988.html#f0)

Модификаторы `const`

Устанавливает текст сообщения об ошибке текущей конфигурации. Этот метод следует вызывать только из реализаций `_can_export`, `_has_valid_export_configuration` или `_has_valid_project_configuration`.

<a id="entry-806325e22f3d15"></a>

### `set_config_missing_templates(missing_templates: bool) → void`

[editor_export_platform_extension.h, строка 118](../source/editor/bc75284903e988.html#f2)

Модификаторы `const`

Установите `true`, если в текущей конфигурации отсутствуют шаблоны экспорта. Этот метод следует вызывать только из реализаций `_can_export`, `_has_valid_export_configuration` или `_has_valid_project_configuration`.

## Реализация в исходниках

- [editor/export/editor_export_platform_extension.cpp](../source/editor/67230feb660e58.html)
- [editor/export/editor_export_platform_extension.h](../source/editor/bc75284903e988.html)
