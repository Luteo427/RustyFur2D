# SceneState

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SceneState.xml)

Предоставляет доступ к информации файла сцены.

Поддерживает список ресурсов, узлов, экспортированных и переопределенных свойств и встроенных скриптов, связанных со сценой. Их нельзя изменить из [SceneState](type-SceneState.md), к ним можно только получить доступ. Полезно для просмотра содержимого [PackedScene](type-PackedScene.md) без создания его экземпляра.
Этот класс нельзя создать напрямую, он извлекается для заданной сцены как результат `PackedScene.get_state`.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-87b6e42424a14d"></a>

### `get_base_scene_state() → SceneState`

[packed_scene.cpp, строка 1484](../source/scene/ce1be91d9fd714.html#f19)

Модификаторы `const`

Возвращает [SceneState](type-SceneState.md) сцены, от которой эта сцена наследует, или `null`, если она не наследует ни от одной сцены.

<a id="entry-edda42480e5e1c"></a>

### `get_connection_binds(idx: int) → Array`

[packed_scene.cpp, строка 2220](../source/scene/ce1be91d9fd714.html#f56)

Модификаторы `const`

Возвращает список связанных параметров для сигнала в `idx`.

<a id="entry-956b9bee948697"></a>

### `get_connection_count() → int`

[packed_scene.cpp, строка 2160](../source/scene/ce1be91d9fd714.html#f47)

Модификаторы `const`

Возвращает количество сигнальных соединений в сцене.
Аргумент `idx`, используемый для запроса метаданных соединения в других методах `get_connection_*` в интервале `[0, get_connection_count() - 1]`.

<a id="entry-c2f3b34a84b43d"></a>

### `get_connection_flags(idx: int) → int`

[packed_scene.cpp, строка 2210](../source/scene/ce1be91d9fd714.html#f54)

Модификаторы `const`

Возвращает флаги соединения для сигнала в `idx`. См. константы `Object.ConnectFlags`.

<a id="entry-277f33bcc058dc"></a>

### `get_connection_method(idx: int) → StringName`

[packed_scene.cpp, строка 2205](../source/scene/ce1be91d9fd714.html#f53)

Модификаторы `const`

Возвращает метод, подключенный к сигналу в `idx`.

<a id="entry-a0178c4f9f9601"></a>

### `get_connection_signal(idx: int) → StringName`

[packed_scene.cpp, строка 2173](../source/scene/ce1be91d9fd714.html#f49)

Модификаторы `const`

Возвращает имя сигнала в `idx`.

<a id="entry-31d9e66cb41bb3"></a>

### `get_connection_source(idx: int) → NodePath`

[packed_scene.cpp, строка 2164](../source/scene/ce1be91d9fd714.html#f48)

Модификаторы `const`

Возвращает путь к узлу, которому принадлежит сигнал в `idx`, относительно корневого узла.

<a id="entry-2db2f47c72bc85"></a>

### `get_connection_target(idx: int) → NodePath`

[packed_scene.cpp, строка 2178](../source/scene/ce1be91d9fd714.html#f50)

Модификаторы `const`

Возвращает путь к узлу, которому принадлежит метод, подключенный к сигналу в `idx`, относительно корневого узла.

<a id="entry-49b4a1534474de"></a>

### `get_connection_unbinds(idx: int) → int`

[packed_scene.cpp, строка 2215](../source/scene/ce1be91d9fd714.html#f55)

Модификаторы `const`

Возвращает количество несвязанных параметров для сигнала в `idx`.

<a id="entry-258fb26dca18f2"></a>

### `get_node_count() → int`

[packed_scene.cpp, строка 1884](../source/scene/ce1be91d9fd714.html#f28)

Модификаторы `const`

Возвращает количество узлов в сцене.
Аргумент `idx`, используемый для запроса данных узлов в других методах `get_node_*` в интервале `[0, get_node_count() - 1]`.

<a id="entry-9cb7d1c7ad1bef"></a>

### `get_node_groups(idx: int) → PackedStringArray`

[packed_scene.cpp, строка 1940](../source/scene/ce1be91d9fd714.html#f35)

Модификаторы `const`

Возвращает список имен групп, связанных с узлом в `idx`.

<a id="entry-b21a4b09624200"></a>

### `get_node_index(idx: int) → int`

[packed_scene.cpp, строка 1901](../source/scene/ce1be91d9fd714.html#f31)

Модификаторы `const`

Возвращает индекс узла, который является его позицией относительно его братьев и сестер. Это имеет значение и сохраняется в сценах только в случаях, когда новые узлы добавляются в инстанцированную или унаследованную сцену среди братьев и сестер из базовой сцены. Несмотря на название, этот индекс не связан с аргументом `idx`, используемым здесь и в других методах.

<a id="entry-f2bcf963ecab8d"></a>

### `get_node_instance(idx: int) → PackedScene`

[packed_scene.cpp, строка 1912](../source/scene/ce1be91d9fd714.html#f33)

Модификаторы `const`

Возвращает [PackedScene](type-PackedScene.md) для узла в `idx` (т. е. всю ветвь, начинающуюся с этого узла, с ее дочерними узлами и ресурсами), или `null`, если узел не является экземпляром.

<a id="entry-a9c0dd0c97c421"></a>

### `get_node_instance_placeholder(idx: int) → String`

[packed_scene.cpp, строка 1930](../source/scene/ce1be91d9fd714.html#f34)

Модификаторы `const`

Возвращает путь к представленному файлу сцены, если узел в `idx` является [InstancePlaceholder](type-InstancePlaceholder.md).

<a id="entry-5e53bad70567f8"></a>

### `get_node_name(idx: int) → StringName`

[packed_scene.cpp, строка 1896](../source/scene/ce1be91d9fd714.html#f30)

Модификаторы `const`

Возвращает имя узла в `idx`.

<a id="entry-8a7e7932699b8c"></a>

### `get_node_owner_path(idx: int) → NodePath`

[packed_scene.cpp, строка 2148](../source/scene/ce1be91d9fd714.html#f46)

Модификаторы `const`

Возвращает путь к владельцу узла по адресу `idx` относительно корневого узла.

<a id="entry-2ff0df17074262"></a>

### `get_node_path(idx: int, for_parent: bool = false) → NodePath`

[packed_scene.cpp, строка 2017](../source/scene/ce1be91d9fd714.html#f38)

Модификаторы `const`

Возвращает путь к узлу в `idx`.
Если `for_parent` равен `true`, вместо этого возвращается путь к родительскому узлу `idx`.

<a id="entry-3b9a991cbc7258"></a>

### `get_node_property_count(idx: int) → int`

[packed_scene.cpp, строка 2106](../source/scene/ce1be91d9fd714.html#f42)

Модификаторы `const`

Возвращает количество экспортированных или переопределенных свойств для узла в `idx`.
Аргумент `prop_idx`, используемый для запроса данных свойств узла в других методах `get_node_property_*` в интервале `[0, get_node_property_count() - 1]`.

<a id="entry-6a0435a952cbe8"></a>

### `get_node_property_name(idx: int, prop_idx: int) → StringName`

[packed_scene.cpp, строка 2111](../source/scene/ce1be91d9fd714.html#f43)

Модификаторы `const`

Возвращает имя свойства в `prop_idx` для узла в `idx`.

<a id="entry-a002b835c3507d"></a>

### `get_node_property_value(idx: int, prop_idx: int) → Variant`

[packed_scene.cpp, строка 2141](../source/scene/ce1be91d9fd714.html#f45)

Модификаторы `const`

Возвращает значение свойства в `prop_idx` для узла в `idx`.

<a id="entry-f5970dc52ee617"></a>

### `get_node_type(idx: int) → StringName`

[packed_scene.cpp, строка 1888](../source/scene/ce1be91d9fd714.html#f29)

Модификаторы `const`

Возвращает тип узла в `idx`.

<a id="entry-90c7e91e0e1e2a"></a>

### `get_path() → String`

[packed_scene.cpp, строка 1433](../source/scene/ce1be91d9fd714.html#f16)

Модификаторы `const`

Возвращает путь к ресурсу представленной [PackedScene](type-PackedScene.md).

<a id="entry-6eafd6780504fa"></a>

### `is_node_instance_placeholder(idx: int) → bool`

[packed_scene.cpp, строка 1906](../source/scene/ce1be91d9fd714.html#f32)

Модификаторы `const`

Возвращает `true`, если узел в `idx` является [InstancePlaceholder](type-InstancePlaceholder.md).

## Константы и перечисления

<a id="entry-2ac5163e18b97c"></a>

### `GEN_EDIT_STATE_DISABLED`

Значение `0` · Перечисление `GenEditState`

Если передано в `PackedScene.instantiate`, блокирует редактирование состояния сцены.

<a id="entry-794b09c97a84d1"></a>

### `GEN_EDIT_STATE_INSTANCE`

Значение `1` · Перечисление `GenEditState`

Если передано в `PackedScene.instantiate`, предоставляет унаследованные ресурсы сцены локальной сцене.
**Примечание:** Доступно только в сборках редактора.

<a id="entry-33448524532a4e"></a>

### `GEN_EDIT_STATE_MAIN`

Значение `2` · Перечисление `GenEditState`

Если передано в `PackedScene.instantiate`, предоставляет локальные ресурсы сцены локальной сцене. Только основная сцена должна получать основное состояние редактирования.
**Примечание:** Доступно только в сборках редактора.

<a id="entry-a2eac8c1de3521"></a>

### `GEN_EDIT_STATE_MAIN_INHERITED`

Значение `3` · Перечисление `GenEditState`

Если передано в `PackedScene.instantiate`, то это похоже на `GEN_EDIT_STATE_MAIN`, но для случая, когда сцена создается как основа для другой.
**Примечание:** Доступно только в сборках редактора.

## Реализация в исходниках

- [scene/resources/packed_scene.cpp](../source/scene/ce1be91d9fd714.html)
- [scene/resources/packed_scene.h](../source/scene/c6cd3349ed3a7e.html)
