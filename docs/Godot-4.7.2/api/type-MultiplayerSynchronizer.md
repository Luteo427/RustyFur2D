# MultiplayerSynchronizer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/multiplayer/doc_classes/MultiplayerSynchronizer.xml)

Синхронизирует свойства многопользовательского центра с удаленными узлами.

По умолчанию [MultiplayerSynchronizer](type-MultiplayerSynchronizer.md) синхронизирует настроенные свойства со всеми одноранговыми узлами.
Видимость может обрабатываться напрямую с помощью `set_visibility_for` или по мере необходимости с помощью `add_visibility_filter` и `update_visibility`.
[MultiplayerSpawner](type-MultiplayerSpawner.md)-ы будут обрабатывать узлы в соответствии с видимостью синхронизаторов, пока узел в `root_path` был создан одним из них.
Внутренне [MultiplayerSynchronizer](type-MultiplayerSynchronizer.md) использует `MultiplayerAPI.object_configuration_add` для уведомления о начале синхронизации, передавая [Node](type-Node.md) в `root_path` как `object` и себя как `configuration`, и использует `MultiplayerAPI.object_configuration_remove` для уведомления о завершении синхронизации аналогичным образом.
**Примечание:** Синхронизация не поддерживается для свойств типа [Object](type-Object.md), таких как [Resource](type-Resource.md). Свойства, которые являются уникальными для каждого однорангового узла, такие как идентификаторы экземпляров [Object](type-Object.md) (см. `Object.get_instance_id`) или [RID](type-RID.md), также не будут работать при синхронизации.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-d7c0d5ce825b97"></a>

### `add_visibility_filter(filter: Callable) → void`

