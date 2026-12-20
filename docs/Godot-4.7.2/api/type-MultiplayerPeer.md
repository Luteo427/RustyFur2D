# MultiplayerPeer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PacketPeer](type-PacketPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MultiplayerPeer.xml)

Абстрактный класс для специализированных [PacketPeer](type-PacketPeer.md)-ов, используемых [MultiplayerAPI](type-MultiplayerAPI.md).

Управляет соединением с одним или несколькими удаленными узлами, выступающими в качестве сервера или клиента, и назначает каждому из них уникальные идентификаторы. См. также [MultiplayerAPI](type-MultiplayerAPI.md).
**Примечание:** Протокол [MultiplayerAPI](type-MultiplayerAPI.md) является деталью реализации и не предназначен для использования серверами, отличными от Godot. Он может быть изменен без уведомления.
**Примечание:** При экспорте в Android обязательно включите разрешение `INTERNET` в предустановке экспорта Android перед экспортом проекта или использованием развертывания в один клик. В противном случае сетевое взаимодействие любого рода будет заблокировано Android.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [High-level multiplayer](../manual/tutorials/networking/high_level_multiplayer.html)

## Методы

<a id="entry-fe80cff670de5a"></a>

### `close() → void`

Немедленно закрыть многопользовательский пир, вернувшись в состояние `CONNECTION_DISCONNECTED`. Подключенные пиры будут отключены без передачи `peer_disconnected`.

<a id="entry-726b06a83a47ed"></a>

### `disconnect_peer(peer: int, force: bool = false) → void`

Отключает указанный `peer` от этого хоста. Если `force` равен `true`, то сигнал `peer_disconnected` не будет отправлен для этого пира.

<a id="entry-5bc1ba0c27fe2f"></a>

### `generate_unique_id() → int`

