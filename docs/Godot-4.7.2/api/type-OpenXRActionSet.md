# OpenXRActionSet

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRActionSet.xml)

Коллекция ресурсов [OpenXRAction](type-OpenXRAction.md), составляющих набор действий.

Наборы действий в OpenXR определяют набор действий, которые могут быть активированы одновременно. Это позволяет играм легко переключаться между различными состояниями, требующими разных входов или переосмысления входов. Например, у нас может быть набор действий, который активен, когда открыто меню, набор действий, который активен, когда игрок свободно ходит, и набор действий, который активен, когда игрок управляет транспортным средством.
Наборы действий могут содержать одно и то же действие с одним и тем же именем, если такие наборы действий активны одновременно, набор действий с наивысшим приоритетом определяет, какая привязка активна.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-c37d857515abe1"></a>

### `add_action(action: OpenXRAction) → void`

[openxr_action_set.cpp, строка 126](../source/modules/3e40d50bb92b4a.html#f11)

Добавьте действие в этот набор действий.

<a id="entry-2bd81e1cac6c80"></a>

### `get_action_count() → int`

[openxr_action_set.cpp, строка 83](../source/modules/3e40d50bb92b4a.html#f6)

Модификаторы `const`

Получите количество действий в нашем наборе действий.

<a id="entry-53b2d39eb91ffc"></a>

### `remove_action(action: OpenXRAction) → void`

[openxr_action_set.cpp, строка 141](../source/modules/3e40d50bb92b4a.html#f12)

Удалить действие из этого набора действий.

## Свойства

<a id="entry-1db087483a9851"></a>

### `actions`

Тип `Array` · Запись `set_actions` · Чтение `get_actions` · По умолчанию `[]`

Коллекция действий для этого набора действий.

<a id="entry-8fde7736647e92"></a>

### `localized_name`

Тип `String` · Запись `set_localized_name` · Чтение `get_localized_name` · По умолчанию `""`

Локализованное название этого набора действий.

<a id="entry-27ec1fb58a5382"></a>

### `priority`

Тип `int` · Запись `set_priority` · Чтение `get_priority` · По умолчанию `0`

Приоритет для этого действия установлен.

## Дополнительные методы в дампе Windows

<a id="entry-1094a2822e5247"></a>

### `set_localized_name(localized_name: String) → void`

[openxr_action_set.cpp, строка 65](../source/modules/3e40d50bb92b4a.html#f2)

Записывает значение свойства `localized_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f2abce9fdad567"></a>

### `get_localized_name() → String`

[openxr_action_set.cpp, строка 70](../source/modules/3e40d50bb92b4a.html#f3)

Возвращает значение свойства `localized_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-172171612e160f"></a>

### `set_priority(priority: int) → void`

[openxr_action_set.cpp, строка 74](../source/modules/3e40d50bb92b4a.html#f4)

Записывает значение свойства `priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f43bedd46ae6db"></a>

### `get_priority() → int`

[openxr_action_set.cpp, строка 79](../source/modules/3e40d50bb92b4a.html#f5)

Возвращает значение свойства `priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5e0e19839b5ff9"></a>

### `set_actions(actions: Array) → void`

[openxr_action_set.cpp, строка 101](../source/modules/3e40d50bb92b4a.html#f8)

Записывает значение свойства `actions`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a6e78094bbe7ea"></a>

### `get_actions() → Array`

[openxr_action_set.cpp, строка 111](../source/modules/3e40d50bb92b4a.html#f9)

Возвращает значение свойства `actions`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/action_map/openxr_action_set.cpp](../source/modules/3e40d50bb92b4a.html)
