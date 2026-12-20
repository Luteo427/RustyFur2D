# MultiplayerAPI

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MultiplayerAPI.xml)

Высокоуровневый многопользовательский API-интерфейс.

Базовый класс для высокоуровневых реализаций многопользовательского API. См. также [MultiplayerPeer](type-MultiplayerPeer.md).
По умолчанию [SceneTree](type-SceneTree.md) имеет ссылку на реализацию этого класса и использует ее для предоставления многопользовательских возможностей (т. е. RPC) по всей сцене.
Можно переопределить экземпляр MultiplayerAPI, используемый определенными ветвями дерева, вызвав метод `SceneTree.set_multiplayer`, что фактически позволяет запускать как клиент, так и сервер в одной сцене.
Также можно расширить или заменить реализацию по умолчанию с помощью скриптов или собственных расширений. См. [MultiplayerAPIExtension](type-MultiplayerAPIExtension.md) для получения подробной информации о расширениях, [SceneMultiplayer](type-SceneMultiplayer.md) для получения подробной информации о реализации по умолчанию.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-15a856a8c926f7"></a>

### `create_default_interface() → MultiplayerAPI`

[multiplayer_api.cpp, строка 47](../source/scene/f4b4881dfd0ad2.html#f2)

Модификаторы `static`

Возвращает новый экземпляр MultiplayerAPI по умолчанию.

<a id="entry-93e8b82af8d37f"></a>

### `get_default_interface() → StringName`

[multiplayer_api.cpp, строка 43](../source/scene/f4b4881dfd0ad2.html#f1)

Модификаторы `static`

Возвращает имя класса реализации MultiplayerAPI по умолчанию. Обычно это `"SceneMultiplayer"`, когда доступен [SceneMultiplayer](type-SceneMultiplayer.md). См. `set_default_interface`.

<a id="entry-b57a4aae254af0"></a>

### `get_peers() → PackedInt32Array`

Возвращает идентификаторы всех подключенных одноранговых узлов этого MultiplayerAPI `multiplayer_peer`.

<a id="entry-6ab752b6ecc221"></a>

### `get_remote_sender_id() → int`

Возвращает идентификатор однорангового узла отправителя для RPC, который в данный момент выполняется.
**Примечание:** Этот метод возвращает `0` при вызове вне RPC. Таким образом, исходный идентификатор однорангового узла может быть утерян, если выполнение кода задерживается (например, с ключевым словом `await` GDScript).

<a id="entry-718f233a75a571"></a>

### `get_unique_id() → int`

Возвращает уникальный идентификатор однорангового узла `multiplayer_peer` этого MultiplayerAPI.

<a id="entry-9a45825f32aef9"></a>

### `has_multiplayer_peer() → bool`

[multiplayer_api.h, строка 74](../source/scene/6e5f0a9f9a54cf.html#f0)

Возвращает `true`, если установлен `multiplayer_peer`.

<a id="entry-ff9ad590e3f9e5"></a>

### `is_server() → bool`

[multiplayer_api.h, строка 75](../source/scene/6e5f0a9f9a54cf.html#f1)

Возвращает `true`, если `multiplayer_peer` этого MultiplayerAPI действителен и находится в режиме сервера (прослушивает соединения).

<a id="entry-46baf27136ee53"></a>

### `object_configuration_add(object: Object, configuration: Variant) → int`

Перечисление результата `Error`

Уведомляет MultiplayerAPI о новой `configuration` для данного `object`. Этот метод используется внутренне [SceneTree](type-SceneTree.md) для настройки корневого пути для этого MultiplayerAPI (передавая `null` и допустимый [NodePath](type-NodePath.md) как `configuration`). Этот метод может далее использоваться реализациями MultiplayerAPI для предоставления дополнительных функций, см. конкретную реализацию (например, [SceneMultiplayer](type-SceneMultiplayer.md)) для получения подробной информации о том, как они его используют.
**Примечание:** Этот метод в основном актуален при расширении или переопределении поведения MultiplayerAPI через [MultiplayerAPIExtension](type-MultiplayerAPIExtension.md).

<a id="entry-05f594448803e4"></a>

### `object_configuration_remove(object: Object, configuration: Variant) → int`

Перечисление результата `Error`

Уведомляет MultiplayerAPI об удалении `configuration` для данного `object`. Этот метод используется внутренне [SceneTree](type-SceneTree.md) для настройки корневого пути для этого MultiplayerAPI (передавая `null` и пустой [NodePath](type-NodePath.md) как `configuration`). Этот метод может быть дополнительно использован реализациями MultiplayerAPI для предоставления дополнительных функций, см. конкретную реализацию (например, [SceneMultiplayer](type-SceneMultiplayer.md)) для получения подробной информации о том, как они его используют.
**Примечание:** Этот метод в основном актуален при расширении или переопределении поведения MultiplayerAPI через [MultiplayerAPIExtension](type-MultiplayerAPIExtension.md).

<a id="entry-edd935a3a18edf"></a>

### `poll() → int`

Перечисление результата `Error`

Метод, используемый для опроса MultiplayerAPI. Вам нужно беспокоиться об этом, только если вы установите `SceneTree.multiplayer_poll` на `false`. По умолчанию [SceneTree](type-SceneTree.md) будет опрашивать свои MultiplayerAPI для вас.
**Примечание:** Этот метод приводит к вызову RPC, поэтому они будут выполняться в том же контексте этой функции (например, `_process`, `physics`, [Thread](type-Thread.md)).

<a id="entry-30cbfba6963b72"></a>

### `rpc(peer: int, object: Object, method: StringName, arguments: Array = []) → int`

Перечисление результата `Error`

Отправляет RPC в целевой `peer`. Указанный `method` будет вызван на удаленном `object` с предоставленными `arguments`. RPC также может быть вызван локально в зависимости от реализации и конфигурации RPC. См. `Node.rpc` и `Node.rpc_config`.
**Примечание:** Предпочитайте использовать `Node.rpc`, `Node.rpc_id` или `my_method.rpc(peer, arg1, arg2, ...)` (в GDScript), так как они быстрее. Этот метод в основном полезен в сочетании с [MultiplayerAPIExtension](type-MultiplayerAPIExtension.md) при расширении или замене многопользовательских возможностей.

<a id="entry-fdf2c3c32b4c6f"></a>

### `set_default_interface(interface_name: StringName) → void`

[multiplayer_api.cpp, строка 38](../source/scene/f4b4881dfd0ad2.html#f0)

Модификаторы `static`

Устанавливает класс реализации MultiplayerAPI по умолчанию. Этот метод может использоваться модулями и расширениями для настройки того, какая реализация будет использоваться [SceneTree](type-SceneTree.md) при запуске движка.

## Свойства

<a id="entry-4b69076f6c706c"></a>

### `multiplayer_peer`

Тип `MultiplayerPeer` · Запись `set_multiplayer_peer` · Чтение `get_multiplayer_peer`

Объект peer для обработки системы RPC (эффективно включающей сетевое взаимодействие при установке). В зависимости от самого peer, MultiplayerAPI станет сетевым сервером (проверьте с помощью `is_server`) и установит сетевой режим корневого узла на authority, или он станет обычным клиентским peer. Все дочерние узлы настроены на наследование сетевого режима по умолчанию. Обработка событий, связанных с сетью (подключение, отключение, новые клиенты), выполняется путем подключения к сигналам MultiplayerAPI.

## Сигналы

<a id="entry-503f05f88db2ec"></a>

### `connected_to_server()`

Выдается, когда `multiplayer_peer` этого MultiplayerAPI успешно подключается к серверу. Выдается только на клиентах.

<a id="entry-6ee04c88c4bce0"></a>

### `connection_failed()`

Выдается, когда `multiplayer_peer` этого MultiplayerAPI не может установить соединение с сервером. Выдается только на клиентах.

<a id="entry-9ae6d9d8af15ce"></a>

### `peer_connected(id: int)`

Выдается, когда `multiplayer_peer` этого MultiplayerAPI подключается к новому пиру. ID — это идентификатор пира нового пира. Клиенты получают уведомления, когда другие клиенты подключаются к тому же серверу. При подключении к серверу клиент также получает этот сигнал для сервера (с ID, равным 1).

<a id="entry-cc377ed8e01d7c"></a>

### `peer_disconnected(id: int)`

Выдается, когда `multiplayer_peer` этого MultiplayerAPI отключается от пира. Клиенты получают уведомления, когда другие клиенты отключаются от того же сервера.

<a id="entry-69ead628b06a1c"></a>

### `server_disconnected()`

Выдается, когда `multiplayer_peer` этого MultiplayerAPI отключается от сервера. Выдается только на клиентах.

## Константы и перечисления

<a id="entry-24f941dc99c3b5"></a>

### `RPC_MODE_DISABLED`

Значение `0` · Перечисление `RPCMode`

Используется с `Node.rpc_config` для отключения метода или свойства для всех вызовов RPC, делая его недоступным. По умолчанию для всех методов.

<a id="entry-618395eb4b6dd4"></a>

### `RPC_MODE_ANY_PEER`

Значение `1` · Перечисление `RPCMode`

Используется с `Node.rpc_config` для установки метода, который может быть вызван удаленно любым пиром. Аналогично аннотации `@rpc("any_peer")`. Вызовы принимаются от всех удаленных пиров, независимо от того, являются ли они авторитетом узла или нет.

<a id="entry-de1c15d95ed3ba"></a>

### `RPC_MODE_AUTHORITY`

Значение `2` · Перечисление `RPCMode`

Используется с `Node.rpc_config` для установки метода, который будет вызываться удаленно только текущим многопользовательским полномочием (по умолчанию сервером). Аналогично аннотации `@rpc("authority")`. См. `Node.set_multiplayer_authority`.

## Дополнительные методы в дампе Windows

<a id="entry-9dc232500f5bf3"></a>

### `get_multiplayer_peer() → MultiplayerPeer`

Возвращает значение свойства `multiplayer_peer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2cd8a02e406a20"></a>

### `set_multiplayer_peer(peer: MultiplayerPeer) → void`

Записывает значение свойства `multiplayer_peer`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/main/multiplayer_api.cpp](../source/scene/f4b4881dfd0ad2.html)
- [scene/main/multiplayer_api.h](../source/scene/6e5f0a9f9a54cf.html)
