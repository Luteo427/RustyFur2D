# OpenXRIPBinding

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRIPBinding.xml)

Определяет привязку между [OpenXRAction](type-OpenXRAction.md) и входом или выходом XR.

Этот ресурс привязки привязывает [OpenXRAction](type-OpenXRAction.md) к входу или выходу. Поскольку большинство контроллеров имеют левосторонние и правосторонние версии, которые обрабатываются одним и тем же профилем взаимодействия, мы можем указать несколько привязок. Например, действие "Fire" может быть привязано как к "/user/hand/left/input/trigger", так и к "/user/hand/right/input/trigger". Для этого потребуются две записи привязки.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-5b5ad4311660f5"></a>

### `add_path(path: String) → void`

[openxr_interaction_profile.cpp, строка 203](../source/modules/4f7410ae8b8f7a.html#f17)

Добавьте к этой привязке путь ввода/вывода.

**deprecated** Привязка выполняется к одному пути.

<a id="entry-0380103bdb78ea"></a>

### `get_binding_modifier(index: int) → OpenXRActionBindingModifier`

[openxr_interaction_profile.cpp, строка 105](../source/modules/4f7410ae8b8f7a.html#f7)

Модификаторы `const`

Получите [OpenXRBindingModifier](type-OpenXRBindingModifier.md) по этому индексу.

<a id="entry-34b991e53ef3e2"></a>

### `get_binding_modifier_count() → int`

[openxr_interaction_profile.cpp, строка 101](../source/modules/4f7410ae8b8f7a.html#f6)

Модификаторы `const`

Получите количество модификаторов привязки для этой привязки.

<a id="entry-b16dd4d12d7874"></a>

### `get_path_count() → int`

[openxr_interaction_profile.cpp, строка 193](../source/modules/4f7410ae8b8f7a.html#f15)

Модификаторы `const`

Получите количество путей ввода/вывода в этой привязке.

**deprecated** Привязка выполняется к одному пути.

<a id="entry-1adcaf08e277bd"></a>

### `has_path(path: String) → bool`

[openxr_interaction_profile.cpp, строка 198](../source/modules/4f7410ae8b8f7a.html#f16)

Модификаторы `const`

Возвращает `true`, если этот путь ввода/вывода является частью этой привязки.

**deprecated** Привязка выполняется к одному пути.

<a id="entry-2fee352724ead5"></a>

### `remove_path(path: String) → void`

[openxr_interaction_profile.cpp, строка 213](../source/modules/4f7410ae8b8f7a.html#f18)

Удаляет этот путь ввода/вывода из этой привязки.

**deprecated** Привязка выполняется к одному пути.

## Свойства

<a id="entry-4629071ee431bc"></a>

### `action`

Тип `OpenXRAction` · Запись `set_action` · Чтение `get_action`

[OpenXRAction](type-OpenXRAction.md), связанное с `binding_path`.

<a id="entry-5339ac54e842dd"></a>

### `binding_modifiers`

Тип `Array` · Запись `set_binding_modifiers` · Чтение `get_binding_modifiers` · По умолчанию `[]`

Модификаторы привязки для данной привязки.

<a id="entry-99cd766aad2d6d"></a>

### `binding_path`

Тип `String` · Запись `set_binding_path` · Чтение `get_binding_path` · По умолчанию `""`

Путь привязки, который определяет ввод или вывод, привязанный к `action`.
**Примечание:** Пути привязки являются предложениями, среда выполнения XR может выбрать привязку действия к другому вводу или выводу, эмулирующему этот ввод или вывод.

<a id="entry-17fda10a615b1c"></a>

### `paths`

Тип `PackedStringArray` · Запись `set_paths` · Чтение `get_paths`

Пути, определяющие входы или выходы, привязанные к устройству.

**deprecated** Вместо этого используйте `binding_path`.

## Дополнительные методы в дампе Windows

<a id="entry-dfa3d3255e8168"></a>

### `set_action(action: OpenXRAction) → void`

[openxr_interaction_profile.cpp, строка 76](../source/modules/4f7410ae8b8f7a.html#f2)

Записывает значение свойства `action`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-44f97137e90893"></a>

### `get_action() → OpenXRAction`

[openxr_interaction_profile.cpp, строка 81](../source/modules/4f7410ae8b8f7a.html#f3)

Возвращает значение свойства `action`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3112947aaf475"></a>

### `set_binding_path(binding_path: String) → void`

[openxr_interaction_profile.cpp, строка 85](../source/modules/4f7410ae8b8f7a.html#f4)

Записывает значение свойства `binding_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-17d2f7ff6f776d"></a>

### `get_binding_path() → String`

[openxr_interaction_profile.cpp, строка 97](../source/modules/4f7410ae8b8f7a.html#f5)

Возвращает значение свойства `binding_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a000d5cff8f00a"></a>

### `set_binding_modifiers(binding_modifiers: Array) → void`

[openxr_interaction_profile.cpp, строка 125](../source/modules/4f7410ae8b8f7a.html#f9)

Записывает значение свойства `binding_modifiers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8716faa19a4f7f"></a>

### `get_binding_modifiers() → Array`

[openxr_interaction_profile.cpp, строка 135](../source/modules/4f7410ae8b8f7a.html#f10)

Возвращает значение свойства `binding_modifiers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-181c453291f308"></a>

### `set_paths(paths: PackedStringArray) → void`

[openxr_interaction_profile.cpp, строка 172](../source/modules/4f7410ae8b8f7a.html#f13)

Записывает значение свойства `paths`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d06976b3f318a5"></a>

### `get_paths() → PackedStringArray`

[openxr_interaction_profile.cpp, строка 184](../source/modules/4f7410ae8b8f7a.html#f14)

Возвращает значение свойства `paths`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/action_map/openxr_interaction_profile.cpp](../source/modules/4f7410ae8b8f7a.html)
- [modules/openxr/action_map/openxr_interaction_profile.h](../source/modules/17afe13247fff3.html)
