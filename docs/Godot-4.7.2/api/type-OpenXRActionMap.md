# OpenXRActionMap

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRActionMap.xml)

Коллекция ресурсов [OpenXRActionSet](type-OpenXRActionSet.md) и [OpenXRInteractionProfile](type-OpenXRInteractionProfile.md) для модуля OpenXR.

OpenXR использует систему действий, похожую на систему карт ввода Godots, для привязки входов и выходов на различных типах контроллеров XR к именованным действиям. OpenXR определяет больше подробностей об этих входах и выходах, чем поддерживает Godot.
Еще одно важное отличие заключается в том, что OpenXR не предлагает контроля над этими привязками. Привязки, которые мы регистрируем, являются предложениями, среда выполнения XR должна предоставить пользователям возможность изменять эти привязки. Это позволяет среде выполнения XR заполнять пробелы, если появляется новое оборудование.
Поэтому карту действий необходимо загружать при запуске, и ее нельзя изменить впоследствии. Этот ресурс является контейнером для всей карты действий.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-0e30f69ed7480a"></a>

### `add_action_set(action_set: OpenXRActionSet) → void`

[openxr_action_map.cpp, строка 97](../source/modules/40d4d1c9279f4c.html#f6)

Добавить набор действий.

<a id="entry-c3568ae15eb3ad"></a>

### `add_interaction_profile(interaction_profile: OpenXRInteractionProfile) → void`

[openxr_action_map.cpp, строка 160](../source/modules/40d4d1c9279f4c.html#f14)

Добавить профиль взаимодействия.

<a id="entry-9b1a364e43fc8b"></a>

### `create_default_action_sets() → void`

[openxr_action_map.cpp, строка 188](../source/modules/40d4d1c9279f4c.html#f16)

Настройте этот набор действий с помощью наших действий по умолчанию.

<a id="entry-ed35a5f0ac89b6"></a>

### `find_action_set(name: String) → OpenXRActionSet`

[openxr_action_map.cpp, строка 80](../source/modules/40d4d1c9279f4c.html#f4)

Модификаторы `const`

Получить набор действий по имени.

<a id="entry-233386ef07b37f"></a>

### `find_interaction_profile(name: String) → OpenXRInteractionProfile`

[openxr_action_map.cpp, строка 144](../source/modules/40d4d1c9279f4c.html#f12)

Модификаторы `const`

Найдите профиль взаимодействия по его названию (пути).

<a id="entry-97229518e291a5"></a>

### `get_action_set(idx: int) → OpenXRActionSet`

[openxr_action_map.cpp, строка 91](../source/modules/40d4d1c9279f4c.html#f5)

Модификаторы `const`

Получить набор действий по этому индексу.

<a id="entry-074028035b897f"></a>

### `get_action_set_count() → int`

[openxr_action_map.cpp, строка 76](../source/modules/40d4d1c9279f4c.html#f3)

Модификаторы `const`

Получите количество наборов действий в нашей карте действий.

<a id="entry-d3fdae746ddc70"></a>

### `get_interaction_profile(idx: int) → OpenXRInteractionProfile`

[openxr_action_map.cpp, строка 154](../source/modules/40d4d1c9279f4c.html#f13)

Модификаторы `const`

Получите профиль взаимодействия по этому индексу.

<a id="entry-23aed136671649"></a>

### `get_interaction_profile_count() → int`

[openxr_action_map.cpp, строка 140](../source/modules/40d4d1c9279f4c.html#f11)

Модификаторы `const`

Получите количество профилей взаимодействия на нашей карте действий.

<a id="entry-9ff1d69e6f28dd"></a>

### `remove_action_set(action_set: OpenXRActionSet) → void`

[openxr_action_map.cpp, строка 106](../source/modules/40d4d1c9279f4c.html#f7)

Удалить набор действий.

<a id="entry-b42b3471c48ece"></a>

### `remove_interaction_profile(interaction_profile: OpenXRInteractionProfile) → void`

[openxr_action_map.cpp, строка 176](../source/modules/40d4d1c9279f4c.html#f15)

Удалить профиль взаимодействия.

## Свойства

<a id="entry-a4049b30d58828"></a>

### `action_sets`

Тип `Array` · Запись `set_action_sets` · Чтение `get_action_sets` · По умолчанию `[]`

Коллекция [OpenXRActionSet](type-OpenXRActionSet.md), которые являются частью этой карты действий.

<a id="entry-9ba468c3a41c8b"></a>

### `interaction_profiles`

Тип `Array` · Запись `set_interaction_profiles` · Чтение `get_interaction_profiles` · По умолчанию `[]`

Коллекция [OpenXRInteractionProfile](type-OpenXRInteractionProfile.md), которые являются частью этой карты действий.

## Дополнительные методы в дампе Windows

<a id="entry-31edcdad064405"></a>

### `set_action_sets(action_sets: Array) → void`

[openxr_action_map.cpp, строка 61](../source/modules/40d4d1c9279f4c.html#f1)

Записывает значение свойства `action_sets`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b2e2b368afd82d"></a>

### `get_action_sets() → Array`

[openxr_action_map.cpp, строка 72](../source/modules/40d4d1c9279f4c.html#f2)

Возвращает значение свойства `action_sets`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b12e298be98e6c"></a>

### `set_interaction_profiles(interaction_profiles: Array) → void`

[openxr_action_map.cpp, строка 127](../source/modules/40d4d1c9279f4c.html#f9)

Записывает значение свойства `interaction_profiles`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6172087ceb6bc7"></a>

### `get_interaction_profiles() → Array`

[openxr_action_map.cpp, строка 136](../source/modules/40d4d1c9279f4c.html#f10)

Возвращает значение свойства `interaction_profiles`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/action_map/openxr_action_map.cpp](../source/modules/40d4d1c9279f4c.html)
