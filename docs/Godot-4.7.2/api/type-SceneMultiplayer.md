# SceneMultiplayer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [MultiplayerAPI](type-MultiplayerAPI.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/multiplayer/doc_classes/SceneMultiplayer.xml)

Реализация API многопользовательской игры высокого уровня.

Этот класс является реализацией [MultiplayerAPI](type-MultiplayerAPI.md) по умолчанию, используемой для предоставления многопользовательских функций в Godot Engine.
Эта реализация поддерживает RPC через `Node.rpc` и `Node.rpc_id` и требует, чтобы `MultiplayerAPI.rpc` был передан в [Node](type-Node.md) (для других типов объектов это не сработает).
Эта реализация дополнительно обеспечивает репликацию [SceneTree](type-SceneTree.md) через узлы [MultiplayerSpawner](type-MultiplayerSpawner.md) и [MultiplayerSynchronizer](type-MultiplayerSynchronizer.md), а также ресурс [SceneReplicationConfig](type-SceneReplicationConfig.md).
**Примечание:** Протокол API многопользовательской игры высокого уровня является деталью реализации и не предназначен для использования серверами, отличными от Godot. Он может измениться без уведомления.
**Примечание:** При экспорте в Android обязательно включите разрешение `INTERNET` в предустановке экспорта Android перед экспортом проекта или использованием развертывания в один клик. В противном случае Android будет блокировать любые виды сетевого взаимодействия.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[scene_multiplayer.cpp, строка 169](../source/modules/27b2491fd4add9.html#f3)

Очищает текущее состояние сети SceneMultiplayer (вызывать эту функцию следует только в том случае, если вы точно знаете, что делаете).

<a id="entry-134be2ab3e4306"></a>

### `complete_auth(id: int) → int`

[scene_multiplayer.cpp, строка 478](../source/modules/27b2491fd4add9.html#f18)

Перечисление результата `Error`

Отметьте шаг аутентификации как завершенный для удаленного однорангового узла, идентифицированного `id`. Сигнал `MultiplayerAPI.peer_connected` будет отправлен для этого однорангового узла, как только удаленная сторона также завершит аутентификацию. Дальнейшие сообщения об аутентификации от этого однорангового узла не ожидаются.
Если одноранговый узел отключается до завершения аутентификации из-за проблем с сетью, истечения `auth_timeout` или ручного вызова `disconnect_peer`, вместо `MultiplayerAPI.peer_disconnected` будет отправлен сигнал `peer_authentication_failed`.

<a id="entry-1a2fb914e1805f"></a>

### `disconnect_peer(id: int) → void`

[scene_multiplayer.cpp, строка 429](../source/modules/27b2491fd4add9.html#f15)

Отключает одноранговый узел, идентифицированный `id`, удаляя его из списка подключенных одноранговых узлов и закрывая базовое соединение с ним.

<a id="entry-06b861abb23984"></a>

### `get_authenticating_peers() → PackedInt32Array`

Возвращает идентификаторы участников, которые в данный момент пытаются пройти аутентификацию с помощью этого [MultiplayerAPI](type-MultiplayerAPI.md).

<a id="entry-59fbc16828679f"></a>

### `send_auth(id: int, data: PackedByteArray) → int`

[scene_multiplayer.cpp, строка 457](../source/modules/27b2491fd4add9.html#f17)

Перечисление результата `Error`

Отправляет указанные `data` удаленному пиру, идентифицированному `id`, как часть сообщения аутентификации. Это может использоваться для аутентификации пиров и управления тем, когда выдается `MultiplayerAPI.peer_connected` (и удаленный пир принимается как один из подключенных пиров).

<a id="entry-f4203ee82200e6"></a>

### `send_bytes(bytes: PackedByteArray, id: int = 0, mode: int = 2, channel: int = 0) → int`

[scene_multiplayer.cpp, строка 439](../source/modules/27b2491fd4add9.html#f16)

Перечисление результата `Error`

Аргумент `mode` · Перечисление `MultiplayerPeer.TransferMode`

Отправляет заданные необработанные `bytes` определенному пиру, идентифицированному `id` (см. `MultiplayerPeer.set_target_peer`). Идентификатор по умолчанию — `0`, т.е. транслируется всем пирам.

## Свойства

<a id="entry-76d940766e157d"></a>

### `allow_object_decoding`

Тип `bool` · Запись `set_allow_object_decoding` · Чтение `is_object_decoding_allowed` · По умолчанию `false`

Если `true`, MultiplayerAPI разрешит кодирование и декодирование объекта во время RPC.
**Предупреждение:** Десериализованные объекты могут содержать код, который выполняется. Не используйте эту опцию, если сериализованный объект поступает из ненадежных источников, чтобы избежать потенциальной угрозы безопасности, такой как удаленное выполнение кода.

<a id="entry-25936465d0ca75"></a>

### `auth_callback`

Тип `Callable` · Запись `set_auth_callback` · Чтение `get_auth_callback` · По умолчанию `Callable()`

Обратный вызов, выполняемый при получении данных аутентификации, отправленных через `send_auth`. Если [Callable](type-Callable.md) пуст (по умолчанию), одноранговые узлы будут автоматически приняты, как только они подключатся.

<a id="entry-90efe065897245"></a>

### `auth_timeout`

Тип `float` · Запись `set_auth_timeout` · Чтение `get_auth_timeout` · По умолчанию `3.0`

Если установлено значение больше `0.0`, максимальная продолжительность в секундах, в течение которой одноранговые узлы могут оставаться в состоянии аутентификации, после чего аутентификация автоматически провалится. См. сигналы `peer_authenticating` и `peer_authentication_failed`.

<a id="entry-e110518e1acca0"></a>

### `max_delta_packet_size`

Тип `int` · Запись `set_max_delta_packet_size` · Чтение `get_max_delta_packet_size` · По умолчанию `65535`

Максимальный размер каждого дельта-пакета. Более высокие значения увеличивают вероятность получения полных обновлений в одном кадре, но также и вероятность перегрузки сети (более высокая задержка, отключения). См. [MultiplayerSynchronizer](type-MultiplayerSynchronizer.md).

<a id="entry-b5e122016037fe"></a>

### `max_sync_packet_size`

Тип `int` · Запись `set_max_sync_packet_size` · Чтение `get_max_sync_packet_size` · По умолчанию `1350`

Максимальный размер каждого пакета синхронизации. Более высокие значения увеличивают вероятность получения полных обновлений в одном кадре, но также и вероятность потери пакетов. См. [MultiplayerSynchronizer](type-MultiplayerSynchronizer.md).

<a id="entry-3e9339f67f044a"></a>

### `refuse_new_connections`

Тип `bool` · Запись `set_refuse_new_connections` · Чтение `is_refusing_new_connections` · По умолчанию `false`

Если `true`, `MultiplayerAPI.multiplayer_peer` MultiplayerAPI отклоняет новые входящие соединения.

<a id="entry-14f7f3103a5081"></a>

### `root_path`

Тип `NodePath` · Запись `set_root_path` · Чтение `get_root_path` · По умолчанию `NodePath("")`

Корневой путь для использования для RPC-ов и репликации. Вместо абсолютного пути будет использоваться относительный путь для поиска узла, на котором должен быть выполнен RPC. 
Это фактически позволяет иметь разные ветви дерева сцены, которые будут управляться разными MultiplayerAPI, что позволяет, например, запускать как клиент, так и сервер в одной сцене.

<a id="entry-486ef76e6aba12"></a>

### `server_relay`

Тип `bool` · Запись `set_server_relay_enabled` · Чтение `is_server_relay_enabled` · По умолчанию `true`

Включить или отключить функцию сервера, которая уведомляет клиентов о подключении/отключении других пиров и ретранслирует сообщения между ними. Если эта опция `false`, клиенты не будут автоматически уведомляться о других пирах и не смогут отправлять им пакеты через сервер.
**Примечание:** Изменение этой опции при подключенных других пирах может привести к неожиданному поведению.
**Примечание:** Поддержка этой функции может зависеть от текущей конфигурации [MultiplayerPeer](type-MultiplayerPeer.md). См. `MultiplayerPeer.is_server_relay_supported`.

## Сигналы

<a id="entry-9a236a241e6a99"></a>

### `peer_authenticating(id: int)`

Выдается, когда `MultiplayerAPI.multiplayer_peer` этого MultiplayerAPI подключается к новому одноранговому узлу и установлен допустимый `auth_callback`. В этом случае `MultiplayerAPI.peer_connected` не будет выдан, пока не будет вызван `complete_auth` с заданным одноранговым узлом `id`. В этом состоянии одноранговый узел не будет включен в список, возвращаемый `MultiplayerAPI.get_peers` (но в тот, который возвращается `get_authenticating_peers`), и будут отправлены или получены только данные аутентификации. См. `send_auth` для отправки данных аутентификации.

<a id="entry-ebb078d7ac4e24"></a>

### `peer_authentication_failed(id: int)`

Выдается, когда `MultiplayerAPI.multiplayer_peer` этого MultiplayerAPI отключается от однорангового узла, для которого аутентификация еще не завершена. См. `peer_authenticating`.

<a id="entry-fdb8107742ce8b"></a>

### `peer_packet(id: int, packet: PackedByteArray)`

Вызывается, когда `MultiplayerAPI.multiplayer_peer` этого MultiplayerAPI получает `packet` с пользовательскими данными (см. `send_bytes`). ID — это идентификатор однорангового узла, отправившего пакет.

## Дополнительные методы в дампе Windows

<a id="entry-90ae78046ee64c"></a>

### `set_root_path(path: NodePath) → void`

[scene_multiplayer.cpp, строка 179](../source/modules/27b2491fd4add9.html#f4)

Записывает значение свойства `root_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0091c24124e5ce"></a>

### `get_root_path() → NodePath`

[scene_multiplayer.cpp, строка 184](../source/modules/27b2491fd4add9.html#f5)

Возвращает значение свойства `root_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4b3b023147b430"></a>

### `set_auth_callback(callback: Callable) → void`

[scene_multiplayer.cpp, строка 500](../source/modules/27b2491fd4add9.html#f19)

Записывает значение свойства `auth_callback`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-08b7e188c2acd6"></a>

### `get_auth_callback() → Callable`

[scene_multiplayer.cpp, строка 504](../source/modules/27b2491fd4add9.html#f20)

Возвращает значение свойства `auth_callback`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-379032140c5a83"></a>

### `set_auth_timeout(timeout: float) → void`

[scene_multiplayer.cpp, строка 508](../source/modules/27b2491fd4add9.html#f21)

Записывает значение свойства `auth_timeout`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-95038b4abd818b"></a>

### `get_auth_timeout() → float`

[scene_multiplayer.cpp, строка 513](../source/modules/27b2491fd4add9.html#f22)

Возвращает значение свойства `auth_timeout`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b050d086506df6"></a>

### `set_refuse_new_connections(refuse: bool) → void`

[scene_multiplayer.cpp, строка 535](../source/modules/27b2491fd4add9.html#f25)

Записывает значение свойства `refuse_new_connections`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f7486af4535a2c"></a>

### `is_refusing_new_connections() → bool`

[scene_multiplayer.cpp, строка 540](../source/modules/27b2491fd4add9.html#f26)

Возвращает значение свойства `refuse_new_connections`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-548e7180d26522"></a>

### `set_allow_object_decoding(enable: bool) → void`

[scene_multiplayer.cpp, строка 566](../source/modules/27b2491fd4add9.html#f29)

Записывает значение свойства `allow_object_decoding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-80fa035db27b65"></a>

### `is_object_decoding_allowed() → bool`

[scene_multiplayer.cpp, строка 570](../source/modules/27b2491fd4add9.html#f30)

Возвращает значение свойства `allow_object_decoding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e183e9b2b4f6a6"></a>

### `set_server_relay_enabled(enabled: bool) → void`

[scene_multiplayer.cpp, строка 614](../source/modules/27b2491fd4add9.html#f35)

Записывает значение свойства `server_relay`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e4a66b34535f5e"></a>

### `is_server_relay_enabled() → bool`

[scene_multiplayer.cpp, строка 618](../source/modules/27b2491fd4add9.html#f36)

Возвращает значение свойства `server_relay`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3d98ee9342fd66"></a>

### `get_max_sync_packet_size() → int`

[scene_multiplayer.cpp, строка 626](../source/modules/27b2491fd4add9.html#f38)

Возвращает значение свойства `max_sync_packet_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b3ec1f38009bc9"></a>

### `set_max_sync_packet_size(size: int) → void`

[scene_multiplayer.cpp, строка 622](../source/modules/27b2491fd4add9.html#f37)

Записывает значение свойства `max_sync_packet_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-82e750b0247f0b"></a>

### `get_max_delta_packet_size() → int`

[scene_multiplayer.cpp, строка 634](../source/modules/27b2491fd4add9.html#f40)

Возвращает значение свойства `max_delta_packet_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7a6503e3df5001"></a>

### `set_max_delta_packet_size(size: int) → void`

[scene_multiplayer.cpp, строка 630](../source/modules/27b2491fd4add9.html#f39)

Записывает значение свойства `max_delta_packet_size`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/multiplayer/scene_multiplayer.cpp](../source/modules/27b2491fd4add9.html)
- [modules/multiplayer/scene_multiplayer.h](../source/modules/130bcd6baed6c1.html)