[multiplayer_synchronizer.cpp, строка 211](../source/modules/8a47ce3353e4e4.html#f16)

Добавляет фильтр видимости пиров для этого синхронизатора.
`filter` должен принимать идентификатор пиров [int](type-int.md) и возвращать [bool](type-bool.md).

<a id="entry-3f988b6857edf8"></a>

### `get_visibility_for(peer: int) → bool`

[multiplayer_synchronizer.cpp, строка 233](../source/modules/8a47ce3353e4e4.html#f19)

Модификаторы `const`

Запрашивает текущую видимость для однорангового узла `peer`.

<a id="entry-5ffda605dda295"></a>

### `remove_visibility_filter(filter: Callable) → void`

[multiplayer_synchronizer.cpp, строка 216](../source/modules/8a47ce3353e4e4.html#f17)

Удаляет фильтр видимости одноранговых узлов из этого синхронизатора.

<a id="entry-b64a0146ab3933"></a>

### `set_visibility_for(peer: int, visible: bool) → void`

[multiplayer_synchronizer.cpp, строка 221](../source/modules/8a47ce3353e4e4.html#f18)

Устанавливает видимость `peer` на `visible`. Если `peer` равен `0`, вместо этого будет обновлено значение `public_visibility`.

<a id="entry-a0de2676a370e4"></a>

### `update_visibility(for_peer: int = 0) → void`

[multiplayer_synchronizer.cpp, строка 339](../source/modules/8a47ce3353e4e4.html#f30)

Обновляет видимость `for_peer` в соответствии с фильтрами видимости. Если `for_peer` равен `0` (по умолчанию), обновляются видимости всех пиров.

## Свойства

<a id="entry-23986d8aedefe2"></a>

### `delta_interval`

Тип `float` · Запись `set_delta_interval` · Чтение `get_delta_interval` · По умолчанию `0.0`

Временной интервал между дельта-синхронизациями. Используется, когда репликация установлена на `SceneReplicationConfig.REPLICATION_MODE_ON_CHANGE`. Если установлено на `0.0` (по умолчанию), дельта-синхронизации происходят каждый кадр сетевого процесса.

<a id="entry-c7f31cd469b4ac"></a>

### `public_visibility`

Тип `bool` · Запись `set_visibility_public` · Чтение `is_visibility_public` · По умолчанию `true`

Должна ли синхронизация быть видимой для всех одноранговых узлов по умолчанию. Смотрите `set_visibility_for` и `add_visibility_filter` для способов настройки детальных параметров видимости.

<a id="entry-00be6238a455d0"></a>

### `replication_config`

Тип `SceneReplicationConfig` · Запись `set_replication_config` · Чтение `get_replication_config`

Ресурс, содержащий свойства для синхронизации.

<a id="entry-62f3a713a25f99"></a>

### `replication_interval`

Тип `float` · Запись `set_replication_interval` · Чтение `get_replication_interval` · По умолчанию `0.0`

Временной интервал между синхронизациями. Используется, когда репликация установлена на `SceneReplicationConfig.REPLICATION_MODE_ALWAYS`. Если установлено на `0.0` (по умолчанию), синхронизация происходит каждый кадр сетевого процесса.

<a id="entry-14f7f3103a5081"></a>

### `root_path`

Тип `NodePath` · Запись `set_root_path` · Чтение `get_root_path` · По умолчанию `NodePath("..")`

Путь узла, к которому относятся реплицированные свойства.
Если `root_path` был создан [MultiplayerSpawner](type-MultiplayerSpawner.md), узел также будет создан и удален на основе параметров видимости этого синхронизатора.

<a id="entry-418581ca3b63a4"></a>

### `visibility_update_mode`

Тип `int` · Запись `set_visibility_update_mode` · Чтение `get_visibility_update_mode` · Перечисление `MultiplayerSynchronizer.VisibilityUpdateMode` · По умолчанию `0`

Указывает, когда обновляются фильтры видимости.

## Сигналы

<a id="entry-c08bcb1bee5047"></a>

### `delta_synchronized()`

Вызывается, когда синхронизатор получает новое состояние дельта-синхронизации после обновления свойств.

<a id="entry-43b60fc1de3c35"></a>

### `synchronized()`

Выдается, когда синхронизатор получает новое состояние синхронизации после обновления свойств.

<a id="entry-45f84e87e9d28e"></a>

### `visibility_changed(for_peer: int)`

Выдается при обновлении видимости `for_peer`. См. `update_visibility`.

## Константы и перечисления

<a id="entry-4006c5ac0b5d97"></a>

### `VISIBILITY_PROCESS_IDLE`

Значение `0` · Перечисление `VisibilityUpdateMode`

Фильтры видимости обновляются во время кадров процесса (см. `Node.NOTIFICATION_INTERNAL_PROCESS`).

<a id="entry-c5ebbd4773534d"></a>

### `VISIBILITY_PROCESS_PHYSICS`

Значение `1` · Перечисление `VisibilityUpdateMode`

Фильтры видимости обновляются во время физических кадров (см. `Node.NOTIFICATION_INTERNAL_PHYSICS_PROCESS`).

<a id="entry-3bb54f73364780"></a>

### `VISIBILITY_PROCESS_NONE`

Значение `2` · Перечисление `VisibilityUpdateMode`

Фильтры видимости не обновляются автоматически и должны обновляться вручную путем вызова `update_visibility`.

## Дополнительные методы в дампе Windows

<a id="entry-90ae78046ee64c"></a>

### `set_root_path(path: NodePath) → void`

[multiplayer_synchronizer.cpp, строка 351](../source/modules/8a47ce3353e4e4.html#f31)

Записывает значение свойства `root_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0091c24124e5ce"></a>

### `get_root_path() → NodePath`

[multiplayer_synchronizer.cpp, строка 361](../source/modules/8a47ce3353e4e4.html#f32)

Возвращает значение свойства `root_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-75a72bd0b081a7"></a>

### `set_replication_interval(milliseconds: float) → void`

[multiplayer_synchronizer.cpp, строка 313](../source/modules/8a47ce3353e4e4.html#f24)

Записывает значение свойства `replication_interval`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3e2f40c833ec4b"></a>

### `get_replication_interval() → float`

[multiplayer_synchronizer.cpp, строка 318](../source/modules/8a47ce3353e4e4.html#f25)

Возвращает значение свойства `replication_interval`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-81f3912efb8d20"></a>

### `set_delta_interval(milliseconds: float) → void`

[multiplayer_synchronizer.cpp, строка 322](../source/modules/8a47ce3353e4e4.html#f26)

Записывает значение свойства `delta_interval`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-144a0ce7b97003"></a>

### `get_delta_interval() → float`

[multiplayer_synchronizer.cpp, строка 327](../source/modules/8a47ce3353e4e4.html#f27)

Возвращает значение свойства `delta_interval`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d38c6fe59f1033"></a>

### `set_replication_config(config: SceneReplicationConfig) → void`

[multiplayer_synchronizer.cpp, строка 331](../source/modules/8a47ce3353e4e4.html#f28)

Записывает значение свойства `replication_config`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f92108bb4715e"></a>

### `get_replication_config() → SceneReplicationConfig`

[multiplayer_synchronizer.cpp, строка 335](../source/modules/8a47ce3353e4e4.html#f29)

Возвращает значение свойства `replication_config`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-af34ff6150f5f2"></a>

### `set_visibility_update_mode(mode: enum::MultiplayerSynchronizer.VisibilityUpdateMode) → void`

[multiplayer_synchronizer.cpp, строка 237](../source/modules/8a47ce3353e4e4.html#f20)

Записывает значение свойства `visibility_update_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fc2dccf42a6de9"></a>

### `get_visibility_update_mode() → enum::MultiplayerSynchronizer.VisibilityUpdateMode`

[multiplayer_synchronizer.cpp, строка 242](../source/modules/8a47ce3353e4e4.html#f21)

Возвращает значение свойства `visibility_update_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b1f73848cfb38b"></a>

### `set_visibility_public(visible: bool) → void`

[multiplayer_synchronizer.cpp, строка 190](../source/modules/8a47ce3353e4e4.html#f14)

Записывает значение свойства `public_visibility`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4ee877962f84eb"></a>

### `is_visibility_public() → bool`

[multiplayer_synchronizer.cpp, строка 186](../source/modules/8a47ce3353e4e4.html#f13)

Возвращает значение свойства `public_visibility`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/multiplayer/multiplayer_synchronizer.cpp](../source/modules/8a47ce3353e4e4.html)