[multiplayer_peer.cpp, строка 36](../source/scene/95b7fc77b5d890.html#f0)

Модификаторы `const`

Возвращает случайно сгенерированное целое число, которое можно использовать в качестве уникального идентификатора сети.

<a id="entry-e720f58d5a2e2b"></a>

### `get_connection_status() → int`

Модификаторы `const`

Перечисление результата `MultiplayerPeer.ConnectionStatus`

Возвращает текущее состояние соединения.

<a id="entry-b211466a63d5e2"></a>

### `get_packet_channel() → int`

Модификаторы `const`

Возвращает канал, по которому был получен следующий доступный пакет. См. `PacketPeer.get_available_packet_count`.

<a id="entry-1ae498bcbe5273"></a>

### `get_packet_mode() → int`

Модификаторы `const`

Перечисление результата `MultiplayerPeer.TransferMode`

Возвращает режим передачи, который удаленный узел использовал для отправки следующего доступного пакета. См. `PacketPeer.get_available_packet_count`.

<a id="entry-0cbea3f8158386"></a>

### `get_packet_peer() → int`

Модификаторы `const`

Возвращает идентификатор [MultiplayerPeer](type-MultiplayerPeer.md), отправившего следующий доступный пакет. См. `PacketPeer.get_available_packet_count`.

<a id="entry-718f233a75a571"></a>

### `get_unique_id() → int`

Модификаторы `const`

Возвращает идентификатор этого [MultiplayerPeer](type-MultiplayerPeer.md).

<a id="entry-ae3d9084c75161"></a>

### `is_server_relay_supported() → bool`

[multiplayer_peer.cpp, строка 82](../source/scene/95b7fc77b5d890.html#f7)

Модификаторы `const`

Возвращает `true`, если сервер может действовать как ретранслятор в текущей конфигурации. То есть, если более высокий уровень [MultiplayerAPI](type-MultiplayerAPI.md) должен уведомлять подключенных клиентов о других пирах и реализовывать протокол ретрансляции, чтобы разрешить связь между ними.

<a id="entry-b465785d4ec118"></a>

### `poll() → void`

Ожидает до 1 секунды для получения нового сетевого события.

<a id="entry-9c6e33f24874c1"></a>

### `set_target_peer(id: int) → void`

Устанавливает пир, которому будут отправляться пакеты.
`id` может быть одним из: `TARGET_PEER_BROADCAST` для отправки всем подключенным пирам, `TARGET_PEER_SERVER` для отправки пиру, выступающему в качестве сервера, допустимый идентификатор пира для отправки этому конкретному пиру, отрицательный идентификатор пира для отправки всем пирам, кроме этого. По умолчанию целевой пир — `TARGET_PEER_BROADCAST`.

## Свойства

<a id="entry-3e9339f67f044a"></a>

### `refuse_new_connections`

Тип `bool` · Запись `set_refuse_new_connections` · Чтение `is_refusing_new_connections` · По умолчанию `false`

Если `true`, этот [MultiplayerPeer](type-MultiplayerPeer.md) отклоняет новые подключения.

<a id="entry-fcbcd5cda198c9"></a>

### `transfer_channel`

Тип `int` · Запись `set_transfer_channel` · Чтение `get_transfer_channel` · По умолчанию `0`

Канал, используемый для отправки пакетов. Многие сетевые API, такие как ENet и WebRTC, позволяют создавать несколько независимых каналов, которые ведут себя, в некотором роде, как отдельные соединения. Это означает, что надежные данные будут блокировать только доставку других пакетов по этому каналу, а упорядочивание будет осуществляться только в отношении канала, по которому отправляется пакет. Использование разных каналов для отправки **различных и независимых** обновлений состояния является распространенным способом оптимизации использования сети и уменьшения задержки в динамичных играх.
**Примечание:** Канал по умолчанию (`0`) фактически работает как 3 отдельных канала (по одному для каждого `TransferMode`), так что `TRANSFER_MODE_RELIABLE` и `TRANSFER_MODE_UNRELIABLE_ORDERED` по умолчанию не взаимодействуют друг с другом. Обратитесь к документации конкретного сетевого API (например, ENet или WebRTC), чтобы узнать, как правильно настроить каналы.

<a id="entry-6cd6b99e0b50ea"></a>

### `transfer_mode`

Тип `int` · Запись `set_transfer_mode` · Чтение `get_transfer_mode` · Перечисление `MultiplayerPeer.TransferMode` · По умолчанию `2`

Способ отправки пакетов целевому пиру. См. метод `set_target_peer`.

## Сигналы

<a id="entry-9ae6d9d8af15ce"></a>

### `peer_connected(id: int)`

Выдается при подключении удаленного однорангового узла.

<a id="entry-cc377ed8e01d7c"></a>

### `peer_disconnected(id: int)`

Выдается при отключении удаленного однорангового узла.

## Константы и перечисления

<a id="entry-5e45c6c85b7568"></a>

### `CONNECTION_DISCONNECTED`

Значение `0` · Перечисление `ConnectionStatus`

MultiplayerPeer отключен.

<a id="entry-b0e3bb2ac9b2b1"></a>

### `CONNECTION_CONNECTING`

Значение `1` · Перечисление `ConnectionStatus`

В данный момент MultiplayerPeer подключается к серверу.

<a id="entry-1659cbc201317f"></a>

### `CONNECTION_CONNECTED`

Значение `2` · Перечисление `ConnectionStatus`

Этот MultiplayerPeer подключен.

<a id="entry-ec897f224720c1"></a>

### `TARGET_PEER_BROADCAST`

Значение `0`

Пакеты отправляются всем подключенным одноранговым узлам.

<a id="entry-c747ef10378c37"></a>

### `TARGET_PEER_SERVER`

Значение `1`

Пакеты отправляются удаленному узлу, выступающему в роли сервера.

<a id="entry-ba7bca42d058d6"></a>

### `TRANSFER_MODE_UNRELIABLE`

Значение `0` · Перечисление `TransferMode`

Пакеты не подтверждаются, повторной отправки потерянных пакетов не производится. Пакеты могут прибывать в любом порядке. Потенциально быстрее, чем `TRANSFER_MODE_UNRELIABLE_ORDERED`. Используйте для некритических данных и всегда учитывайте, имеет ли значение порядок.

<a id="entry-34b0d755adabe7"></a>

### `TRANSFER_MODE_UNRELIABLE_ORDERED`

Значение `1` · Перечисление `TransferMode`

Пакеты не подтверждаются, повторные попытки отправки потерянных пакетов не предпринимаются. Пакеты принимаются в том порядке, в котором они были отправлены. Потенциально быстрее, чем `TRANSFER_MODE_RELIABLE`. Используйте для некритических данных или данных, которые могут устареть, если будут получены с опозданием из-за попытки(й) повторной отправки, например, данные о движении и местоположении.

<a id="entry-48416afeb37efb"></a>

### `TRANSFER_MODE_RELIABLE`

Значение `2` · Перечисление `TransferMode`

Пакеты должны быть получены, и должны быть предприняты попытки повторной отправки, пока пакеты не будут подтверждены. Пакеты должны быть получены в том порядке, в котором они были отправлены. Самый надежный режим передачи, но потенциально самый медленный из-за накладных расходов. Используйте для критических данных, которые должны быть переданы и получены в определенном порядке, например, срабатывание способности или сообщение в чате. Тщательно обдумайте, действительно ли информация является критически важной, и используйте ее экономно.

## Дополнительные методы в дампе Windows

<a id="entry-85d70988c156d8"></a>

### `set_transfer_channel(channel: int) → void`

[multiplayer_peer.cpp, строка 58](../source/scene/95b7fc77b5d890.html#f1)

Записывает значение свойства `transfer_channel`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5b71a3f0fc4710"></a>

### `get_transfer_channel() → int`

[multiplayer_peer.cpp, строка 62](../source/scene/95b7fc77b5d890.html#f2)

Возвращает значение свойства `transfer_channel`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-77231abffa041d"></a>

### `set_transfer_mode(mode: enum::MultiplayerPeer.TransferMode) → void`

[multiplayer_peer.cpp, строка 66](../source/scene/95b7fc77b5d890.html#f3)

Записывает значение свойства `transfer_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-49b53252d20c8f"></a>

### `get_transfer_mode() → enum::MultiplayerPeer.TransferMode`

[multiplayer_peer.cpp, строка 70](../source/scene/95b7fc77b5d890.html#f4)

Возвращает значение свойства `transfer_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cb2470197e3846"></a>

### `set_refuse_new_connections(enable: bool) → void`

[multiplayer_peer.cpp, строка 74](../source/scene/95b7fc77b5d890.html#f5)

Записывает значение свойства `refuse_new_connections`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f7486af4535a2c"></a>

### `is_refusing_new_connections() → bool`

[multiplayer_peer.cpp, строка 78](../source/scene/95b7fc77b5d890.html#f6)

Возвращает значение свойства `refuse_new_connections`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/multiplayer_peer.cpp](../source/scene/95b7fc77b5d890.html)
