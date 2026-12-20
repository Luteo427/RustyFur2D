# SceneReplicationConfig

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/multiplayer/doc_classes/SceneReplicationConfig.xml)

Конфигурация свойств для синхронизации с [MultiplayerSynchronizer](type-MultiplayerSynchronizer.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-fda17903538858"></a>

### `add_property(path: NodePath, index: int = -1) → void`

[scene_replication_config.cpp, строка 121](../source/modules/b619967354dbea.html#f5)

Добавляет свойство, идентифицированное указанным `path`, в список синхронизируемых свойств, при необходимости передавая `index`.
**Примечание:** Подробную информацию об ограничениях и запретах на синхронизацию свойств см. в [MultiplayerSynchronizer](type-MultiplayerSynchronizer.md).

<a id="entry-340150b7d5767d"></a>

### `get_properties() → NodePath[]`

[scene_replication_config.cpp, строка 113](../source/modules/b619967354dbea.html#f4)

Модификаторы `const`

Возвращает список синхронизированных свойств [NodePath](type-NodePath.md).

<a id="entry-f154c523aea5f4"></a>

### `has_property(path: NodePath) → bool`

[scene_replication_config.cpp, строка 148](../source/modules/b619967354dbea.html#f7)

Модификаторы `const`

Возвращает `true`, если указанный `path` настроен для синхронизации.

<a id="entry-085c5929b51599"></a>

### `property_get_index(path: NodePath) → int`

[scene_replication_config.cpp, строка 157](../source/modules/b619967354dbea.html#f8)

Модификаторы `const`

Находит индекс указанного `path`.

<a id="entry-b4a7ec048d0e19"></a>

### `property_get_replication_mode(path: NodePath) → int`

[scene_replication_config.cpp, строка 211](../source/modules/b619967354dbea.html#f15)

Перечисление результата `SceneReplicationConfig.ReplicationMode`

Возвращает режим репликации для свойства, идентифицированного указанным `path`.

<a id="entry-744e7df87a6eda"></a>

### `property_get_spawn(path: NodePath) → bool`

[scene_replication_config.cpp, строка 167](../source/modules/b619967354dbea.html#f9)

Возвращает `true`, если свойство, идентифицированное указанным `path`, настроено на синхронизацию при появлении.

<a id="entry-eabbcb0149f751"></a>

### `property_get_sync(path: NodePath) → bool`

[scene_replication_config.cpp, строка 183](../source/modules/b619967354dbea.html#f11)

Возвращает `true`, если свойство, идентифицированное указанным `path`, настроено на синхронизацию в процессе.

**deprecated** Вместо этого используйте `property_get_replication_mode`.

<a id="entry-480b7136fd733a"></a>

### `property_get_watch(path: NodePath) → bool`

[scene_replication_config.cpp, строка 197](../source/modules/b619967354dbea.html#f13)

Возвращает `true`, если свойство, идентифицированное указанным `path`, настроено на надежную синхронизацию при обнаружении изменений в процессе.

**deprecated** Вместо этого используйте `property_get_replication_mode`.

<a id="entry-ec811e11ad60ff"></a>

### `property_set_replication_mode(path: NodePath, mode: int) → void`

[scene_replication_config.cpp, строка 217](../source/modules/b619967354dbea.html#f16)

Аргумент `mode` · Перечисление `SceneReplicationConfig.ReplicationMode`

Устанавливает режим синхронизации для свойства, идентифицированного указанным `path`.

<a id="entry-bfa86e31b4be8a"></a>

### `property_set_spawn(path: NodePath, enabled: bool) → void`

[scene_replication_config.cpp, строка 173](../source/modules/b619967354dbea.html#f10)

Устанавливает, настроено ли свойство, идентифицированное указанным `path`, на синхронизацию при появлении.

<a id="entry-cf4d3cb35e828c"></a>

### `property_set_sync(path: NodePath, enabled: bool) → void`

[scene_replication_config.cpp, строка 189](../source/modules/b619967354dbea.html#f12)

Устанавливает, настроено ли свойство, идентифицированное указанным `path`, для синхронизации в процессе.

**deprecated** Вместо этого используйте `property_set_replication_mode` с `REPLICATION_MODE_ALWAYS`.

<a id="entry-8d5de2121b6d14"></a>

### `property_set_watch(path: NodePath, enabled: bool) → void`

[scene_replication_config.cpp, строка 203](../source/modules/b619967354dbea.html#f14)

Устанавливает, настроено ли свойство, идентифицированное указанным `path`, для надежной синхронизации при обнаружении изменений в процессе.

**deprecated** Вместо этого используйте `property_set_replication_mode` с `REPLICATION_MODE_ON_CHANGE`.

<a id="entry-004f9472c5bd67"></a>

### `remove_property(path: NodePath) → void`

[scene_replication_config.cpp, строка 143](../source/modules/b619967354dbea.html#f6)

Удаляет свойство, идентифицированное указанным `path`, из конфигурации.

## Константы и перечисления

<a id="entry-2e7d2bbb0160be"></a>

### `REPLICATION_MODE_NEVER`

Значение `0` · Перечисление `ReplicationMode`

Не синхронизируйте данное свойство.

<a id="entry-c6aabeda06da6c"></a>

### `REPLICATION_MODE_ALWAYS`

Значение `1` · Перечисление `ReplicationMode`

Повторите заданное свойство в процессе, постоянно отправляя обновления, используя ненадежный режим передачи.

<a id="entry-c4d5ebedc72fea"></a>

### `REPLICATION_MODE_ON_CHANGE`

Значение `2` · Перечисление `ReplicationMode`

Реплицируйте заданное свойство в процессе, отправляя обновления с использованием надежного режима передачи при изменении его значения.

## Реализация в исходниках

- [modules/multiplayer/scene_replication_config.cpp](../source/modules/b619967354dbea.html)
- [modules/multiplayer/scene_replication_config.h](../source/modules/6fff943d3113b4.html)
