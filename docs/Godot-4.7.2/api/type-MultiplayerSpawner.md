# MultiplayerSpawner

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/multiplayer/doc_classes/MultiplayerSpawner.xml)

Автоматически копирует создаваемые узлы из центра в другие многопользовательские игры.

Сцены, которые можно создавать, можно настроить в редакторе или через код (см. `add_spawnable_scene`).
Также поддерживает создание пользовательских узлов через `spawn`, вызывая `spawn_function` на всех одноранговых узлах.
Внутри себя [MultiplayerSpawner](type-MultiplayerSpawner.md) использует `MultiplayerAPI.object_configuration_add` для уведомления о создании, передавая созданный узел как `object` и себя как `configuration`, и `MultiplayerAPI.object_configuration_remove` для уведомления об удалении аналогичным образом.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-2a13cc8283bec0"></a>

### `add_spawnable_scene(path: String) → void`

[multiplayer_spawner.cpp, строка 100](../source/modules/042dd29008f444.html#f4)

Добавляет путь к сцене к сценам, которые можно создавать, автоматически реплицируя его из многопользовательского режима на другие узлы при добавлении в качестве дочерних элементов узла, на который указывает `spawn_path`.

<a id="entry-ec756f685435df"></a>

### `clear_spawnable_scenes() → void`

[multiplayer_spawner.cpp, строка 127](../source/modules/042dd29008f444.html#f7)

Очищает все создаваемые сцены. Не удаляет существующие экземпляры на удаленных пирах.

<a id="entry-77dd7317e56fb7"></a>

### `get_spawnable_scene(index: int) → String`

[multiplayer_spawner.cpp, строка 122](../source/modules/042dd29008f444.html#f6)

Модификаторы `const`

Возвращает путь к создаваемой сцене по индексу.

<a id="entry-0de40c062d4456"></a>

### `get_spawnable_scene_count() → int`

[multiplayer_spawner.cpp, строка 118](../source/modules/042dd29008f444.html#f5)

Модификаторы `const`

Возвращает количество путей создания сцен.

<a id="entry-519e498c6f7ac6"></a>

### `spawn(data: Variant = null) → Node`

[multiplayer_spawner.cpp, строка 322](../source/modules/042dd29008f444.html#f24)

Запрашивает пользовательский спавн, с `data`, переданным в `spawn_function` на всех пирах. Возвращает локально созданный экземпляр узла, уже находящийся внутри дерева сцены и добавленный как дочерний узел узла, на который указывает `spawn_path`.
**Примечание:** Создаваемые сцены создаются автоматически. `spawn` необходим только для пользовательских спавнов.

## Свойства

<a id="entry-9e6a38325315ee"></a>

### `spawn_function`

Тип `Callable` · Запись `set_spawn_function` · Чтение `get_spawn_function`

Метод вызывается для всех пиров, когда уполномоченный запросил пользовательский `spawn`. Получит параметр `data` и должен вернуть [Node](type-Node.md), которого нет в дереве сцены.
**Примечание:** Возвращаемый узел **не**должен быть добавлен в сцену с помощью `Node.add_child`. Это делается автоматически.

<a id="entry-8d9a0f4ab7a48d"></a>

### `spawn_limit`

Тип `int` · Запись `set_spawn_limit` · Чтение `get_spawn_limit` · По умолчанию `0`

Максимальное количество узлов, которые может создать этот спавнер. Включает как сцены, которые можно создать, так и пользовательские спавны.
Если установлено значение `0` (по умолчанию), ограничений нет.

<a id="entry-1791cac0c15c96"></a>

### `spawn_path`

Тип `NodePath` · Запись `set_spawn_path` · Чтение `get_spawn_path` · По умолчанию `NodePath("")`

Путь к корневому элементу spawn. Сцены spawnable, которые добавляются как прямые потомки, реплицируются на другие одноранговые элементы.

## Сигналы

<a id="entry-22e926cc56c9f3"></a>

### `despawned(node: Node)`

Вызывается, когда спавнящаяся сцена или пользовательский спавн были удалены многопользовательским управлением. Вызывается только на удаленных пирах.

<a id="entry-577e9e38aea3ec"></a>

### `spawned(node: Node)`

Вызывается, когда спавнящаяся сцена или пользовательский спавн были созданы многопользовательским органом. Вызывается только на удаленных пирах.

## Дополнительные методы в дампе Windows

<a id="entry-d4c8cae4208c0b"></a>

### `get_spawn_path() → NodePath`

[multiplayer_spawner.cpp, строка 248](../source/modules/042dd29008f444.html#f14)

Возвращает значение свойства `spawn_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ff7b7e36992c1c"></a>

### `set_spawn_path(path: NodePath) → void`

[multiplayer_spawner.cpp, строка 252](../source/modules/042dd29008f444.html#f15)

Записывает значение свойства `spawn_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-65b05cbdc454bc"></a>

### `get_spawn_limit() → int`

[multiplayer_spawner.h, строка 103](../source/modules/c4b87c0a3907f7.html#f3)

Возвращает значение свойства `spawn_limit`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-20dcfa55c21b9d"></a>

### `set_spawn_limit(limit: int) → void`

[multiplayer_spawner.h, строка 104](../source/modules/c4b87c0a3907f7.html#f4)

Записывает значение свойства `spawn_limit`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8491aab0f6c428"></a>

### `get_spawn_function() → Callable`

[multiplayer_spawner.h, строка 106](../source/modules/c4b87c0a3907f7.html#f6)

Возвращает значение свойства `spawn_function`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-10e8dc542e1335"></a>

### `set_spawn_function(spawn_function: Callable) → void`

[multiplayer_spawner.h, строка 105](../source/modules/c4b87c0a3907f7.html#f5)

Записывает значение свойства `spawn_function`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/multiplayer/multiplayer_spawner.cpp](../source/modules/042dd29008f444.html)
- [modules/multiplayer/multiplayer_spawner.h](../source/modules/c4b87c0a3907f7.html)
