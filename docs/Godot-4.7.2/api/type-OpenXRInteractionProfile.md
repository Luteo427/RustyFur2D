# OpenXRInteractionProfile

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRInteractionProfile.xml)

Предлагаемый объект привязки для OpenXR.

Этот объект хранит предлагаемые привязки для профиля взаимодействия. Профили взаимодействия определяют метаданные для отслеживаемого устройства XR, такого как контроллер XR.
Для получения дополнительной информации см. [информацию о профилях взаимодействия в спецификации OpenXR](https://www.khronos.org/registry/OpenXR/specs/1.0/html/xrspec.html#semantic-path-interaction-profiles).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-2afc550aafd2b5"></a>

### `get_binding(index: int) → OpenXRIPBinding`

[openxr_interaction_profile.cpp, строка 272](../source/modules/4f7410ae8b8f7a.html#f25)

Модификаторы `const`

Получить привязку по этому индексу.

<a id="entry-f41a79f77002e3"></a>

### `get_binding_count() → int`

[openxr_interaction_profile.cpp, строка 268](../source/modules/4f7410ae8b8f7a.html#f24)

Модификаторы `const`

Получите количество привязок в этом профиле взаимодействия.

<a id="entry-aea7cf95ffc32b"></a>

### `get_binding_modifier(index: int) → OpenXRIPBindingModifier`

[openxr_interaction_profile.cpp, строка 374](../source/modules/4f7410ae8b8f7a.html#f36)

Модификаторы `const`

Получите [OpenXRBindingModifier](type-OpenXRBindingModifier.md) по этому индексу.

<a id="entry-34b991e53ef3e2"></a>

### `get_binding_modifier_count() → int`

[openxr_interaction_profile.cpp, строка 370](../source/modules/4f7410ae8b8f7a.html#f35)

Модификаторы `const`

Получите количество модификаторов привязки в этом профиле взаимодействия.

## Свойства

<a id="entry-5339ac54e842dd"></a>

### `binding_modifiers`

Тип `Array` · Запись `set_binding_modifiers` · Чтение `get_binding_modifiers` · По умолчанию `[]`

Модификаторы привязки для этого профиля взаимодействия.

<a id="entry-840e9ec074c535"></a>

### `bindings`

Тип `Array` · Запись `set_bindings` · Чтение `get_bindings` · По умолчанию `[]`

Привязки действий для этого профиля взаимодействия.

<a id="entry-f823666b206e7c"></a>

### `interaction_profile_path`

Тип `String` · Запись `set_interaction_profile_path` · Чтение `get_interaction_profile_path` · По умолчанию `""`

Путь профиля взаимодействия, идентифицирующий устройство XR.

## Дополнительные методы в дампе Windows

<a id="entry-430f9e302e6c46"></a>

### `set_interaction_profile_path(interaction_profile_path: String) → void`

[openxr_interaction_profile.cpp, строка 253](../source/modules/4f7410ae8b8f7a.html#f22)

Записывает значение свойства `interaction_profile_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d3505819f38fb7"></a>

### `get_interaction_profile_path() → String`

[openxr_interaction_profile.cpp, строка 264](../source/modules/4f7410ae8b8f7a.html#f23)

Возвращает значение свойства `interaction_profile_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-717e182bb28d57"></a>

### `set_bindings(bindings: Array) → void`

[openxr_interaction_profile.cpp, строка 278](../source/modules/4f7410ae8b8f7a.html#f26)

Записывает значение свойства `bindings`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bbad365060f690"></a>

### `get_bindings() → Array`

[openxr_interaction_profile.cpp, строка 294](../source/modules/4f7410ae8b8f7a.html#f27)

Возвращает значение свойства `bindings`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a000d5cff8f00a"></a>

### `set_binding_modifiers(binding_modifiers: Array) → void`

[openxr_interaction_profile.cpp, строка 394](../source/modules/4f7410ae8b8f7a.html#f38)

Записывает значение свойства `binding_modifiers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8716faa19a4f7f"></a>

### `get_binding_modifiers() → Array`

[openxr_interaction_profile.cpp, строка 404](../source/modules/4f7410ae8b8f7a.html#f39)

Возвращает значение свойства `binding_modifiers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/action_map/openxr_interaction_profile.cpp](../source/modules/4f7410ae8b8f7a.html)
- [modules/openxr/action_map/openxr_interaction_profile.h](../source/modules/17afe13247fff3.html)
